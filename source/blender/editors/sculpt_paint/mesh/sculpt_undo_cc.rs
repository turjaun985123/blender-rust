// Sculpt undo: per-PBVH-node swap storage, geometry steps, dyntopo log,
// background position compression, ED undo-system integration.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_undo.cc";
pub const ORIGINAL_LINES: u32 = 2610;
pub const STATUS: &str = "written-partial: PBVH/BMesh log internals, CustomData/attribute storage, ZSTD codec, threading/task pool";

pub const LOG_NAME: &str = "undo.sculpt";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum Type { #[default] None = 0, Position = 1, HideVert = 2, HideFace = 3,
    Mask = 4, DyntopoBegin = 5, DyntopoEnd = 6, Geometry = 7, FaceSet = 8,
    Color = 9 }
impl Type { pub fn is_dyntopo(self) -> bool {
    matches!(self, Self::DyntopoBegin | Self::DyntopoEnd) } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType { #[default] Mesh, Grids, BMesh }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node { pub position: Vec<[f32;3]>, pub orig_position: Vec<[f32;3]>,
    pub normal: Vec<[f32;3]>, pub col: Vec<[f32;4]>, pub mask: Vec<f32>,
    pub loop_col: Vec<[f32;4]>, pub vert_indices: Vec<i32>,
    pub unique_verts_num: i32, pub corner_indices: Vec<i32>,
    pub vert_hidden: Vec<bool>, pub face_hidden: Vec<bool>,
    pub grids: Vec<i32>, pub grid_hidden: Vec<Vec<bool>>,
    pub face_sets: Vec<i32>, pub face_indices: Vec<i32> }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttrDomain { #[default] Point, Corner }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SculptAttrRef { pub domain: Option<AttrDomain>, pub type_name: String,
    pub name: String, pub was_set: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGeometry { pub is_initialized: bool, pub verts_num: i32,
    pub edges_num: i32, pub corners_num: i32, pub faces_num: i32,
    pub positions: Vec<[f32;3]>, pub face_offsets: Vec<i32> }
#[derive(Clone, Debug, PartialEq)]
pub struct StepData { applied: bool, pub step_type: Type,
    pub object_name: String, pub active_shape_key_name: String,
    pub mesh_verts_num: i32, pub mesh_corners_num: i32,
    pub grids_num: i32, pub grid_size: i32, pub has_bm_entry: bool,
    pub geometry_enter: NodeGeometry, pub pivot_pos: [f32;3],
    pub pivot_rot: [f32;4], pub geometry_original: NodeGeometry,
    pub geometry_modified: NodeGeometry,
    pub undo_nodes_by_pbvh_node: Vec<(usize, Node)>, pub nodes: Vec<Node>,
    pub position_step_storage: Option<PositionUndoStorage>,
    pub undo_size: usize }
impl Default for StepData {
    fn default() -> Self { Self { applied: true, step_type: Type::None,
        object_name: String::new(), active_shape_key_name: String::new(),
        mesh_verts_num: 0, mesh_corners_num: 0, grids_num: 0, grid_size: 0,
        has_bm_entry: false, geometry_enter: NodeGeometry::default(),
        pivot_pos: [0.0;3], pivot_rot: [1.0,0.0,0.0,0.0],
        geometry_original: NodeGeometry::default(),
        geometry_modified: NodeGeometry::default(),
        undo_nodes_by_pbvh_node: Vec::new(), nodes: Vec::new(),
        position_step_storage: None, undo_size: 0 } }
}
impl StepData {
    pub fn needs_undo(&self) -> bool { self.applied }
    pub fn tag_needs_undo(&mut self) { self.applied = true; }
    pub fn tag_needs_redo(&mut self) { self.applied = false; }
}
pub mod compression {
    pub const ZSTD_LEVEL: i32 = 3;
    pub trait ByteRepr: Copy + Default {
        const SIZE: usize;
        fn write_bytes(&self, out: &mut Vec<u8>);
        fn read_bytes(bytes: &[u8]) -> Self;
    }
    impl ByteRepr for [f32; 3] {
        const SIZE: usize = 12;
        fn write_bytes(&self, out: &mut Vec<u8>) {
            for v in self { out.extend_from_slice(&v.to_le_bytes()); }
        }
        fn read_bytes(bytes: &[u8]) -> Self {
            [f32::from_le_bytes(bytes[0..4].try_into().unwrap()),
             f32::from_le_bytes(bytes[4..8].try_into().unwrap()),
             f32::from_le_bytes(bytes[8..12].try_into().unwrap())]
        }
    }
    impl ByteRepr for i32 {
        const SIZE: usize = 4;
        fn write_bytes(&self, out: &mut Vec<u8>) {
            out.extend_from_slice(&self.to_le_bytes());
        }
        fn read_bytes(bytes: &[u8]) -> Self {
            i32::from_le_bytes(bytes[0..4].try_into().unwrap())
        }
    }
    pub fn filter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
        if item_size == 0 { return src.to_vec(); }
        let items = src.len() / item_size;
        let mut out = vec![0u8; items * item_size];
        for lane in 0..item_size {
            let mut prev = 0u8;
            for i in 0..items {
                let byte = src[i * item_size + lane];
                out[lane * items + i] = byte.wrapping_sub(prev);
                prev = byte;
            }
        }
        out
    }
    pub fn unfilter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
        if item_size == 0 { return src.to_vec(); }
        let items = src.len() / item_size;
        let mut out = vec![0u8; items * item_size];
        for lane in 0..item_size {
            let mut prev = 0u8;
            for i in 0..items {
                let byte = src[lane * items + i].wrapping_add(prev);
                out[i * item_size + lane] = byte;
                prev = byte;
            }
        }
        out
    }
    /// Prefilter + packing standing in for the ZSTD frame at level 3.
    pub fn filter_compress<T: ByteRepr>(src: &[T], filter_buffer: &mut Vec<u8>,
                                        compress_buffer: &mut Vec<u8>) {
        let mut bytes = Vec::with_capacity(src.len() * T::SIZE);
        for v in src { v.write_bytes(&mut bytes); }
        *filter_buffer = filter_transpose_delta(&bytes, T::SIZE);
        compress_buffer.clear();
        compress_buffer.extend_from_slice(&(src.len() as u64).to_le_bytes());
        let mut i = 0;
        while i < filter_buffer.len() {
            let byte = filter_buffer[i];
            let mut run = 1usize;
            while i + run < filter_buffer.len() && filter_buffer[i + run] == byte
                && run < 255 { run += 1; }
            compress_buffer.push(run as u8);
            compress_buffer.push(byte);
            i += run;
        }
    }
    pub fn filter_decompress<T: ByteRepr>(src: &[u8], buffer: &mut Vec<u8>,
                                          dst: &mut Vec<T>) {
        dst.clear();
        if src.len() < 8 { return; }
        let count = u64::from_le_bytes(src[..8].try_into().unwrap()) as usize;
        buffer.clear();
        let mut i = 8;
        while i + 1 < src.len() {
            buffer.extend(std::iter::repeat_n(src[i + 1], src[i] as usize));
            i += 2;
        }
        let bytes = unfilter_transpose_delta(buffer, T::SIZE);
        if bytes.len() < count * T::SIZE { return; }
        *dst = (0..count).map(|idx| T::read_bytes(
            &bytes[idx * T::SIZE..(idx + 1) * T::SIZE])).collect();
    }
}
/// Background-compressed position storage; undo/redo swap the compressed
/// arrays. Compression runs eagerly here instead of on a low-priority pool.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PositionUndoStorage { pub multires_undo: bool,
    pub compressed_indices: Vec<Vec<u8>>,
    pub compressed_positions: Vec<Vec<u8>>,
    pub unique_verts_nums: Vec<i32>,
    pub compression_ready: bool, pub compression_started: bool }
impl PositionUndoStorage {
    pub fn new(step: &mut StepData) -> Self {
        let nodes = std::mem::take(&mut step.nodes);
        let multires_undo = step.grids_num != 0;
        let unique_verts_nums = if multires_undo { Vec::new() } else {
            nodes.iter().map(|n| n.unique_verts_num).collect() };
        let mut storage = Self { multires_undo, unique_verts_nums,
            compression_started: true, ..Default::default() };
        storage.compress_fn(nodes, &mut step.undo_size);
        storage
    }
    fn compress_fn(&mut self, nodes: Vec<Node>, undo_size: &mut usize) {
        let (mut filtered, mut compressed) = (Vec::new(), Vec::new());
        for node in &nodes {
            let indices = if self.multires_undo { &node.grids }
                          else { &node.vert_indices };
            compression::filter_compress(indices, &mut filtered, &mut compressed);
            self.compressed_indices.push(compressed.clone());
            let positions = if !node.orig_position.is_empty() {
                &node.orig_position } else { &node.position };
            compression::filter_compress(positions, &mut filtered, &mut compressed);
            self.compressed_positions.push(compressed.clone());
        }
        *undo_size += self.compressed_indices.iter().map(|v| v.len()).sum::<usize>()
            + self.compressed_positions.iter().map(|v| v.len()).sum::<usize>();
        self.compression_ready = true;
    }
    pub fn ensure_compression_complete(&self) -> bool { self.compression_ready }
    pub fn decompress_node(&self, index: usize) -> Option<(Vec<i32>, Vec<[f32;3]>)> {
        let mut buffer = Vec::new();
        let mut indices = Vec::new();
        let mut positions = Vec::new();
        compression::filter_decompress(self.compressed_indices.get(index)?,
                                       &mut buffer, &mut indices);
        compression::filter_decompress(self.compressed_positions.get(index)?,
                                       &mut buffer, &mut positions);
        Some((indices, positions))
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SculptUndoStep { pub data: StepData, pub is_applied: bool,
    pub use_memfile_step: bool, pub data_size: usize,
    pub active_color_start: SculptAttrRef, pub active_color_end: SculptAttrRef }
pub fn step_memory_size_get(step: &mut SculptUndoStep, is_sculpt_type: bool) -> usize {
    if !is_sculpt_type { return 0; }
    if let Some(storage) = &step.data.position_step_storage {
        storage.ensure_compression_complete();
    }
    step.data.undo_size
}
pub fn use_multires_undo(step: &StepData, has_subdiv_ccg: bool) -> bool {
    step.grids_num != 0 && has_subdiv_ccg
}
pub fn topology_matches(step: &StepData, verts_num: i32, corners_num: i32,
                        grids_num: i32, grid_size: i32, has_subdiv_ccg: bool) -> bool {
    if use_multires_undo(step, has_subdiv_ccg) {
        step.grids_num == grids_num && step.grid_size == grid_size
    } else {
        step.mesh_verts_num == verts_num && step.mesh_corners_num == corners_num
    }
}
pub fn indices_contain_true(data: &[bool], indices: &[i32]) -> bool {
    indices.iter().any(|&i| data.get(i as usize).copied().unwrap_or(false))
}
/// Returns the 1-based shape-key index to activate, if it must change.
pub fn restore_active_shape_key(active_name: Option<&str>, step: &StepData,
                                key_names: &[&str]) -> Option<usize> {
    if active_name == Some(step.active_shape_key_name.as_str()) { return None; }
    key_names.iter().position(|n| *n == step.active_shape_key_name).map(|i| i + 1)
}
pub fn swap_indexed_data<T: Copy>(full: &mut [T], indices: &[i32], indexed: &mut [T]) {
    // Upstream swaps full[indices[i]] with indexed[i] positionally.
    for (i, &idx) in indices.iter().enumerate() {
        if let (Some(f), Some(v)) = (full.get_mut(idx as usize), indexed.get_mut(i)) {
            std::mem::swap(f, v);
        }
    }
}
pub fn restore_position_mesh(positions: &mut [[f32;3]], undo_positions: &mut [[f32;3]],
                             verts: &[i32], unique_verts_num: usize) {
    let n = unique_verts_num.min(undo_positions.len()).min(verts.len());
    swap_indexed_data(positions, &verts[..n], &mut undo_positions[..n]);
}
pub fn restore_position_grids(positions: &mut [[f32;3]], undo_data: &mut [[f32;3]],
                              grids: &[i32], grid_area: usize) {
    for (i, &grid) in grids.iter().enumerate() {
        for offset in 0..grid_area {
            let (a, b) = (grid as usize * grid_area + offset, i * grid_area + offset);
            if a < positions.len() && b < undo_data.len() {
                std::mem::swap(&mut positions[a], &mut undo_data[b]);
            }
        }
    }
}
pub fn restore_vert_visibility_mesh(hide_vert: &mut [bool], node: &mut Node,
                                    verts: &[i32]) {
    for (i, &vert) in verts.iter().enumerate() {
        if let (Some(h), Some(u)) = (hide_vert.get_mut(vert as usize),
                                     node.vert_hidden.get_mut(i)) {
            if *u != *h { *u = !*u; *h = !*h; }
        }
    }
}
pub fn restore_vert_visibility_grids(grid_hidden: &mut Vec<Vec<bool>>, node: &mut Node) {
    if node.grid_hidden.is_empty() { grid_hidden.clear(); return; }
    for (i, stored) in node.grid_hidden.iter_mut().enumerate() {
        if let Some(&grid) = node.grids.get(i) {
            if let Some(current) = grid_hidden.get_mut(grid as usize) {
                std::mem::swap(current, stored);
            }
        }
    }
}
pub fn restore_hidden_face(hide_poly: &mut [bool], node: &mut Node, faces: &[i32]) {
    for (i, &face) in faces.iter().enumerate() {
        if let (Some(h), Some(u)) = (hide_poly.get_mut(face as usize),
                                     node.face_hidden.get_mut(i)) {
            if *u != *h { *u = !*u; *h = !*h; }
        }
    }
}
pub fn restore_color(domain: AttrDomain, colors: &mut [[f32;4]], node: &mut Node) {
    match domain {
        AttrDomain::Point if !node.col.is_empty() => {
            swap_indexed_data(colors, &node.vert_indices.clone(), &mut node.col);
        }
        AttrDomain::Corner if !node.loop_col.is_empty() => {
            swap_indexed_data(colors, &node.corner_indices.clone(), &mut node.loop_col);
        }
        _ => {}
    }
}
pub fn restore_mask_mesh(mask: &mut [f32], node: &mut Node, verts: &[i32],
                         modified_verts: &mut [bool]) {
    for (i, &vert) in verts.iter().enumerate() {
        if let (Some(m), Some(u)) = (mask.get_mut(vert as usize),
                                     node.mask.get_mut(i)) {
            if *m != *u {
                std::mem::swap(m, u);
                if let Some(flag) = modified_verts.get_mut(vert as usize) {
                    *flag = true;
                }
            }
        }
    }
}
pub fn restore_mask_grids(masks: &mut [f32], node: &mut Node, grid_area: usize,
                          modified_grids: &mut [bool]) {
    for (i, &grid) in node.grids.iter().enumerate() {
        let mut changed = false;
        for offset in 0..grid_area {
            let (a, b) = (grid as usize * grid_area + offset, i * grid_area + offset);
            if a < masks.len() && b < node.mask.len() && masks[a] != node.mask[b] {
                std::mem::swap(&mut masks[a], &mut node.mask[b]);
                changed = true;
            }
        }
        if changed {
            if let Some(flag) = modified_grids.get_mut(grid as usize) { *flag = true; }
        }
    }
}
pub fn restore_face_sets(face_sets: &mut [i32], node: &mut Node,
                         modified_faces: &mut [bool]) -> bool {
    let mut any = false;
    for (i, &face) in node.face_indices.iter().enumerate() {
        if let (Some(current), Some(stored)) = (face_sets.get_mut(face as usize),
                                                node.face_sets.get_mut(i)) {
            if *stored != *current {
                std::mem::swap(current, stored);
                if let Some(flag) = modified_faces.get_mut(face as usize) {
                    *flag = true;
                }
                any = true;
            }
        }
    }
    any
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BMeshRestorePlan { #[default] LogUndo, LogRedo }
pub fn bmesh_restore_generic(step: &StepData) -> (BMeshRestorePlan, bool) {
    let plan = if step.needs_undo() { BMeshRestorePlan::LogUndo }
               else { BMeshRestorePlan::LogRedo };
    (plan, step.step_type == Type::Mask)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMeshEnablePlan { pub use_toolflags: bool, pub mask_layer: &'static str,
    pub from_existing_entries: bool }
pub fn bmesh_enable() -> BMeshEnablePlan {
    BMeshEnablePlan { use_toolflags: false, mask_layer: ".sculpt_mask",
                      from_existing_entries: true }
}
pub fn bmesh_handle_dyntopo_begin() -> BMeshRestorePlan { BMeshRestorePlan::LogRedo }
pub fn bmesh_handle_dyntopo_end() -> (BMeshRestorePlan, bool) {
    (BMeshRestorePlan::LogUndo, true)
}
pub fn store_geometry_data(geometry: &mut NodeGeometry, verts_num: i32,
    edges_num: i32, corners_num: i32, faces_num: i32,
    positions: &[[f32;3]], face_offsets: &[i32]) {
    debug_assert!(!geometry.is_initialized);
    geometry.is_initialized = true;
    geometry.verts_num = verts_num;
    geometry.edges_num = edges_num;
    geometry.corners_num = corners_num;
    geometry.faces_num = faces_num;
    geometry.positions = positions.to_vec();
    geometry.face_offsets = face_offsets.to_vec();
}
pub fn restore_geometry_data(geometry: &NodeGeometry, positions: &mut Vec<[f32;3]>,
                             face_offsets: &mut Vec<i32>) -> (i32, i32, i32, i32) {
    debug_assert!(geometry.is_initialized);
    *positions = geometry.positions.clone();
    *face_offsets = geometry.face_offsets.clone();
    (geometry.verts_num, geometry.edges_num,
     geometry.corners_num, geometry.faces_num)
}
pub fn geometry_free_data(geometry: &mut NodeGeometry) {
    *geometry = NodeGeometry::default();
}
pub fn restore_geometry(step: &StepData, positions: &mut Vec<[f32;3]>,
                        face_offsets: &mut Vec<i32>) {
    let geometry = if step.needs_undo() { &step.geometry_original }
                   else { &step.geometry_modified };
    restore_geometry_data(geometry, positions, face_offsets);
}
pub fn restore_from_bmesh_enter_geometry(step: &StepData,
    positions: &mut Vec<[f32;3]>, face_offsets: &mut Vec<i32>) {
    restore_geometry_data(&step.geometry_enter, positions, face_offsets);
}
pub fn has_bmesh_log_entry(step: Option<&StepData>) -> bool {
    step.map(|s| s.has_bm_entry).unwrap_or(false)
}
pub fn refine_subdiv(grids_num: i32, grid_size: i32) -> (i32, i32) {
    (grids_num, grid_size)
}
/// Restore dispatch over all nodes of a step (swap semantics per type).
pub fn restore_list(step: &mut StepData, positions: &mut [[f32;3]],
                    mask: &mut [f32], hide_vert: &mut [bool],
                    hide_poly: &mut [bool], colors: &mut [[f32;4]],
                    face_sets: &mut [i32]) {
    let nodes = std::mem::take(&mut step.nodes);
    let mut nodes = nodes;
    for node in &mut nodes {
        match step.step_type {
            Type::Position => {
                let verts = node.vert_indices.clone();
                let unique = node.unique_verts_num.max(0) as usize;
                let mut undo = if !node.orig_position.is_empty() {
                    std::mem::take(&mut node.orig_position)
                } else { std::mem::take(&mut node.position) };
                restore_position_mesh(positions, &mut undo, &verts, unique);
                node.position = undo;
            }
            Type::HideVert => {
                let verts = node.vert_indices.clone();
                restore_vert_visibility_mesh(hide_vert, node, &verts);
            }
            Type::HideFace => {
                let faces = node.face_indices.clone();
                restore_hidden_face(hide_poly, node, &faces);
            }
            Type::Mask => {
                let verts = node.vert_indices.clone();
                let mut modified = vec![false; mask.len()];
                restore_mask_mesh(mask, node, &verts, &mut modified);
            }
            Type::Color => restore_color(AttrDomain::Point, colors, node),
            Type::FaceSet => {
                let mut modified = vec![false; face_sets.len()];
                restore_face_sets(face_sets, node, &mut modified);
            }
            _ => {}
        }
    }
    step.nodes = nodes;
    if step.needs_undo() { step.tag_needs_redo(); } else { step.tag_needs_undo(); }
}
pub fn free_step_data(step: &mut StepData) { *step = StepData::default(); }
pub fn get_node<'a>(step: &'a StepData, node_index: usize,
                    step_type: Type) -> Option<&'a Node> {
    if step.step_type != step_type { return None; }
    step.nodes.get(node_index)
}
pub fn store_positions_mesh(positions: &[[f32;3]], verts: &[i32], node: &mut Node) {
    node.vert_indices = verts.to_vec();
    node.unique_verts_num = verts.len() as i32;
    node.position = verts.iter()
        .map(|&v| positions.get(v as usize).copied().unwrap_or([0.0;3])).collect();
}
pub fn store_positions_grids(positions: &[[f32;3]], grids: &[i32],
                             grid_area: usize, node: &mut Node) {
    node.grids = grids.to_vec();
    node.position = grids.iter().flat_map(|&g| {
        (0..grid_area).map(move |o| positions
            .get(g as usize * grid_area + o).copied().unwrap_or([0.0;3]))
    }).collect();
}
pub fn store_vert_visibility_mesh(hide_vert: &[bool], verts: &[i32], node: &mut Node) {
    node.vert_hidden = verts.iter()
        .map(|&v| hide_vert.get(v as usize).copied().unwrap_or(false)).collect();
}
pub fn store_vert_visibility_grids(grid_hidden: &[Vec<bool>], grids: &[i32],
                                   node: &mut Node) {
    node.grids = grids.to_vec();
    node.grid_hidden = grids.iter()
        .map(|&g| grid_hidden.get(g as usize).cloned().unwrap_or_default()).collect();
}
pub fn store_face_visibility(hide_poly: &[bool], faces: &[i32], node: &mut Node) {
    node.face_indices = faces.to_vec();
    node.face_hidden = faces.iter()
        .map(|&f| hide_poly.get(f as usize).copied().unwrap_or(false)).collect();
}
pub fn store_mask_mesh(mask: &[f32], verts: &[i32], node: &mut Node) {
    node.mask = verts.iter()
        .map(|&v| mask.get(v as usize).copied().unwrap_or(0.0)).collect();
}
pub fn store_mask_grids(masks: &[f32], grids: &[i32], grid_area: usize,
                        node: &mut Node) {
    node.grids = grids.to_vec();
    node.mask = grids.iter().flat_map(|&g| {
        (0..grid_area).map(move |o| masks
            .get(g as usize * grid_area + o).copied().unwrap_or(0.0))
    }).collect();
}
pub fn store_color(colors: &[[f32;4]], verts: &[i32], corners: &[i32],
                   domain: AttrDomain, node: &mut Node) {
    match domain {
        AttrDomain::Point => {
            node.vert_indices = verts.to_vec();
            node.col = verts.iter()
                .map(|&v| colors.get(v as usize).copied().unwrap_or([0.0;4])).collect();
        }
        AttrDomain::Corner => {
            node.corner_indices = corners.to_vec();
            node.loop_col = corners.iter()
                .map(|&c| colors.get(c as usize).copied().unwrap_or([0.0;4])).collect();
        }
    }
}
pub fn geometry_get(step: &mut StepData) -> &mut NodeGeometry {
    if !step.geometry_original.is_initialized {
        &mut step.geometry_original
    } else { &mut step.geometry_modified }
}
pub fn geometry_push(step: &mut StepData, verts_num: i32, edges_num: i32,
    corners_num: i32, faces_num: i32, positions: &[[f32;3]],
    face_offsets: &[i32]) {
    let geometry = geometry_get(step);
    store_geometry_data(geometry, verts_num, edges_num, corners_num, faces_num,
                        positions, face_offsets);
}
pub fn store_face_sets(face_sets: &[i32], faces: &[i32], node: &mut Node) {
    node.face_indices = faces.to_vec();
    node.face_sets = faces.iter()
        .map(|&f| face_sets.get(f as usize).copied().unwrap_or(0)).collect();
}
/// Fill a fresh undo node from current mesh data, per step type.
#[allow(clippy::too_many_arguments)]
pub fn fill_node_data_mesh(step_type: Type, verts: &[i32], faces: &[i32],
    positions: &[[f32;3]], mask: &[f32], hide_vert: &[bool], hide_poly: &[bool],
    colors: &[[f32;4]], face_sets: &[i32], node: &mut Node) {
    match step_type {
        Type::Position => store_positions_mesh(positions, verts, node),
        Type::HideVert => store_vert_visibility_mesh(hide_vert, verts, node),
        Type::HideFace => store_face_visibility(hide_poly, faces, node),
        Type::Mask => store_mask_mesh(mask, verts, node),
        Type::Color => store_color(colors, verts, &[], AttrDomain::Point, node),
        Type::FaceSet => store_face_sets(face_sets, faces, node),
        _ => {}
    }
    if node.vert_indices.is_empty() { node.vert_indices = verts.to_vec(); }
}
pub fn fill_node_data_grids(step_type: Type, grids: &[i32], grid_area: usize,
    positions: &[[f32;3]], masks: &[f32],
    grid_hidden: &[Vec<bool>], node: &mut Node) {
    match step_type {
        Type::Position => store_positions_grids(positions, grids, grid_area, node),
        Type::HideVert => store_vert_visibility_grids(grid_hidden, grids, node),
        Type::Mask => store_mask_grids(masks, grids, grid_area, node),
        _ => { node.grids = grids.to_vec(); }
    }
}
pub fn ensure_node(step: &mut StepData, pbvh_node: usize) -> (&mut Node, bool) {
    if let Some(pos) = step.undo_nodes_by_pbvh_node.iter()
        .position(|(n, _)| *n == pbvh_node) {
        (&mut step.undo_nodes_by_pbvh_node[pos].1, false)
    } else {
        step.undo_nodes_by_pbvh_node.push((pbvh_node, Node::default()));
        let last = step.undo_nodes_by_pbvh_node.len() - 1;
        (&mut step.undo_nodes_by_pbvh_node[last].1, true)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoStack { pub steps: Vec<SculptUndoStep>, pub active: Option<usize> }
impl UndoStack {
    pub fn get_active_step(&mut self) -> &mut SculptUndoStep {
        if self.active.is_none() {
            self.steps.push(SculptUndoStep::default());
            self.active = Some(self.steps.len() - 1);
        }
        &mut self.steps[self.active.unwrap()]
    }
}
pub fn push_node(stack: &mut UndoStack, pbvh_node: usize, step_type: Type,
                 has_bmesh: bool) -> bool {
    let step = stack.get_active_step();
    if has_bmesh || step_type.is_dyntopo() {
        step.data.step_type = step_type;
        return true;
    }
    if step.data.step_type == Type::None { step.data.step_type = step_type; }
    debug_assert!(step.data.step_type == step_type);
    let (_, is_new) = ensure_node(&mut step.data, pbvh_node);
    is_new
}
pub fn push_nodes(stack: &mut UndoStack, nodes: &[usize], step_type: Type,
                  has_bmesh: bool) -> usize {
    nodes.iter().filter(|&&n| push_node(stack, n, step_type, has_bmesh)).count()
}
pub fn save_active_attribute(name: Option<&str>, domain: Option<AttrDomain>,
                             type_name: &str, attr: &mut SculptAttrRef) {
    attr.name = String::new();
    attr.was_set = false;
    if let Some(name) = name {
        attr.name = name.to_string();
        attr.domain = domain;
        attr.type_name = type_name.to_string();
        attr.was_set = true;
    }
}
pub fn save_common_data(object_name: &str, active_shape_key: Option<&str>,
                        step: &mut SculptUndoStep) {
    step.data.object_name = object_name.to_string();
    step.data.active_shape_key_name = active_shape_key.unwrap_or("").to_string();
    step.active_color_end = step.active_color_start.clone();
}
pub fn push_begin_ex(stack: &mut UndoStack, object_name: &str, _name: &str,
    kind: PbvhType, verts_num: i32, corners_num: i32, grids_num: i32,
    grid_size: i32, pivot_pos: [f32;3], pivot_rot: [f32;4]) {
    stack.steps.push(SculptUndoStep::default());
    stack.active = Some(stack.steps.len() - 1);
    let step = stack.get_active_step();
    save_common_data(object_name, None, step);
    match kind {
        PbvhType::Mesh | PbvhType::BMesh => {
            step.data.mesh_verts_num = verts_num;
            step.data.mesh_corners_num = corners_num;
        }
        PbvhType::Grids => {
            step.data.grids_num = grids_num;
            step.data.grid_size = grid_size;
        }
    }
    step.data.pivot_pos = pivot_pos;
    step.data.pivot_rot = pivot_rot;
}
pub fn push_begin(stack: &mut UndoStack, object_name: &str, operator_name: &str,
    kind: PbvhType, verts_num: i32, corners_num: i32, grids_num: i32,
    grid_size: i32, pivot_pos: [f32;3], pivot_rot: [f32;4]) {
    push_begin_ex(stack, object_name, operator_name, kind, verts_num,
                  corners_num, grids_num, grid_size, pivot_pos, pivot_rot);
}
pub fn push_enter_sculpt_mode(stack: &mut UndoStack, object_name: &str,
                              operator_name: &str) {
    push_begin_ex(stack, object_name, operator_name, PbvhType::Mesh,
                  0, 0, 0, 0, [0.0;3], [1.0,0.0,0.0,0.0]);
    stack.get_active_step().data.step_type = Type::None;
}
pub fn node_size_in_bytes(node: &Node) -> usize {
    std::mem::size_of::<Node>()
        + node.position.len() * 12 + node.orig_position.len() * 12
        + node.normal.len() * 12 + node.col.len() * 16 + node.mask.len() * 4
        + node.loop_col.len() * 16 + node.vert_indices.len() * 4
        + node.corner_indices.len() * 4 + node.vert_hidden.len() / 8
        + node.face_hidden.len() / 8 + node.grids.len() * 4
        + node.grid_hidden.iter().map(|g| g.len()).sum::<usize>() / 8
        + node.face_sets.len() * 4 + node.face_indices.len() * 4
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PushEndPlan { pub push_step: bool, pub limit_steps: bool,
    pub file_modified: bool }
pub fn push_end_ex(stack: &mut UndoStack, use_nested_undo: bool,
                   op_undo_depth: i32) -> PushEndPlan {
    let step = stack.get_active_step();
    let moved: Vec<Node> = step.data.undo_nodes_by_pbvh_node.drain(..)
        .map(|(_, node)| node).collect();
    step.data.nodes.extend(moved);
    for node in &mut step.data.nodes { node.normal = Vec::new(); }
    if step.data.step_type == Type::Position {
        let storage = PositionUndoStorage::new(&mut step.data);
        step.data.position_step_storage = Some(storage);
    } else {
        step.data.undo_size = step.data.nodes.iter().map(node_size_in_bytes).sum();
    }
    let push = op_undo_depth == 0 || use_nested_undo;
    PushEndPlan { push_step: push, limit_steps: op_undo_depth == 0,
                  file_modified: push }
}
pub fn push_end(stack: &mut UndoStack, op_undo_depth: i32) -> PushEndPlan {
    push_end_ex(stack, false, op_undo_depth)
}
pub fn set_active_layer(attr_ref: &SculptAttrRef, existing: &[&str]) -> Option<String> {
    if attr_ref.name.is_empty() { return None; }
    // Recreate the attribute with its stored domain/type if it vanished.
    let _recreate = !existing.contains(&attr_ref.name.as_str());
    Some(attr_ref.name.clone())
}
pub fn step_encode_init(step: &mut SculptUndoStep) {
    *step = SculptUndoStep::default();
}
pub fn step_encode(step: &mut SculptUndoStep) -> bool {
    step.data_size = step.data.undo_size;
    if step.data.step_type == Type::DyntopoEnd { step.use_memfile_step = true; }
    step.is_applied = true;
    // Type::None (entering sculpt mode) does not flush data.
    step.data.step_type != Type::None
}
pub fn step_decode_undo_impl(step: &mut SculptUndoStep) {
    debug_assert!(step.is_applied);
    step.is_applied = false;
    step.data.tag_needs_redo();
}
pub fn step_decode_redo_impl(step: &mut SculptUndoStep) {
    debug_assert!(!step.is_applied);
    step.is_applied = true;
    step.data.tag_needs_undo();
}
/// Undo walks backwards over consecutive sculpt steps that are applied.
pub fn step_decode_undo(steps: &mut [SculptUndoStep], index: usize) -> Vec<usize> {
    let mut decoded = Vec::new();
    let mut i = index as i64;
    while i >= 0 && steps[i as usize].is_applied {
        step_decode_undo_impl(&mut steps[i as usize]);
        decoded.push(i as usize);
        i -= 1;
    }
    decoded
}
pub fn step_decode_redo(steps: &mut [SculptUndoStep], index: usize) -> Vec<usize> {
    let mut decoded = Vec::new();
    let mut i = index;
    while i < steps.len() && !steps[i].is_applied {
        step_decode_redo_impl(&mut steps[i]);
        decoded.push(i);
        i += 1;
    }
    decoded
}
pub fn step_decode(steps: &mut [SculptUndoStep], index: usize,
                   direction: i32) -> Vec<usize> {
    if direction < 0 { step_decode_undo(steps, index) }
    else { step_decode_redo(steps, index) }
}
pub fn step_free(step: &mut SculptUndoStep) {
    free_step_data(&mut step.data);
    *step = SculptUndoStep::default();
}
pub fn geometry_begin_ex(stack: &mut UndoStack, object_name: &str, name: &str,
    verts_num: i32, edges_num: i32, corners_num: i32, faces_num: i32,
    positions: &[[f32;3]], face_offsets: &[i32]) {
    push_begin_ex(stack, object_name, name, PbvhType::Mesh, verts_num,
                  corners_num, 0, 0, [0.0;3], [1.0,0.0,0.0,0.0]);
    let step = stack.get_active_step();
    step.data.step_type = Type::Geometry;
    geometry_push(&mut step.data, verts_num, edges_num, corners_num, faces_num,
                  positions, face_offsets);
}
pub fn geometry_begin(stack: &mut UndoStack, object_name: &str,
    operator_name: &str, verts_num: i32, edges_num: i32, corners_num: i32,
    faces_num: i32, positions: &[[f32;3]], face_offsets: &[i32]) {
    geometry_begin_ex(stack, object_name, operator_name, verts_num, edges_num,
                      corners_num, faces_num, positions, face_offsets);
}
pub fn calculate_node_geometry_allocated_size(geometry: &NodeGeometry) -> usize {
    geometry.positions.len() * 12 + geometry.face_offsets.len() * 4
}
pub fn estimate_geometry_step_size(step: &StepData) -> usize {
    calculate_node_geometry_allocated_size(&step.geometry_original)
        + calculate_node_geometry_allocated_size(&step.geometry_modified)
}
pub fn geometry_end(stack: &mut UndoStack, verts_num: i32, edges_num: i32,
    corners_num: i32, faces_num: i32, positions: &[[f32;3]],
    face_offsets: &[i32]) {
    let step = stack.get_active_step();
    geometry_push(&mut step.data, verts_num, edges_num, corners_num, faces_num,
                  positions, face_offsets);
    step.data.undo_size = estimate_geometry_step_size(&step.data);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoTypeDef { pub identifier: &'static str, pub has_poll: bool,
    pub decode_active_step: bool, pub step_encode_init: &'static str,
    pub step_encode: &'static str, pub step_decode: &'static str,
    pub step_free: &'static str }
pub fn register_type() -> UndoTypeDef {
    UndoTypeDef { identifier: "SCULPT", has_poll: false,
        decode_active_step: true, step_encode_init: "step_encode_init",
        step_encode: "step_encode", step_decode: "step_decode",
        step_free: "step_free" }
}
pub fn use_multires_mesh(in_sculpt_mode: bool, has_multires_modifier: bool) -> bool {
    in_sculpt_mode && has_multires_modifier
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MultiresMeshPlan { #[default] SculptGeometry, GenericUndoPush }
pub fn push_multires_mesh_begin(in_sculpt: bool, has_multires: bool) -> MultiresMeshPlan {
    if use_multires_mesh(in_sculpt, has_multires) {
        MultiresMeshPlan::SculptGeometry
    } else { MultiresMeshPlan::GenericUndoPush }
}
pub fn push_multires_mesh_end(in_sculpt: bool, has_multires: bool) -> MultiresMeshPlan {
    push_multires_mesh_begin(in_sculpt, has_multires)
}
/// Original-position lookup used by brushes (orig data from the undo step).
pub fn orig_position_data_lookup_mesh<'a>(step: &'a StepData,
    node_index: usize) -> Option<&'a [[f32;3]]> {
    let node = get_node(step, node_index, Type::Position)?;
    if node.orig_position.is_empty() { Some(&node.position) }
    else { Some(&node.orig_position) }
}
pub fn orig_color_data_lookup_mesh(step: &StepData,
    node_index: usize) -> Option<&[[f32;4]]> {
    get_node(step, node_index, Type::Color).map(|n| n.col.as_slice())
}
pub fn orig_face_set_data_lookup_mesh(step: &StepData,
    node_index: usize) -> Option<&[i32]> {
    get_node(step, node_index, Type::FaceSet).map(|n| n.face_sets.as_slice())
}
pub fn orig_mask_data_lookup_mesh(step: &StepData,
    node_index: usize) -> Option<&[f32]> {
    get_node(step, node_index, Type::Mask).map(|n| n.mask.as_slice())
}
pub fn orig_position_data_gather_bmesh(stored: &[[f32;3]], indices: &[i32],
    positions: &mut [[f32;3]], normals: &mut [[f32;3]],
    stored_normals: &[[f32;3]]) {
    for (i, &idx) in indices.iter().enumerate() {
        if let (Some(p), Some(s)) = (positions.get_mut(i),
                                     stored.get(idx as usize)) { *p = *s; }
        if let (Some(n), Some(s)) = (normals.get_mut(i),
                                     stored_normals.get(idx as usize)) { *n = *s; }
    }
}
pub fn restore_position_from_undo_step(step: &mut StepData,
                                       positions: &mut [[f32;3]]) {
    let (mut mask, mut hide_v, mut hide_f) =
        (Vec::new(), Vec::new(), Vec::new());
    let (mut colors, mut face_sets) = (Vec::new(), Vec::new());
    restore_list(step, positions, &mut mask, &mut hide_v, &mut hide_f,
                 &mut colors, &mut face_sets);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn push_restore_swap_cycle() {
        let mut stack = UndoStack::default();
        push_begin(&mut stack, "Cube", "Sculpt", PbvhType::Mesh,
                   2, 0, 0, 0, [0.0;3], [1.0,0.0,0.0,0.0]);
        assert!(push_node(&mut stack, 0, Type::Position, false));
        assert!(!push_node(&mut stack, 0, Type::Position, false));
        let positions = [[0.0;3],[1.0,0.0,0.0]];
        {
            let step = stack.get_active_step();
            let (node, _) = ensure_node(&mut step.data, 0);
            store_positions_mesh(&positions, &[0,1], node);
        }
        let plan = push_end(&mut stack, 0);
        assert!(plan.push_step && plan.limit_steps);
        let step = stack.get_active_step();
        assert!(step.data.position_step_storage.is_some());
        let (indices, stored) = step.data.position_step_storage.as_ref()
            .unwrap().decompress_node(0).unwrap();
        assert_eq!(indices, vec![0,1]);
        assert_eq!(stored, positions.to_vec());
    }
    #[test] fn types_geometry_and_decode() {
        assert_eq!(register_type().identifier, "SCULPT");
        assert_eq!(LOG_NAME, "undo.sculpt");
        let mut stack = UndoStack::default();
        geometry_begin(&mut stack, "Cube", "Trim", 1, 0, 0, 0,
                       &[[0.0;3]], &[0]);
        geometry_end(&mut stack, 1, 0, 0, 0, &[[1.0,0.0,0.0]], &[0]);
        let step = stack.get_active_step();
        assert!(step.data.geometry_original.is_initialized);
        assert!(step.data.geometry_modified.is_initialized);
        assert!(step.data.undo_size > 0);
        let mut steps = vec![SculptUndoStep { is_applied: true, ..Default::default() },
                             SculptUndoStep { is_applied: true, ..Default::default() }];
        assert_eq!(step_decode(&mut steps, 1, -1), vec![1,0]);
        assert_eq!(step_decode(&mut steps, 0, 1), vec![0,1]);
        let mut mask = vec![0.0f32, 1.0];
        let mut node = Node { mask: vec![1.0, 0.0], ..Default::default() };
        let mut modified = vec![false;2];
        restore_mask_mesh(&mut mask, &mut node, &[0,1], &mut modified);
        assert_eq!(mask, vec![1.0,0.0]);
        assert_eq!(node.mask, vec![0.0,1.0]);
    }
}
