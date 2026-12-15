//! Texture-paint pixel encoding for the paint BVH.
//!
//! For each leaf node, the UV triangles of its faces (plus border-
//! extension duplicates from neighbouring islands) are rasterized
//! into image tiles; covered pixels are packed as row runs, each
//! run segment tagged with the UV primitive that owns it, and each
//! primitive carries an affine pixel->object-position map so brushes
//! can evaluate position/normal per pixel without barycentrics.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_pixels.cc";
pub const ORIGINAL_LINES: usize = 639;
pub const STATUS: &str = "written-partial: Image/ImageUser/ImBuf acquisition and UDIM tile enumeration from DNA, depsgraph evaluated positions and active-UV lookup, KD-tree search-data build (brute-force nearest provided), seam copy_update call (pixels_copy unit), parallel node encoding";

use std::collections::HashMap;

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub const USE_WATERTIGHT_CHECK: bool = false;

// ----- duplicated neighbour types (self-contained file) -----
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub face_offsets: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_verts: Vec<i32>,
    pub uv_map: Vec<Float2>,
    pub vert_positions: Vec<Float3>,
    pub uv_island_ids: Vec<i32>,
    pub uv_island_len: i64,
}
impl MeshData {
    pub fn face_tri_range(&self, face: usize) -> std::ops::Range<usize> {
        let start: usize = (0..face).map(|f| {
            (self.face_offsets[f+1] - self.face_offsets[f]).max(2) as usize - 2
        }).sum();
        let n = (self.face_offsets[face+1] - self.face_offsets[face]).max(2) as usize - 2;
        start..start + n
    }
    pub fn tri_uvs(&self, tri: usize) -> [Float2; 3] {
        let ct = self.corner_tris[tri];
        [self.uv_map[ct[0] as usize], self.uv_map[ct[1] as usize],
         self.uv_map[ct[2] as usize]]
    }
    pub fn tri_positions(&self, tri: usize) -> [Float3; 3] {
        let ct = self.corner_tris[tri];
        [0, 1, 2].map(|k| self.vert_positions
            [self.corner_verts[ct[k] as usize] as usize])
    }
}

#[derive(Clone, Debug)]
pub struct MaskTile {
    pub udim_offset: Float2,
    pub mask_resolution: [i32; 2],
    pub mask: Vec<u16>,
}
impl MaskTile {
    pub fn is_masked_xy(&self, island: u16, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.mask_resolution[0]
            || y >= self.mask_resolution[1] { return false; }
        self.mask[y as usize * self.mask_resolution[0] as usize + x as usize] == island
    }
    pub fn contains(&self, uv: Float2) -> bool {
        uv[0] >= self.udim_offset[0] && uv[0] < self.udim_offset[0] + 1.0
            && uv[1] >= self.udim_offset[1] && uv[1] < self.udim_offset[1] + 1.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVIslandsMask { pub tiles: Vec<MaskTile> }
impl UVIslandsMask {
    pub fn find_tile(&self, uv: Float2) -> Option<&MaskTile> {
        self.tiles.iter().find(|t| t.contains(uv))
    }
}

/// Border-extension triangle duplicating an original primitive.
#[derive(Clone, Copy, Debug)]
pub struct BorderTriangle { pub uvs: [Float2; 3], pub uv_island_index: i32 }

/// Group border triangles by original triangle index.
pub fn build_border_triangles(
    geom_primitive_len: usize,
    islands: &[IslandPrimitives],
) -> (Vec<i32>, Vec<BorderTriangle>) {
    let mut offsets = vec![0i32; geom_primitive_len + 1];
    for isl in islands {
        for prim in isl.primitives.iter().skip(isl.num_original) {
            offsets[prim.primitive_i as usize + 1] += 1;
        }
    }
    for i in 0..geom_primitive_len { offsets[i + 1] += offsets[i]; }
    let mut data = vec![BorderTriangle { uvs: [[0.0; 2]; 3], uv_island_index: -1 };
                        offsets[geom_primitive_len] as usize];
    let mut cursor = offsets.clone();
    for (idx, isl) in islands.iter().enumerate() {
        for prim in isl.primitives.iter().skip(isl.num_original) {
            let slot = cursor[prim.primitive_i as usize] as usize;
            cursor[prim.primitive_i as usize] += 1;
            data[slot] = BorderTriangle { uvs: prim.uvs, uv_island_index: idx as i32 };
        }
    }
    (offsets, data)
}

/// Minimal island view the border builder needs.
#[derive(Clone, Debug, Default)]
pub struct IslandPrimitives {
    pub num_original: usize,
    pub primitives: Vec<IslandPrimitive>,
}
#[derive(Clone, Copy, Debug)]
pub struct IslandPrimitive { pub primitive_i: i32, pub uvs: [Float2; 3] }

// ----- rasterizer (duplicated from the rasterize header unit) -----
fn cross2(a: Float2, b: Float2) -> f32 { a[0]*b[1] - a[1]*b[0] }
#[derive(Clone, Copy, Debug)]
pub struct TriRasterizer {
    edges: [([f32; 3], bool); 3],
    pub bounds_min: [i32; 2],
    pub bounds_max: [i32; 2],
}
impl TriRasterizer {
    pub fn new(uvs: [Float2; 3], image_size: [i32; 2]) -> Self {
        let size = [image_size[0] as f32, image_size[1] as f32];
        let p = uvs.map(|uv| [uv[0]*size[0], uv[1]*size[1]]);
        let finite = p.iter().all(|v| v[0].is_finite() && v[1].is_finite());
        let (bounds_min, bounds_max) = if finite {
            let mut lo = p[0]; let mut hi = p[0];
            for v in &p[1..] {
                lo = [lo[0].min(v[0]), lo[1].min(v[1])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1])];
            }
            ([(lo[0].floor() as i32).clamp(0, image_size[0]),
              (lo[1].floor() as i32).clamp(0, image_size[1])],
             [(hi[0].ceil() as i32).clamp(0, image_size[0]),
              (hi[1].ceil() as i32).clamp(0, image_size[1])])
        } else { ([1, 1], [0, 0]) };
        let mut edges = [([0.0; 3], false); 3];
        for i in 0..3 {
            let (mut a, mut b) = (p[i], p[(i+1)%3]);
            let c = p[(i+2)%3];
            if b[0] < a[0] || (b[0] == a[0] && b[1] < a[1]) {
                std::mem::swap(&mut a, &mut b);
            }
            let d = [b[0]-a[0], b[1]-a[1]];
            edges[i] = ([-d[1], d[0], cross2(a, d)],
                        cross2(d, [c[0]-a[0], c[1]-a[1]]) > 0.0);
        }
        Self { edges, bounds_min, bounds_max }
    }
    pub fn inside(&self, x: i32, y: i32) -> bool {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        self.edges.iter().all(|(c, pos)| {
            (c[0]*px + c[1]*py + c[2] >= 0.0) == *pos
        })
    }
}

// ----- pixel data model (BKE_paint_bvh_pixels.hh shapes) -----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedPixelRow { pub num_pixels: u16, pub uv_primitive_index: u16 }

#[derive(Clone, Debug)]
pub struct UdimTilePixels {
    pub tile_number: i32,
    pub dirty: bool,
    /// Dirty region [xmin, ymin, xmax, ymax], empty when inverted.
    pub dirty_region: [i32; 4],
    pub pixel_rows: Vec<PackedPixelRow>,
    pub pixel_row_run_starts: Vec<i32>,
    pub pixel_row_run_start_coords: Vec<[u16; 2]>,
}
impl UdimTilePixels {
    pub fn new(tile_number: i32) -> Self {
        Self { tile_number, dirty: false,
               dirty_region: [i32::MAX, i32::MAX, i32::MIN, i32::MIN],
               pixel_rows: Vec::new(), pixel_row_run_starts: Vec::new(),
               pixel_row_run_start_coords: Vec::new() }
    }
    pub fn mark_dirty(&mut self, min: [i32; 2], max: [i32; 2]) {
        self.dirty_region[0] = self.dirty_region[0].min(min[0]);
        self.dirty_region[1] = self.dirty_region[1].min(min[1]);
        self.dirty_region[2] = self.dirty_region[2].max(max[0]);
        self.dirty_region[3] = self.dirty_region[3].max(max[1]);
        self.dirty = true;
    }
    pub fn clear_dirty(&mut self) {
        self.dirty_region = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        self.dirty = false;
    }
    pub fn num_pixels(&self) -> usize {
        self.pixel_rows.iter().map(|r| r.num_pixels as usize).sum()
    }
    /// Iterate `(x, y, uv_primitive_index)` for every encoded pixel.
    pub fn for_each_pixel(&self, mut f: impl FnMut(i32, i32, u16)) {
        let runs = self.pixel_row_run_starts.len().saturating_sub(1);
        for run in 0..runs {
            let (mut x, y) = (self.pixel_row_run_start_coords[run][0] as i32,
                              self.pixel_row_run_start_coords[run][1] as i32);
            let (a, b) = (self.pixel_row_run_starts[run] as usize,
                          self.pixel_row_run_starts[run + 1] as usize);
            for row in &self.pixel_rows[a..b] {
                for _ in 0..row.num_pixels {
                    f(x, y, row.uv_primitive_index);
                    x += 1;
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PixelNode {
    pub dirty: bool,
    pub rebuild: bool,
    pub tiles: Vec<UdimTilePixels>,
    pub tri_indices: Vec<i32>,
    /// Per-primitive affine map, columns [dx, dy, origin].
    pub pixel_to_position: Vec<[Float3; 3]>,
    pub original_tris: Vec<bool>,
}
impl PixelNode {
    pub fn new() -> Self { Self { rebuild: true, ..Default::default() } }
    pub fn find_tile_data(&self, tile_number: i32) -> Option<&UdimTilePixels> {
        self.tiles.iter().find(|t| t.tile_number == tile_number)
    }
    pub fn find_tile_data_mut(&mut self, tile_number: i32)
        -> Option<&mut UdimTilePixels> {
        self.tiles.iter_mut().find(|t| t.tile_number == tile_number)
    }
    pub fn collect_dirty_tiles(&self, out: &mut Vec<i32>) {
        for t in &self.tiles {
            if t.dirty && !out.contains(&t.tile_number) {
                out.push(t.tile_number);
            }
        }
    }
    pub fn clear_data(&mut self) {
        self.tiles.clear();
        self.tri_indices.clear();
        self.pixel_to_position.clear();
        self.original_tris.clear();
    }
    /// Object-space position of pixel (x, y) of a primitive.
    pub fn pixel_position(&self, prim: usize, x: i32, y: i32) -> Float3 {
        let m = &self.pixel_to_position[prim];
        [m[2][0] + m[0][0]*x as f32 + m[1][0]*y as f32,
         m[2][1] + m[0][1]*x as f32 + m[1][1]*y as f32,
         m[2][2] + m[0][2]*x as f32 + m[1][2]*y as f32]
    }
}

#[derive(Clone, Debug, Default)]
pub struct PixelData {
    pub dirty: bool,
    pub nodes: Vec<PixelNode>,
}

// ----- encoding -----
/// Affine map pixel coordinate -> object position for one triangle.
/// Columns are per-pixel x step, y step, and position at pixel (0,0)
/// centre. Degenerate UVs collapse to the third vertex.
pub fn calc_pixel_to_position_map(mesh: &MeshData, tri: usize,
                                  uvs: [Float2; 3],
                                  inv_w: f32, inv_h: f32) -> [Float3; 3] {
    let v = mesh.tri_positions(tri);
    let e0 = [v[0][0]-v[2][0], v[0][1]-v[2][1], v[0][2]-v[2][2]];
    let e1 = [v[1][0]-v[2][0], v[1][1]-v[2][1], v[1][2]-v[2][2]];
    let a = [uvs[0][0]-uvs[2][0], uvs[0][1]-uvs[2][1]];
    let b = [uvs[1][0]-uvs[2][0], uvs[1][1]-uvs[2][1]];
    let det = a[0]*b[1] - a[1]*b[0];
    if det == 0.0 { return [[0.0; 3], [0.0; 3], v[2]]; }
    let dp_du = [0,1,2].map(|i| (b[1]*e0[i] - a[1]*e1[i]) / det);
    let dp_dv = [0,1,2].map(|i| (a[0]*e1[i] - b[0]*e0[i]) / det);
    let delta_x = dp_du.map(|c| c * inv_w);
    let delta_y = dp_dv.map(|c| c * inv_h);
    let start = [0,1,2].map(|i| {
        dp_du[i] * (0.5*inv_w - uvs[2][0])
            + dp_dv[i] * (0.5*inv_h - uvs[2][1]) + v[2][i]
    });
    [delta_x, delta_y, start]
}

#[derive(Clone, Copy, Debug)]
pub struct BuildPixelRow {
    pub start: [u16; 2],
    pub num_pixels: u16,
    pub uv_primitive_index: u16,
}

/// Rasterize one UV triangle, appending one row segment per scanline
/// where pixels are inside and belong to the island mask. Only the
/// first contiguous run per scanline is taken (triangles are convex
/// and the mask is island-shaped, matching upstream).
pub fn extract_barycentric_pixels(rows: &mut Vec<BuildPixelRow>,
                                  image_size: [i32; 2],
                                  mask_tile: &MaskTile,
                                  uv_island_index: u16,
                                  uv_primitive_index: u16,
                                  uvs: [Float2; 3]) {
    let inv_w = 1.0 / image_size[0] as f32;
    let inv_h = 1.0 / image_size[1] as f32;
    let mask_scale = [mask_tile.mask_resolution[0] as f32 * inv_w,
                      mask_tile.mask_resolution[1] as f32 * inv_h];
    let rasterizer = TriRasterizer::new(uvs, image_size);
    for y in rasterizer.bounds_min[1]..rasterizer.bounds_max[1] {
        let mask_y = (((y as f32 + 0.5) * mask_scale[1]) as i32)
            .clamp(0, mask_tile.mask_resolution[1] - 1);
        let mut start: Option<i32> = None;
        let mut x = rasterizer.bounds_min[0];
        while x < rasterizer.bounds_max[0] {
            let mask_x = (((x as f32 + 0.5) * mask_scale[0]) as i32)
                .clamp(0, mask_tile.mask_resolution[0] - 1);
            let covered = rasterizer.inside(x, y)
                && mask_tile.is_masked_xy(uv_island_index, mask_x, mask_y);
            match (start, covered) {
                (None, true) => start = Some(x),
                (Some(_), false) => break,
                _ => {}
            }
            x += 1;
        }
        if let Some(sx) = start {
            rows.push(BuildPixelRow {
                start: [sx as u16, y as u16],
                num_pixels: (x - sx) as u16,
                uv_primitive_index,
            });
        }
    }
}

/// Sort build rows by (y, x) and pack into contiguous runs.
pub fn build_pixel_row_runs(rows: &mut Vec<BuildPixelRow>,
                            tile_data: &mut UdimTilePixels) {
    rows.sort_by_key(|r| (r.start[1], r.start[0])); // stable sort
    tile_data.pixel_rows.clear();
    tile_data.pixel_row_run_starts.clear();
    tile_data.pixel_row_run_start_coords.clear();
    for (i, row) in rows.iter().enumerate() {
        let contiguous = i > 0 && {
            let prev = &rows[i - 1];
            row.start[1] == prev.start[1]
                && row.start[0] == prev.start[0] + prev.num_pixels
        };
        if !contiguous {
            tile_data.pixel_row_run_starts.push(i as i32);
            tile_data.pixel_row_run_start_coords.push(row.start);
        }
        tile_data.pixel_rows.push(PackedPixelRow {
            num_pixels: row.num_pixels,
            uv_primitive_index: row.uv_primitive_index,
        });
    }
    tile_data.pixel_row_run_starts.push(rows.len() as i32);
}

/// Visit original then border-extension UV triangles of `tri`:
/// callback gets (uvs, island_index, is_original).
pub fn foreach_uv_triangle(mesh: &MeshData,
                           border_offsets: &[i32],
                           border_tris: &[BorderTriangle],
                           tri: usize,
                           mut f: impl FnMut([Float2; 3], i32, bool)) {
    f(mesh.tri_uvs(tri), mesh.uv_island_ids[tri], true);
    let (a, b) = (border_offsets[tri] as usize, border_offsets[tri + 1] as usize);
    for bt in &border_tris[a..b] {
        f(bt.uvs, bt.uv_island_index, false);
    }
}

/// One image tile to encode into.
#[derive(Clone, Copy, Debug)]
pub struct TileInput {
    pub tile_number: i32,
    pub udim_offset: [i32; 2],
    pub resolution: [i32; 2],
}

/// Encode all pixels of one leaf node's faces into `pixel_node`.
pub fn do_encode_pixels(mesh: &MeshData, uv_masks: &UVIslandsMask,
                        border_offsets: &[i32],
                        border_tris: &[BorderTriangle],
                        tiles: &[TileInput], node_faces: &[i32],
                        pixel_node: &mut PixelNode) {
    // Tiles this node overlaps (multi-tile guard against huge UVs).
    let multi_tile = tiles.len() > 1;
    let mut node_tiles: Vec<[i32; 2]> = Vec::new();
    if multi_tile {
        let (mut tmin, mut tmax) = ([i32::MAX; 2], [i32::MIN; 2]);
        for t in tiles {
            for i in 0..2 {
                tmin[i] = tmin[i].min(t.udim_offset[i]);
                tmax[i] = tmax[i].max(t.udim_offset[i]);
            }
        }
        for &face in node_faces {
            for tri in mesh.face_tri_range(face as usize) {
                foreach_uv_triangle(mesh, border_offsets, border_tris, tri,
                    |uvs, _, _| {
                        let mut lo = [f32::MAX; 2];
                        let mut hi = [f32::MIN; 2];
                        for uv in uvs { for i in 0..2 {
                            lo[i] = lo[i].min(uv[i]); hi[i] = hi[i].max(uv[i]);
                        }}
                        let a = [ (lo[0].floor() as i32).clamp(tmin[0], tmax[0]),
                                  (lo[1].floor() as i32).clamp(tmin[1], tmax[1]) ];
                        let b = [ (hi[0].floor() as i32).clamp(tmin[0], tmax[0]),
                                  (hi[1].floor() as i32).clamp(tmin[1], tmax[1]) ];
                        for ty in a[1]..=b[1] { for tx in a[0]..=b[0] {
                            if !node_tiles.contains(&[tx, ty]) {
                                node_tiles.push([tx, ty]);
                            }
                        }}
                    });
            }
        }
    }

    let mut tri_indices: Vec<i32> = Vec::new();
    let mut pixel_to_position: Vec<[Float3; 3]> = Vec::new();
    let mut original_tris: Vec<bool> = Vec::new();

    for tile in tiles {
        if multi_tile && !node_tiles.contains(&tile.udim_offset) { continue; }
        let offset = [tile.udim_offset[0] as f32, tile.udim_offset[1] as f32];
        let Some(mask_tile) = uv_masks.find_tile([offset[0] + 0.5, offset[1] + 0.5])
            else { continue };
        let (inv_w, inv_h) = (1.0 / tile.resolution[0] as f32,
                              1.0 / tile.resolution[1] as f32);
        let mut tile_data = UdimTilePixels::new(tile.tile_number);
        let mut build_rows: Vec<BuildPixelRow> = Vec::new();

        for &face in node_faces {
            for tri in mesh.face_tri_range(face as usize) {
                foreach_uv_triangle(mesh, border_offsets, border_tris, tri,
                    |tri_uvs, island_index, is_original| {
                        let uvs = tri_uvs.map(|uv| [uv[0] - offset[0],
                                                     uv[1] - offset[1]]);
                        let prim_index = tri_indices.len();
                        let before = build_rows.len();
                        extract_barycentric_pixels(
                            &mut build_rows, tile.resolution, mask_tile,
                            island_index as u16, prim_index as u16, uvs);
                        if build_rows.len() == before { return; }
                        tri_indices.push(tri as i32);
                        pixel_to_position.push(calc_pixel_to_position_map(
                            mesh, tri, uvs, inv_w, inv_h));
                        original_tris.push(is_original);
                    });
            }
        }
        if build_rows.is_empty() { continue; }
        build_pixel_row_runs(&mut build_rows, &mut tile_data);
        pixel_node.tiles.push(tile_data);
    }
    pixel_node.tri_indices = tri_indices;
    pixel_node.pixel_to_position = pixel_to_position;
    pixel_node.original_tris = original_tris;
}

/// Leaf nodes needing (re)encoding; clears their old data.
pub fn find_nodes_to_update(data: &mut Option<PixelData>,
                            nodes_num: usize,
                            leaf_nodes: &[usize]) -> Vec<usize> {
    let data = data.get_or_insert_with(|| PixelData {
        dirty: false,
        nodes: (0..nodes_num).map(|_| PixelNode::new()).collect(),
    });
    if data.nodes.len() < nodes_num {
        data.nodes.resize_with(nodes_num, PixelNode::new);
    }
    let to_update: Vec<usize> = if data.dirty {
        leaf_nodes.to_vec()
    } else {
        leaf_nodes.iter().copied()
            .filter(|&i| data.nodes[i].rebuild).collect()
    };
    for &i in &to_update { data.nodes[i].clear_data(); }
    to_update
}

/// Debug check: paint every encoded pixel white into tile buffers
/// (RGBA float or byte, keyed by tile number with resolution).
pub fn apply_watertight_check(data: &PixelData,
                              float_buffers: &mut HashMap<i32, (i32, Vec<f32>)>,
                              byte_buffers: &mut HashMap<i32, (i32, Vec<u8>)>) {
    for node in &data.nodes {
        for tile in &node.tiles {
            if let Some((width, buf)) = float_buffers.get_mut(&tile.tile_number) {
                let width = *width;
                tile.for_each_pixel(|x, y, _| {
                    let o = (y * width + x) as usize * 4;
                    if o + 4 <= buf.len() { buf[o..o+4].fill(1.0); }
                });
            }
            if let Some((width, buf)) = byte_buffers.get_mut(&tile.tile_number) {
                let width = *width;
                tile.for_each_pixel(|x, y, _| {
                    let o = (y * width + x) as usize * 4;
                    if o + 4 <= buf.len() { buf[o..o+4].fill(255); }
                });
            }
        }
    }
}

/// Full update over supplied inputs; returns whether anything ran.
/// Caller supplies mesh data, masks, islands and tiles (the DNA /
/// depsgraph gathering upstream is out of scope here).
pub fn update_pixels(data: &mut Option<PixelData>, nodes_num: usize,
                     leaf_nodes: &[usize],
                     node_faces: &dyn Fn(usize) -> Vec<i32>,
                     mesh: &MeshData, uv_masks: &UVIslandsMask,
                     islands: &[IslandPrimitives],
                     tiles: &[TileInput]) -> bool {
    let to_update = find_nodes_to_update(data, nodes_num, leaf_nodes);
    if to_update.is_empty() { return false; }
    let (border_offsets, border_tris) =
        build_border_triangles(mesh.corner_tris.len(), islands);
    let data = data.as_mut().unwrap();
    for &i in &to_update {
        let faces = node_faces(i);
        // Split borrow: encode into a taken-out node.
        let mut node = std::mem::take(&mut data.nodes[i]);
        do_encode_pixels(mesh, uv_masks, &border_offsets, &border_tris,
                         tiles, &faces, &mut node);
        node.rebuild = false;
        data.nodes[i] = node;
    }
    if USE_WATERTIGHT_CHECK {
        let mut f = HashMap::new();
        let mut b = HashMap::new();
        apply_watertight_check(data, &mut f, &mut b);
    }
    data.dirty = false;
    true
}

pub fn data_get(data: &mut Option<PixelData>) -> &mut PixelData {
    data.as_mut().expect("pixel data must exist")
}

/// Mark dirty tile regions into caller buffers; returns regions
/// `(tile_number, dirty_region)` that were flushed.
pub fn mark_image_dirty(node: &mut PixelNode) -> Vec<(i32, [i32; 4])> {
    let mut flushed = Vec::new();
    if node.dirty {
        for tile in &mut node.tiles {
            if tile.dirty {
                flushed.push((tile.tile_number, tile.dirty_region));
                tile.clear_dirty();
            }
        }
        node.dirty = false;
    }
    flushed
}

pub fn collect_dirty_tiles(node: &PixelNode, out: &mut Vec<i32>) {
    node.collect_dirty_tiles(out);
}

pub fn pixels_free(data: &mut Option<PixelData>) { *data = None; }

/// Encoded-pixel statistics: (pixels, bytes, bytes per pixel).
pub fn encoding_statistics(data: &PixelData) -> (usize, usize, f64) {
    let mut bytes = 0usize;
    let mut pixels = 0usize;
    for node in &data.nodes {
        bytes += node.pixel_to_position.len() * std::mem::size_of::<[Float3; 3]>();
        for tile in &node.tiles {
            bytes += tile.pixel_rows.len() * std::mem::size_of::<PackedPixelRow>();
            pixels += tile.num_pixels();
        }
    }
    let per = if pixels > 0 { bytes as f64 / pixels as f64 } else { 0.0 };
    (pixels, bytes, per)
}

/// Brute-force nearest encoded pixel position (search-data stand-in).
pub fn nearest_pixel(node: &PixelNode, point: Float3) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for tile in &node.tiles {
        tile.for_each_pixel(|x, y, prim| {
            let p = node.pixel_position(prim as usize, x, y);
            let d = (p[0]-point[0]).powi(2) + (p[1]-point[1]).powi(2)
                + (p[2]-point[2]).powi(2);
            if best.map_or(true, |(_, bd)| d < bd) {
                best = Some((prim as usize, d));
            }
        });
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> MeshData {
        // One quad face, UVs covering the whole tile.
        MeshData {
            face_offsets: vec![0, 4],
            corner_tris: vec![[0,1,2],[0,2,3]],
            corner_verts: vec![0,1,2,3],
            uv_map: vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]],
            vert_positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],
                                 [1.0,1.0,0.0],[0.0,1.0,0.0]],
            uv_island_ids: vec![0, 0],
            uv_island_len: 1,
        }
    }
    fn full_mask(res: i32) -> UVIslandsMask {
        UVIslandsMask { tiles: vec![MaskTile {
            udim_offset: [0.0, 0.0], mask_resolution: [res, res],
            mask: vec![0; (res*res) as usize] }] }
    }
    #[test]
    fn encode_full_tile_quad() {
        let mesh = quad_mesh();
        let masks = full_mask(8);
        let tiles = [TileInput { tile_number: 1001, udim_offset: [0,0],
                                 resolution: [8,8] }];
        let mut node = PixelNode::new();
        do_encode_pixels(&mesh, &masks, &[0,0,0], &[], &tiles, &[0], &mut node);
        assert_eq!(node.tiles.len(), 1);
        // Watertight pair of triangles covers all 64 pixels once.
        assert_eq!(node.tiles[0].num_pixels(), 64);
        assert_eq!(node.tri_indices.len(), 2);
        // Pixel (0,0) centre maps near object (1/16, 1/16, 0).
        let p = node.pixel_position(0, 0, 0);
        assert!((p[0] - 0.0625).abs() < 1e-6 && (p[1] - 0.0625).abs() < 1e-6);
    }
    #[test]
    fn pixel_to_position_degenerate() {
        let mesh = quad_mesh();
        let m = calc_pixel_to_position_map(&mesh, 0,
            [[0.5,0.5],[0.5,0.5],[0.5,0.5]], 0.125, 0.125);
        assert_eq!(m[0], [0.0;3]);
        assert_eq!(m[2], mesh.tri_positions(0)[2]);
    }
    #[test]
    fn row_runs_pack_contiguous() {
        let mut rows = vec![
            BuildPixelRow{start:[2,0],num_pixels:2,uv_primitive_index:1},
            BuildPixelRow{start:[0,0],num_pixels:2,uv_primitive_index:0},
            BuildPixelRow{start:[0,1],num_pixels:4,uv_primitive_index:0},
        ];
        let mut tile = UdimTilePixels::new(1001);
        build_pixel_row_runs(&mut rows, &mut tile);
        assert_eq!(tile.pixel_row_run_starts, vec![0,2,3]);
        assert_eq!(tile.pixel_row_run_start_coords, vec![[0,0],[0,1]]);
        assert_eq!(tile.num_pixels(), 8);
    }
    #[test]
    fn border_triangles_grouped() {
        let islands = vec![IslandPrimitives { num_original: 1, primitives: vec![
            IslandPrimitive{primitive_i:0, uvs:[[0.0;2];3]},
            IslandPrimitive{primitive_i:1, uvs:[[0.1;2];3]},
            IslandPrimitive{primitive_i:1, uvs:[[0.2;2];3]},
        ]}];
        let (offsets, data) = build_border_triangles(2, &islands);
        assert_eq!(offsets, vec![0,0,2]);
        assert_eq!(data.len(), 2);
    }
    #[test]
    fn update_and_dirty_flow() {
        let mesh = quad_mesh();
        let masks = full_mask(4);
        let tiles = [TileInput { tile_number: 1001, udim_offset: [0,0],
                                 resolution: [4,4] }];
        let mut data = None;
        assert!(update_pixels(&mut data, 1, &[0], &|_| vec![0],
                              &mesh, &masks, &[], &tiles));
        // Second run: nothing flagged rebuild.
        assert!(!update_pixels(&mut data, 1, &[0], &|_| vec![0],
                               &mesh, &masks, &[], &tiles));
        let node = &mut data_get(&mut data).nodes[0];
        node.dirty = true;
        node.tiles[0].mark_dirty([0,0],[4,4]);
        let mut dirty = Vec::new();
        collect_dirty_tiles(node, &mut dirty);
        assert_eq!(dirty, vec![1001]);
        assert_eq!(mark_image_dirty(node).len(), 1);
        pixels_free(&mut data);
        assert!(data.is_none());
    }
}
