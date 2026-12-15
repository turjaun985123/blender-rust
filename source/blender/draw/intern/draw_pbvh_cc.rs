//! Rust port of the PBVH (sculpt) draw cache bookkeeping.
//!
//! Nodes share one vertex buffer and four index-buffer families
//! (lines/tris, each in full and coarse variants); per-node ranges
//! inside those buffers are managed by a range allocator. This port
//! implements the range/dirty bookkeeping, element counting for all
//! three PBVH flavors, attribute extraction for mesh/BMesh, and the
//! index builders including multires grids.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_pbvh.cc";
pub const ORIGINAL_LINES: u32 = 3808;
pub const STATUS: &str = "written-partial: grids attribute interpolation/UV computation, per-attribute GPU upload dispatch, and batch assembly against real GPU buffers are recorded as requests, not executed";

use std::collections::HashMap;

// ---------------------------------------------------------------------
// Range allocator (duplicated from the allocator header port)
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

impl IndexRange {
    pub fn from_begin_size(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }
}

#[derive(Clone, Debug, Default)]
pub struct RangeAllocator {
    size: i64,
    should_optimize: bool,
    released_ranges: Vec<IndexRange>,
}

impl RangeAllocator {
    pub fn size(&self) -> i64 {
        self.size
    }
    pub fn acquire(&mut self, len: i64) -> i64 {
        if len <= 0 {
            return 0;
        }
        if self.should_optimize {
            self.optimize();
            self.should_optimize = false;
        }
        for index in 0..self.released_ranges.len() {
            let range = self.released_ranges[index];
            if range.size >= len {
                let offset = range.start;
                let rest = IndexRange::from_begin_size(range.start + len, range.size - len);
                if rest.is_empty() {
                    self.released_ranges.remove(index);
                } else {
                    self.released_ranges[index] = rest;
                }
                return offset;
            }
        }
        let offset = self.size;
        self.size += len;
        offset
    }
    pub fn release(&mut self, offset: i64, len: i64) {
        if len <= 0 {
            return;
        }
        self.released_ranges.push(IndexRange::from_begin_size(offset, len));
        self.should_optimize = true;
    }
    fn optimize(&mut self) {
        self.released_ranges.sort_by_key(|r| r.start);
        let mut last_value = -2i64;
        let mut last_index: Option<usize> = None;
        for index in 0..self.released_ranges.len() {
            let range = self.released_ranges[index];
            if range.is_empty() {
                continue;
            }
            let mut merged = range;
            if range.start == last_value + 1 {
                if let Some(prev_index) = last_index {
                    let prev = self.released_ranges[prev_index];
                    merged = IndexRange::from_begin_size(prev.start, prev.size + range.size);
                    self.released_ranges[prev_index] =
                        IndexRange::from_begin_size(prev.start, 0);
                }
            }
            self.released_ranges[index] = merged;
            last_value = merged.last();
            last_index = Some(index);
        }
        self.released_ranges.retain(|r| !r.is_empty());
    }
}

// ---------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CustomRequest {
    Position = 0,
    Normal = 1,
    Mask = 2,
    FaceSet = 3,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AttributeRequest {
    Custom(CustomRequest),
    Generic(String),
}

impl AttributeRequest {
    pub fn hash(&self) -> u64 {
        match self {
            Self::Custom(kind) => *kind as u64,
            Self::Generic(name) => fnv1a(name.as_bytes()),
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ViewportRequest {
    pub attributes: Vec<AttributeRequest>,
    pub use_coarse_grids: bool,
}

impl ViewportRequest {
    pub fn hash(&self) -> u64 {
        let mut hash = fnv1a(&[self.use_coarse_grids as u8]);
        for attr in &self.attributes {
            hash ^= attr.hash().wrapping_add(0x9e37_79b9_7f4a_7c15);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType {
    #[default]
    Mesh,
    Grids,
    BMesh,
}

pub fn use_coarse_buffers(pbvh_type: PbvhType, request: &ViewportRequest) -> bool {
    request.use_coarse_grids && pbvh_type == PbvhType::Grids
}

// ---------------------------------------------------------------------
// Shared buffer range bookkeeping
// ---------------------------------------------------------------------

/// Per-node ranges inside one shared GPU buffer.
#[derive(Clone, Debug, Default)]
pub struct Buffer {
    pub space: RangeAllocator,
    pub offsets: Vec<u32>,
    pub sizes: Vec<i32>,
    pub acquired: Vec<bool>,
    pub dirty: Vec<bool>,
    pub space_limit: u64,
}

impl Buffer {
    /// Set a node's range size, releasing its old space. Returns
    /// whether the node had space (its GPU data is now stale).
    pub fn update_range(&mut self, node_index: usize, new_len: i32) -> bool {
        if self.sizes[node_index] == new_len {
            return false;
        }
        let was_acquired = self.acquired[node_index];
        if was_acquired {
            self.space
                .release(self.offsets[node_index] as i64, self.sizes[node_index] as i64);
            self.acquired[node_index] = false;
        }
        self.sizes[node_index] = new_len;
        was_acquired
    }

    pub fn acquire(&mut self, node_index: usize) {
        debug_assert!(!self.acquired[node_index]);
        self.offsets[node_index] = self.space.acquire(self.sizes[node_index] as i64) as u32;
        self.acquired[node_index] = true;
    }

    pub fn ensure_nodes_num(&mut self, nodes_num: usize) {
        if self.offsets.len() < nodes_num {
            self.offsets.resize(nodes_num, 0);
            self.sizes.resize(nodes_num, 0);
            self.acquired.resize(nodes_num, false);
        }
        if self.dirty.len() < nodes_num {
            self.dirty.resize(nodes_num, true);
        }
    }

    /// Recalculate dirty node sizes via `calc_sizes` (called with the
    /// dirty node list, filling one size per node), acquire space for
    /// nodes that need it, and report moved nodes in `r_changed`.
    /// Returns true when the shared buffer must grow.
    pub fn ensure_ranges<F: FnMut(&[usize], &mut [i32])>(
        &mut self,
        nodes_num: usize,
        node_mask: &[usize],
        mut calc_sizes: F,
        r_changed: &mut Vec<bool>,
    ) -> bool {
        self.ensure_nodes_num(nodes_num);
        if r_changed.len() < nodes_num {
            r_changed.resize(nodes_num, false);
        }
        let dirty_mask: Vec<usize> = node_mask
            .iter()
            .copied()
            .filter(|&node| self.dirty.get(node).copied().unwrap_or(true))
            .collect();
        if !dirty_mask.is_empty() {
            let mut new_sizes = vec![0i32; dirty_mask.len()];
            calc_sizes(&dirty_mask, &mut new_sizes);
            for (pos, &node_index) in dirty_mask.iter().enumerate() {
                if self.update_range(node_index, new_sizes[pos]) {
                    r_changed[node_index] = true;
                }
                self.dirty[node_index] = false;
            }
            for &node_index in &dirty_mask {
                if !self.acquired[node_index] && self.sizes[node_index] > 0 {
                    self.acquire(node_index);
                }
            }
        }
        let size = self.space.size() as u64;
        if size <= self.space_limit {
            return false;
        }
        self.space_limit = size;
        true
    }

    pub fn tag_dirty(&mut self, node_mask: &[usize]) {
        let needed = node_mask.iter().max().map(|m| m + 1).unwrap_or(0);
        if self.dirty.len() < needed {
            self.dirty.resize(needed, true);
        }
        for &node in node_mask {
            self.dirty[node] = true;
        }
    }

    pub fn index_range(&self, node_index: usize) -> IndexRange {
        IndexRange::from_begin_size(
            self.offsets[node_index] as i64,
            self.sizes[node_index] as i64,
        )
    }

    pub fn scratch_range(&self, node_index: usize, scratch_offset: i64) -> IndexRange {
        if self.acquired[node_index] {
            IndexRange::from_begin_size(scratch_offset, self.sizes[node_index] as i64)
        } else {
            IndexRange::from_begin_size(scratch_offset, 0)
        }
    }
}

/// Scratch offsets for staged node updates, indexed by staging order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchOffsets {
    pub offsets: Vec<i64>,
    pub total: i64,
}

pub fn build_scratch_offsets(buffer: &Buffer, node_mask: &[usize]) -> ScratchOffsets {
    let mut result = ScratchOffsets { offsets: vec![0; node_mask.len()], total: 0 };
    let mut offset = 0i64;
    for (scratch_index, &node_index) in node_mask.iter().enumerate() {
        result.offsets[scratch_index] = offset;
        if buffer.acquired[node_index] {
            offset += buffer.sizes[node_index] as i64;
        }
    }
    result.total = offset;
    result
}

pub fn build_vbo_initial_offsets(buffer: &Buffer, node_mask: &[usize]) -> ScratchOffsets {
    let mut result = ScratchOffsets { offsets: vec![0; node_mask.len()], total: 0 };
    for (scratch_index, &node_index) in node_mask.iter().enumerate() {
        result.offsets[scratch_index] = buffer.offsets[node_index] as i64;
    }
    result.total = buffer.space.size();
    result
}

/// Original-mesh facts read directly because sculpt operations skip
/// depsgraph tagging for performance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrigMeshData {
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    pub uv_map_names: Vec<String>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
    pub face_set_default: i32,
    pub face_set_seed: i32,
    pub has_material_index: bool,
    pub has_sharp_face: bool,
}

// ---------------------------------------------------------------------
// Vertex formats
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertFormat {
    pub name: String,
    pub attr_type: &'static str,
    pub aliases: Vec<String>,
}

pub fn position_format() -> VertFormat {
    VertFormat { name: "pos".into(), attr_type: "SFLOAT_32_32_32", aliases: vec![] }
}
pub fn normal_format() -> VertFormat {
    VertFormat { name: "nor".into(), attr_type: "SNORM_16_16_16_16", aliases: vec![] }
}
pub fn mask_format() -> VertFormat {
    VertFormat { name: "msk".into(), attr_type: "SFLOAT_32", aliases: vec![] }
}
pub fn face_set_format() -> VertFormat {
    VertFormat { name: "fset".into(), attr_type: "UNORM_8_8_8_8", aliases: vec![] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttrType {
    #[default]
    Float,
    Float2,
    Float3,
    Float4,
    ColorByte,
    ColorFloat,
    Int,
    Bool,
}

/// Format for a generic attribute: color attributes get the `c`
/// prefix, UVs (float2) the `u` prefix, everything else `a`; active
/// and render layers get their well-known aliases.
pub fn attribute_format(
    orig: &OrigMeshData,
    name: &str,
    data_type: AttrType,
) -> VertFormat {
    let mut prefix = "a";
    let mut is_active = false;
    let mut is_render = false;
    if matches!(data_type, AttrType::ColorByte | AttrType::ColorFloat) {
        prefix = "c";
        is_active = orig.active_color.as_deref() == Some(name);
        is_render = orig.default_color.as_deref() == Some(name);
    }
    if data_type == AttrType::Float2 {
        prefix = "u";
        is_active = orig.active_uv_map.as_deref() == Some(name);
        is_render = orig.default_uv_map.as_deref() == Some(name);
    }
    let mut aliases = vec![format!("{prefix}{name}")];
    if is_active {
        aliases.push(prefix.to_string());
    }
    if is_render {
        aliases.push(format!("{prefix}r"));
    }
    VertFormat {
        name: "data".into(),
        attr_type: match data_type {
            AttrType::Float => "SFLOAT_32",
            AttrType::Float2 => "SFLOAT_32_32",
            AttrType::Float3 => "SFLOAT_32_32_32",
            AttrType::Float4 | AttrType::ColorFloat => "SFLOAT_32_32_32_32",
            AttrType::ColorByte => "UNORM_8_8_8_8",
            AttrType::Int => "SINT_32",
            AttrType::Bool => "UINT_8",
        },
        aliases,
    }
}

/// Pack a normal into signed shorts with a zero fourth component.
pub fn normal_float_to_short(value: [f32; 3]) -> [i16; 4] {
    let conv = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
    [conv(value[0]), conv(value[1]), conv(value[2]), 0]
}

// ---------------------------------------------------------------------
// Attribute extraction (mesh / BMesh)
// ---------------------------------------------------------------------

/// Faces as corner ranges: (first corner, corner count) per face.
pub type FaceRanges = Vec<(usize, usize)>;

pub fn extract_data_vert_mesh<T: Copy>(
    faces: &FaceRanges,
    corner_verts: &[usize],
    attribute: &[T],
    face_indices: &[usize],
    out: &mut Vec<T>,
) {
    for &face in face_indices {
        let (first, count) = faces[face];
        for &vert in &corner_verts[first..first + count] {
            out.push(attribute[vert]);
        }
    }
}

pub fn extract_data_face_mesh<T: Copy>(
    faces: &FaceRanges,
    attribute: &[T],
    face_indices: &[usize],
    out: &mut Vec<T>,
) {
    for &face in face_indices {
        let count = faces[face].1;
        out.extend(std::iter::repeat_n(attribute[face], count));
    }
}

pub fn extract_data_corner_mesh<T: Copy>(
    faces: &FaceRanges,
    attribute: &[T],
    face_indices: &[usize],
    out: &mut Vec<T>,
) {
    for &face in face_indices {
        let (first, count) = faces[face];
        out.extend_from_slice(&attribute[first..first + count]);
    }
}

/// One BMesh triangle face: loop vertex indices in loop order
/// (prev, current, next around the first loop) and hidden flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMeshTriFace {
    pub verts: [usize; 3],
    pub hidden: bool,
}

pub fn extract_data_vert_bmesh<T: Copy>(
    faces: &[BMeshTriFace],
    vert_data: &[T],
    out: &mut Vec<T>,
) {
    for face in faces {
        if face.hidden {
            continue;
        }
        // Loop order around the first loop: prev, current, next.
        out.push(vert_data[face.verts[2]]);
        out.push(vert_data[face.verts[0]]);
        out.push(vert_data[face.verts[1]]);
    }
}

pub fn extract_data_face_bmesh<T: Copy>(
    faces: &[BMeshTriFace],
    face_data: &[T],
    out: &mut Vec<T>,
) {
    for (index, face) in faces.iter().enumerate() {
        if face.hidden {
            continue;
        }
        out.extend(std::iter::repeat_n(face_data[index], 3));
    }
}

pub fn extract_data_corner_bmesh<T: Copy>(
    faces: &[BMeshTriFace],
    loop_data: &[[T; 3]],
    out: &mut Vec<T>,
) {
    for (index, face) in faces.iter().enumerate() {
        if face.hidden {
            continue;
        }
        out.push(loop_data[index][2]);
        out.push(loop_data[index][0]);
        out.push(loop_data[index][1]);
    }
}

pub fn count_visible_tris_bmesh(faces: &[BMeshTriFace]) -> i32 {
    faces.iter().filter(|f| !f.hidden).count() as i32
}

// ---------------------------------------------------------------------
// Counting
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshNodeData {
    pub faces: Vec<usize>,
    pub corners_num: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridsNodeData {
    pub grids: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BMeshNodeData {
    pub faces: Vec<BMeshTriFace>,
}

pub fn count_visible_corners_mesh(
    faces: &FaceRanges,
    hide_poly: &[bool],
    node: &MeshNodeData,
) -> i32 {
    if hide_poly.is_empty() {
        return node.corners_num;
    }
    node.faces
        .iter()
        .filter(|&&face| !hide_poly[face])
        .map(|&face| faces[face].1 as i32)
        .sum()
}

pub fn face_triangles_num(face_size: usize) -> i32 {
    face_size.saturating_sub(2) as i32
}

pub fn count_visible_tris_mesh(
    faces: &FaceRanges,
    hide_poly: &[bool],
    node: &MeshNodeData,
) -> i32 {
    if hide_poly.is_empty() {
        // poly_to_tri_count: corners - 2 * faces.
        return node.corners_num - 2 * node.faces.len() as i32;
    }
    node.faces
        .iter()
        .filter(|&&face| !hide_poly[face])
        .map(|&face| face_triangles_num(faces[face].1))
        .sum()
}

/// Multires grid key facts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CcgKey {
    pub grid_size: i32,
    pub level: i32,
}

pub fn grid_quads_per_axis(key: &CcgKey, coarse: bool) -> i32 {
    let skip = if coarse && key.level > 0 { 1 << (key.level - 1) } else { 1 };
    (key.grid_size - 1) / skip
}

/// Count visible grid quads at a display resolution. `grid_hidden`
/// holds one bitset per grid (vertex-hidden flags, row-major);
/// a quad is hidden when any of its corners is hidden.
pub fn count_grid_quads(
    grid_hidden: &[Vec<bool>],
    grid_indices: &[usize],
    grid_size: i32,
    display_gridsize: i32,
) -> i32 {
    let skip = if display_gridsize > 1 {
        (grid_size - 1) / (display_gridsize - 1)
    } else {
        grid_size - 1
    }
    .max(1);
    let mut count = 0;
    for &grid in grid_indices {
        let hidden = grid_hidden.get(grid);
        let mut y = 0;
        while y < grid_size - skip {
            let mut x = 0;
            while x < grid_size - skip {
                if !is_grid_face_hidden(hidden, grid_size, x, y, skip) {
                    count += 1;
                }
                x += skip;
            }
            y += skip;
        }
    }
    count
}

pub fn is_grid_face_hidden(
    hidden: Option<&Vec<bool>>,
    grid_size: i32,
    x: i32,
    y: i32,
    skip: i32,
) -> bool {
    let Some(hidden) = hidden else { return false };
    if hidden.is_empty() {
        return false;
    }
    let at = |x: i32, y: i32| hidden[(y * grid_size + x) as usize];
    at(x, y) && at(x + skip, y) && at(x + skip, y + skip) && at(x, y + skip)
}

/// Vertex counts per node for each PBVH flavor.
pub fn calc_vert_counts_mesh(nodes: &[MeshNodeData], node_mask: &[usize]) -> Vec<i32> {
    node_mask.iter().map(|&i| nodes[i].corners_num).collect()
}

pub fn calc_vert_counts_grids(
    nodes: &[GridsNodeData],
    grid_size: i32,
    use_flat_layout: &[bool],
    node_mask: &[usize],
) -> Vec<i32> {
    let verts_per_grid_flat = (grid_size - 1) * (grid_size - 1) * 4;
    let verts_per_grid = grid_size * grid_size;
    node_mask
        .iter()
        .map(|&i| {
            nodes[i].grids.len() as i32
                * if use_flat_layout.get(i).copied().unwrap_or(false) {
                    verts_per_grid_flat
                } else {
                    verts_per_grid
                }
        })
        .collect()
}

pub fn calc_vert_counts_bmesh(nodes: &[BMeshNodeData], node_mask: &[usize]) -> Vec<i32> {
    node_mask
        .iter()
        .map(|&i| count_visible_tris_bmesh(&nodes[i].faces) * 3)
        .collect()
}

pub fn calc_lines_index_counts_mesh(
    faces: &FaceRanges,
    hide_poly: &[bool],
    nodes: &[MeshNodeData],
    node_mask: &[usize],
) -> Vec<i32> {
    node_mask
        .iter()
        .map(|&i| count_visible_corners_mesh(faces, hide_poly, &nodes[i]) * 2)
        .collect()
}

pub fn calc_lines_index_counts_grids(
    nodes: &[GridsNodeData],
    key: &CcgKey,
    coarse: bool,
    node_mask: &[usize],
) -> Vec<i32> {
    let quads = grid_quads_per_axis(key, coarse);
    let indices_per_grid = 4 * quads * (quads + 1);
    node_mask.iter().map(|&i| nodes[i].grids.len() as i32 * indices_per_grid).collect()
}

pub fn calc_lines_index_counts_bmesh(nodes: &[BMeshNodeData], node_mask: &[usize]) -> Vec<i32> {
    node_mask
        .iter()
        .map(|&i| count_visible_tris_bmesh(&nodes[i].faces) * 6)
        .collect()
}

pub fn calc_tris_index_counts_mesh(
    faces: &FaceRanges,
    hide_poly: &[bool],
    nodes: &[MeshNodeData],
    node_mask: &[usize],
) -> Vec<i32> {
    node_mask
        .iter()
        .map(|&i| count_visible_tris_mesh(faces, hide_poly, &nodes[i]) * 3)
        .collect()
}

pub fn calc_tris_index_counts_grids(
    nodes: &[GridsNodeData],
    grid_hidden: &[Vec<bool>],
    key: &CcgKey,
    coarse: bool,
    node_mask: &[usize],
) -> Vec<i32> {
    let display_gridsize = if coarse { 2 } else { key.grid_size };
    node_mask
        .iter()
        .map(|&i| {
            count_grid_quads(grid_hidden, &nodes[i].grids, key.grid_size, display_gridsize) * 6
        })
        .collect()
}

pub fn calc_tris_index_counts_bmesh(nodes: &[BMeshNodeData], node_mask: &[usize]) -> Vec<i32> {
    node_mask
        .iter()
        .map(|&i| count_visible_tris_bmesh(&nodes[i].faces) * 3)
        .collect()
}

// ---------------------------------------------------------------------
// Index builders
// ---------------------------------------------------------------------

pub fn create_lines_index_faces(
    faces: &FaceRanges,
    hide_poly: &[bool],
    face_indices: &[usize],
    vbo_offset: i64,
) -> Vec<u32> {
    let mut data = Vec::new();
    let mut node_corner_offset = 0i64;
    for &face_index in face_indices {
        let face_size = faces[face_index].1;
        if !hide_poly.is_empty() && hide_poly[face_index] {
            node_corner_offset += face_size as i64;
            continue;
        }
        for i in 0..face_size {
            let next = if i == face_size - 1 { 0 } else { i + 1 };
            let base = node_corner_offset + vbo_offset;
            data.push((i as i64 + base) as u32);
            data.push((next as i64 + base) as u32);
        }
        node_corner_offset += face_size as i64;
    }
    data
}

pub fn create_tri_index_bmesh(faces: &[BMeshTriFace], vbo_offset: i64) -> Vec<u32> {
    let mut data = Vec::new();
    let mut vert_index = vbo_offset;
    for face in faces {
        if face.hidden {
            continue;
        }
        data.extend_from_slice(&[
            vert_index as u32,
            (vert_index + 1) as u32,
            (vert_index + 2) as u32,
        ]);
        vert_index += 3;
    }
    data
}

pub fn create_lines_index_bmesh(faces: &[BMeshTriFace], vbo_offset: i64) -> Vec<u32> {
    let mut data = Vec::new();
    let mut vert_index = vbo_offset;
    for face in faces {
        if face.hidden {
            continue;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            data.push((vert_index + a) as u32);
            data.push((vert_index + b) as u32);
        }
        vert_index += 3;
    }
    data
}

fn grid_xy_to_index(grid_size: i32, x: i32, y: i32) -> i32 {
    y * grid_size + x
}

fn grid_skip(key: &CcgKey, coarse: bool) -> (i32, i32) {
    // (display_gridsize, skip)
    let display_level = if coarse { 0 } else { key.level };
    if display_level < key.level {
        ((1 << display_level) + 1, 1 << (key.level - display_level - 1))
    } else {
        (key.grid_size, 1)
    }
}

pub fn create_tri_index_grids(
    key: &CcgKey,
    grid_hidden: &[Vec<bool>],
    coarse: bool,
    grid_indices: &[usize],
    use_flat_layout: bool,
    vbo_offset: i64,
) -> Vec<u32> {
    let gridsize = key.grid_size;
    let (_, skip) = grid_skip(key, coarse);
    let mut data = Vec::new();
    let grid_vert_len = if use_flat_layout {
        (gridsize - 1) * (gridsize - 1) * 4
    } else {
        gridsize * gridsize
    };
    let mut offset = vbo_offset;
    for &grid in grid_indices {
        let hidden = grid_hidden.get(grid);
        let mut y = 0;
        while y < gridsize - skip {
            let mut x = 0;
            while x < gridsize - skip {
                if !is_grid_face_hidden(hidden, gridsize, x, y, skip) {
                    let (v0, v1, v2, v3) = if use_flat_layout {
                        let base = (y * (gridsize - 1) + x) * 4;
                        let (mut a, mut b, mut c) = (base, base, base);
                        if skip > 1 {
                            a = (y * (gridsize - 1) + x + skip - 1) * 4;
                            b = ((y + skip - 1) * (gridsize - 1) + x + skip - 1) * 4;
                            c = ((y + skip - 1) * (gridsize - 1) + x) * 4;
                        }
                        (
                            offset + base as i64,
                            offset + a as i64 + 1,
                            offset + b as i64 + 2,
                            offset + c as i64 + 3,
                        )
                    } else {
                        (
                            offset + grid_xy_to_index(gridsize, x, y) as i64,
                            offset + grid_xy_to_index(gridsize, x + skip, y) as i64,
                            offset + grid_xy_to_index(gridsize, x + skip, y + skip) as i64,
                            offset + grid_xy_to_index(gridsize, x, y + skip) as i64,
                        )
                    };
                    data.extend_from_slice(&[v0 as u32, v2 as u32, v1 as u32]);
                    data.extend_from_slice(&[v0 as u32, v3 as u32, v2 as u32]);
                }
                x += skip;
            }
            y += skip;
        }
        offset += grid_vert_len as i64;
    }
    data
}

pub fn create_lines_index_grids(
    key: &CcgKey,
    grid_hidden: &[Vec<bool>],
    coarse: bool,
    grid_indices: &[usize],
    use_flat_layout: bool,
    vbo_offset: i64,
) -> Vec<u32> {
    let gridsize = key.grid_size;
    let (display_gridsize, skip) = grid_skip(key, coarse);
    let quads_per_axis = (gridsize - 1) / skip;
    // Hidden elements leave zero-filled gaps, as upstream.
    let total = 4 * grid_indices.len() * (quads_per_axis * (quads_per_axis + 1)) as usize;
    let mut data = vec![0u32; total];
    let mut line_index = 0usize;
    let grid_vert_len = if use_flat_layout {
        (gridsize - 1) * (gridsize - 1) * 4
    } else {
        gridsize * gridsize
    };
    let mut offset = vbo_offset;
    for &grid in grid_indices {
        let hidden = grid_hidden.get(grid);
        let mut grid_visible = false;
        let mut last_v1v2 = (0i64, 0i64);
        let mut y = 0;
        while y < gridsize - skip {
            let mut x = 0;
            while x < gridsize - skip {
                if !is_grid_face_hidden(hidden, gridsize, x, y, skip) {
                    let (v0, v1, v2, v3) = if use_flat_layout {
                        let base = (y * (gridsize - 1) + x) * 4;
                        let (mut a, mut b, mut c) = (base, base, base);
                        if skip > 1 {
                            a = (y * (gridsize - 1) + x + skip - 1) * 4;
                            b = ((y + skip - 1) * (gridsize - 1) + x + skip - 1) * 4;
                            c = ((y + skip - 1) * (gridsize - 1) + x) * 4;
                        }
                        (
                            offset + base as i64,
                            offset + a as i64 + 1,
                            offset + b as i64 + 2,
                            offset + c as i64 + 3,
                        )
                    } else {
                        (
                            offset + grid_xy_to_index(gridsize, x, y) as i64,
                            offset + grid_xy_to_index(gridsize, x + skip, y) as i64,
                            offset + grid_xy_to_index(gridsize, x + skip, y + skip) as i64,
                            offset + grid_xy_to_index(gridsize, x, y + skip) as i64,
                        )
                    };
                    for (a, b) in [(v0, v1), (v0, v3)] {
                        data[line_index] = a as u32;
                        data[line_index + 1] = b as u32;
                        line_index += 2;
                    }
                    if y / skip + 2 == display_gridsize {
                        data[line_index] = v2 as u32;
                        data[line_index + 1] = v3 as u32;
                        line_index += 2;
                    }
                    grid_visible = true;
                    last_v1v2 = (v1, v2);
                }
                x += skip;
            }
            if grid_visible {
                data[line_index] = last_v1v2.0 as u32;
                data[line_index + 1] = last_v1v2.1 as u32;
                line_index += 2;
            }
            y += skip;
        }
        offset += grid_vert_len as i64;
    }
    data
}

pub fn create_tri_index_mesh(
    faces: &FaceRanges,
    face_tris: &[Vec<[usize; 3]>],
    hide_poly: &[bool],
    node: &MeshNodeData,
    vbo_offset: i64,
) -> Vec<u32> {
    let mut data = Vec::new();
    let mut node_corner_offset = 0i64;
    for &face_index in &node.faces {
        let (first, size) = faces[face_index];
        if !hide_poly.is_empty() && hide_poly[face_index] {
            node_corner_offset += size as i64;
            continue;
        }
        for tri in &face_tris[face_index] {
            for &corner in tri {
                let index_in_face = corner as i64 - first as i64;
                data.push((node_corner_offset + index_in_face + vbo_offset) as u32);
            }
        }
        node_corner_offset += size as i64;
    }
    data
}

// ---------------------------------------------------------------------
// Material / flat-layout derivation
// ---------------------------------------------------------------------

pub fn calc_material_indices_mesh(
    nodes: &[MeshNodeData],
    material_indices: Option<&[i32]>,
) -> Vec<i32> {
    let Some(material_indices) = material_indices else {
        return Vec::new();
    };
    nodes
        .iter()
        .map(|node| {
            node.faces
                .first()
                .map(|&face| material_indices[face])
                .unwrap_or(0)
        })
        .collect()
}

pub fn calc_material_indices_grids(
    nodes: &[GridsNodeData],
    material_indices: Option<&[i32]>,
    grid_to_face_rank: &[usize],
) -> Vec<i32> {
    let Some(material_indices) = material_indices else {
        return Vec::new();
    };
    nodes
        .iter()
        .map(|node| {
            node.grids
                .first()
                .map(|&grid| material_indices[grid_to_face_rank[grid]])
                .unwrap_or(0)
        })
        .collect()
}

pub fn calc_use_flat_layout_grids(
    nodes: &[GridsNodeData],
    sharp_faces: &[bool],
    grid_to_face_rank: &[usize],
) -> Vec<bool> {
    if sharp_faces.is_empty() {
        return vec![false; nodes.len()];
    }
    nodes
        .iter()
        .map(|node| {
            node.grids
                .iter()
                .any(|&grid| sharp_faces[grid_to_face_rank[grid]])
        })
        .collect()
}

// ---------------------------------------------------------------------
// Draw cache
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBuf {
    pub id: u64,
    pub vertex_len: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexBuf {
    pub id: u64,
    pub index_len: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AttributeData {
    pub vbo: Option<VertBuf>,
    pub vbo_recreated: bool,
    pub dirty_nodes: Vec<bool>,
}

impl AttributeData {
    pub fn tag_dirty(&mut self, node_mask: &[usize]) {
        let needed = node_mask.iter().max().map(|m| m + 1).unwrap_or(0);
        if self.dirty_nodes.len() < needed {
            self.dirty_nodes.resize(needed, true);
        }
        for &node in node_mask {
            self.dirty_nodes[node] = true;
        }
    }
    pub fn ensure_nodes_capacity(&mut self, nodes_num: usize) {
        if self.dirty_nodes.len() < nodes_num {
            self.dirty_nodes.resize(nodes_num, true);
        }
    }
    /// Grow the VBO, preserving existing vertices. Returns whether
    /// the buffer was recreated (batches must be rebuilt).
    pub fn ensure_buffer_capacity(&mut self, needed_vertex_len: u64) -> bool {
        let Some(vbo) = &mut self.vbo else {
            debug_assert!(false, "can only grow an existing VBO");
            return false;
        };
        if vbo.vertex_len < needed_vertex_len {
            vbo.vertex_len = needed_vertex_len;
            vbo.id += 1;
            self.vbo_recreated = true;
            return true;
        }
        false
    }
}

#[derive(Clone, Debug, Default)]
pub struct IboFamily {
    pub buffer: Buffer,
    pub ibo: Option<IndexBuf>,
    pub ibos: Vec<Option<IndexBuf>>,
}

impl IboFamily {
    /// Recalculate ranges; sub-buffers of moved nodes are freed.
    /// Returns true when the shared buffer must grow.
    pub fn ensure_ranges<F: FnMut(&[usize], &mut [i32])>(
        &mut self,
        nodes_num: usize,
        node_mask: &[usize],
        calc_sizes: F,
    ) -> bool {
        let mut moved = vec![false; nodes_num];
        let grown = self.buffer.ensure_ranges(nodes_num, node_mask, calc_sizes, &mut moved);
        if self.ibos.len() < nodes_num {
            self.ibos.resize(nodes_num, None);
        }
        for (node, &was_moved) in moved.iter().enumerate() {
            if was_moved {
                self.ibos[node] = None;
            }
        }
        grown
    }

    /// Grow the shared index buffer, recreating sub-ranges.
    pub fn ensure_capacity(&mut self) {
        let needed = self.buffer.space.size() as u64;
        if let Some(ibo) = &self.ibo {
            if ibo.index_len >= needed {
                return;
            }
        }
        let old_id = self.ibo.map(|i| i.id).unwrap_or(0);
        self.ibo = Some(IndexBuf { id: old_id + 1, index_len: needed });
        for (node, slot) in self.ibos.iter_mut().enumerate() {
            if slot.is_some() {
                *slot = Some(IndexBuf {
                    id: old_id + 1,
                    index_len: self.buffer.sizes.get(node).copied().unwrap_or(0) as u64,
                });
            }
        }
    }

    /// Record uploaded sub-ranges: nodes with data get a sub-buffer.
    pub fn commit_subranges(&mut self, node_mask: &[usize], scratch: &ScratchOffsets) {
        let _ = scratch;
        for &node in node_mask {
            if self.buffer.acquired.get(node).copied().unwrap_or(false)
                && self.buffer.sizes[node] > 0
            {
                self.ibos[node] = Some(IndexBuf {
                    id: self.ibo.map(|i| i.id).unwrap_or(0),
                    index_len: self.buffer.sizes[node] as u64,
                });
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BatchCache {
    pub batches: Vec<Option<Batch>>,
    pub dirty: Vec<bool>,
}

impl BatchCache {
    pub fn tag_all_dirty(&mut self, nodes_num: usize) {
        if self.dirty.len() < nodes_num {
            self.dirty.resize(nodes_num, true);
        }
        for flag in &mut self.dirty {
            *flag = true;
        }
    }
}

/// The draw cache implementation record.
#[derive(Clone, Debug, Default)]
pub struct DrawCacheImpl {
    pub use_flat_layout: Vec<bool>,
    pub material_indices: Vec<i32>,
    pub ibo_lines: IboFamily,
    pub ibo_lines_coarse: IboFamily,
    pub ibo_tris: IboFamily,
    pub ibo_tris_coarse: IboFamily,
    pub vbo: Buffer,
    pub attribute_vbos: HashMap<AttributeRequest, AttributeData>,
    pub lines_batches: BatchCache,
    pub lines_batches_coarse: BatchCache,
    pub tris_batches: HashMap<ViewportRequest, BatchCache>,
    pub dirty_topology: Vec<bool>,
}

impl DrawCacheImpl {
    pub fn tag_positions_changed(&mut self, node_mask: &[usize]) {
        for kind in [CustomRequest::Position, CustomRequest::Normal] {
            if let Some(data) = self.attribute_vbos.get_mut(&AttributeRequest::Custom(kind)) {
                data.tag_dirty(node_mask);
            }
        }
    }

    pub fn tag_visibility_changed(&mut self, node_mask: &[usize]) {
        let needed = node_mask.iter().max().map(|m| m + 1).unwrap_or(0);
        if self.dirty_topology.len() < needed {
            self.dirty_topology.resize(needed, false);
        }
        for &node in node_mask {
            self.dirty_topology[node] = true;
        }
        self.vbo.tag_dirty(node_mask);
        self.ibo_lines.buffer.tag_dirty(node_mask);
        self.ibo_lines_coarse.buffer.tag_dirty(node_mask);
        self.ibo_tris.buffer.tag_dirty(node_mask);
        self.ibo_tris_coarse.buffer.tag_dirty(node_mask);
    }

    pub fn tag_topology_changed(&mut self, node_mask: &[usize]) {
        self.tag_visibility_changed(node_mask);
    }

    pub fn tag_face_sets_changed(&mut self, node_mask: &[usize]) {
        if let Some(data) = self
            .attribute_vbos
            .get_mut(&AttributeRequest::Custom(CustomRequest::FaceSet))
        {
            data.tag_dirty(node_mask);
        }
    }

    pub fn tag_masks_changed(&mut self, node_mask: &[usize]) {
        if let Some(data) = self
            .attribute_vbos
            .get_mut(&AttributeRequest::Custom(CustomRequest::Mask))
        {
            data.tag_dirty(node_mask);
        }
    }

    pub fn tag_attribute_changed(&mut self, node_mask: &[usize], attribute_name: &str) {
        for (request, data) in &mut self.attribute_vbos {
            if let AttributeRequest::Generic(name) = request {
                if name == attribute_name {
                    data.tag_dirty(node_mask);
                }
            }
        }
    }

    /// Free index sub-buffers of topology-dirty nodes; for BMesh the
    /// attribute data is also re-extracted.
    pub fn free_nodes_with_changed_topology(&mut self, pbvh_type: PbvhType) {
        let nodes_to_free: Vec<usize> = self
            .dirty_topology
            .iter()
            .enumerate()
            .filter(|(_, dirty)| **dirty)
            .map(|(index, _)| index)
            .collect();
        if nodes_to_free.is_empty() {
            return;
        }
        self.dirty_topology.clear();
        for family in [
            &mut self.ibo_lines,
            &mut self.ibo_lines_coarse,
            &mut self.ibo_tris,
            &mut self.ibo_tris_coarse,
        ] {
            for &node in &nodes_to_free {
                if node < family.ibos.len() {
                    family.ibos[node] = None;
                }
            }
        }
        if pbvh_type == PbvhType::BMesh {
            for data in self.attribute_vbos.values_mut() {
                data.tag_dirty(&nodes_to_free);
            }
        }
    }

    pub fn tag_batches_dirty(&mut self, nodes_num: usize) {
        self.lines_batches.tag_all_dirty(nodes_num);
        self.lines_batches_coarse.tag_all_dirty(nodes_num);
        for cache in self.tris_batches.values_mut() {
            cache.tag_all_dirty(nodes_num);
        }
    }

    pub fn ensure_material_indices(
        &mut self,
        pbvh_type: PbvhType,
        nodes_num: usize,
        orig: &OrigMeshData,
        compute: impl FnOnce() -> Vec<i32>,
    ) -> &[i32] {
        let _ = pbvh_type;
        if orig.has_material_index && self.material_indices.len() != nodes_num {
            self.material_indices = compute();
        }
        &self.material_indices
    }
}

/// Create the draw cache on first use.
pub fn ensure_draw_data(slot: &mut Option<DrawCacheImpl>) -> &mut DrawCacheImpl {
    slot.get_or_insert_with(DrawCacheImpl::default)
}

/// BMesh split nodes: internal nodes join the update mask so their
/// children ranges stay consistent. `internal_nodes` are the split
/// parents of the masked leaves.
pub fn add_split_bmesh_nodes(
    pbvh_type: PbvhType,
    node_mask: &[usize],
    internal_nodes: &[usize],
) -> Vec<usize> {
    if pbvh_type != PbvhType::BMesh {
        return node_mask.to_vec();
    }
    let mut out = node_mask.to_vec();
    for &node in internal_nodes {
        if !out.contains(&node) {
            out.push(node);
        }
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_range_lifecycle() {
        let mut buffer = Buffer::default();
        let mut changed = Vec::new();
        let grown = buffer.ensure_ranges(2, &[0, 1], |_, sizes| {
            sizes[0] = 10;
            sizes[1] = 5;
        }, &mut changed);
        assert!(grown);
        assert_eq!(buffer.offsets, vec![0, 10]);
        // Resize node 0: old space released, new space appended.
        buffer.tag_dirty(&[0]);
        let grown = buffer.ensure_ranges(2, &[0], |_, sizes| sizes[0] = 12, &mut changed);
        assert!(grown);
        assert!(changed[0]);
        assert_eq!(buffer.offsets[0], 15);
        // A later small node reuses the released block.
        buffer.tag_dirty(&[1]);
        buffer.ensure_ranges(2, &[1], |_, sizes| sizes[0] = 4, &mut changed);
        assert_eq!(buffer.offsets[1], 0);
    }

    #[test]
    fn counting_mesh_and_bmesh() {
        let faces = vec![(0, 4), (4, 3)];
        let node = MeshNodeData { faces: vec![0, 1], corners_num: 7 };
        assert_eq!(count_visible_corners_mesh(&faces, &[], &node), 7);
        assert_eq!(count_visible_tris_mesh(&faces, &[], &node), 3);
        assert_eq!(count_visible_tris_mesh(&faces, &[true, false], &node), 1);

        let bmesh = vec![BMeshNodeData {
            faces: vec![
                BMeshTriFace { verts: [0, 1, 2], hidden: false },
                BMeshTriFace { verts: [0, 1, 2], hidden: true },
            ],
        }];
        assert_eq!(calc_vert_counts_bmesh(&bmesh, &[0]), vec![3]);
        assert_eq!(calc_lines_index_counts_bmesh(&bmesh, &[0]), vec![6]);
    }

    #[test]
    fn index_builders() {
        let faces = vec![(0, 4)];
        let node = MeshNodeData { faces: vec![0], corners_num: 4 };
        let tris = vec![vec![[0, 1, 2], [0, 2, 3]]];
        assert_eq!(
            create_tri_index_mesh(&faces, &tris, &[], &node, 10),
            vec![10, 11, 12, 10, 12, 13]
        );
        assert_eq!(
            create_lines_index_faces(&faces, &[], &[0], 10),
            vec![10, 11, 11, 12, 12, 13, 13, 10]
        );

        let key = CcgKey { grid_size: 3, level: 1 };
        let grid_tris = create_tri_index_grids(&key, &[], false, &[0], false, 0);
        // 2x2 quads, 2 tris each.
        assert_eq!(grid_tris.len(), 24);
        assert_eq!(&grid_tris[0..6], &[0, 4, 1, 0, 3, 4]);
        let grid_lines = create_lines_index_grids(&key, &[], false, &[0], false, 0);
        assert_eq!(grid_lines.len(), 4 * 2 * 3);
    }

    #[test]
    fn extraction_orders() {
        let faces = vec![(0, 3)];
        let mut out = Vec::new();
        extract_data_vert_mesh(&faces, &[2, 0, 1], &[10, 20, 30], &[0], &mut out);
        assert_eq!(out, vec![30, 10, 20]);

        let bm_faces = vec![BMeshTriFace { verts: [0, 1, 2], hidden: false }];
        let mut out = Vec::new();
        extract_data_vert_bmesh(&bm_faces, &[10, 20, 30], &mut out);
        assert_eq!(out, vec![30, 10, 20]);
    }

    #[test]
    fn dirty_tagging() {
        let mut slot: Option<DrawCacheImpl> = None;
        let cache = ensure_draw_data(&mut slot);
        cache.attribute_vbos.insert(
            AttributeRequest::Custom(CustomRequest::Position),
            AttributeData::default(),
        );
        cache.attribute_vbos.insert(
            AttributeRequest::Generic("Col".into()),
            AttributeData::default(),
        );
        cache.tag_positions_changed(&[2]);
        cache.tag_attribute_changed(&[1], "Col");
        cache.tag_visibility_changed(&[0]);
        assert!(cache.attribute_vbos[&AttributeRequest::Custom(CustomRequest::Position)]
            .dirty_nodes[2]);
        assert!(cache.attribute_vbos[&AttributeRequest::Generic("Col".into())].dirty_nodes[1]);
        assert!(cache.dirty_topology[0]);
        cache.free_nodes_with_changed_topology(PbvhType::Mesh);
        assert!(cache.dirty_topology.is_empty());
    }

    #[test]
    fn coarse_and_formats() {
        let request = ViewportRequest { attributes: vec![], use_coarse_grids: true };
        assert!(use_coarse_buffers(PbvhType::Grids, &request));
        assert!(!use_coarse_buffers(PbvhType::Mesh, &request));
        assert_eq!(position_format().name, "pos");
        assert_eq!(normal_float_to_short([1.0, 0.0, -1.0]), [32767, 0, -32767, 0]);
        let orig = OrigMeshData {
            active_color: Some("Col".into()),
            ..Default::default()
        };
        let format = attribute_format(&orig, "Col", AttrType::ColorByte);
        assert!(format.aliases.contains(&"c".to_string()));
    }
}
