//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_paint_bvh_pixels.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! PBVH pixel data for texture painting: per-node UDIM tile pixel
//! rows, dirty regions, seam pixel copying.
//! Omissions: image-buffer partial-update calls and KD-tree search
//! internals (linear nearest search); data structures are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_paint_bvh_pixels.hh";
pub const ORIGINAL_LINES: u32 = 294;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default)]
pub struct PackedPixelRow { pub num_pixels: u16, pub uv_primitive_index: u16 }
#[derive(Clone, Copy, Debug, Default)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn init_minmax() -> Self { Self { xmin: i32::MAX, xmax: i32::MIN, ymin: i32::MAX, ymax: i32::MIN } }
    pub fn do_minmax(&mut self, p: [i32; 2]) {
        self.xmin = self.xmin.min(p[0]); self.xmax = self.xmax.max(p[0]);
        self.ymin = self.ymin.min(p[1]); self.ymax = self.ymax.max(p[1]);
    }
    pub fn is_empty(&self) -> bool { self.xmin > self.xmax || self.ymin > self.ymax }
    pub fn width(&self) -> i32 { if self.is_empty() { 0 } else { self.xmax - self.xmin + 1 } }
    pub fn height(&self) -> i32 { if self.is_empty() { 0 } else { self.ymax - self.ymin + 1 } }
}
#[derive(Clone, Debug)]
pub struct UdimTilePixels {
    pub tile_number: i32,
    pub dirty: bool,
    pub dirty_region: RectI,
    pub pixel_rows: Vec<PackedPixelRow>,
    pub pixel_row_run_starts: Vec<i32>,
    pub pixel_row_run_start_coords: Vec<[u16; 2]>,
}
impl UdimTilePixels {
    pub fn new(tile_number: i32) -> Self {
        Self { tile_number, dirty: false, dirty_region: RectI::init_minmax(),
            pixel_rows: Vec::new(), pixel_row_run_starts: Vec::new(),
            pixel_row_run_start_coords: Vec::new() }
    }
    pub fn mark_dirty(&mut self, min: [i32; 2], max: [i32; 2]) {
        self.dirty_region.do_minmax(min); self.dirty_region.do_minmax(max);
        self.dirty = true;
    }
    pub fn clear_dirty(&mut self) { self.dirty_region = RectI::init_minmax(); self.dirty = false; }
    pub fn total_pixels(&self) -> usize {
        self.pixel_rows.iter().map(|r| r.num_pixels as usize).sum()
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PixelSource { pub tile_number: i32, pub img_index: i32 }
pub struct SearchData {
    pub positions: Vec<[f32; 3]>,
    pub sources: Vec<PixelSource>,
    pub bounds_min: [f32; 3], pub bounds_max: [f32; 3],
}
impl SearchData {
    pub fn new(positions: Vec<[f32; 3]>, sources: Vec<PixelSource>) -> Self {
        let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for p in &positions { for i in 0..3 { mn[i] = mn[i].min(p[i]); mx[i] = mx[i].max(p[i]); } }
        if positions.is_empty() { mn = [0.0; 3]; mx = [0.0; 3]; }
        Self { positions, sources, bounds_min: mn, bounds_max: mx }
    }
    pub fn nearest(&self, point: [f32; 3]) -> Option<usize> {
        self.positions.iter().enumerate().min_by(|(_, a), (_, b)| {
            let da: f32 = (0..3).map(|i| (a[i]-point[i]).powi(2)).sum();
            let db: f32 = (0..3).map(|i| (b[i]-point[i]).powi(2)).sum();
            da.partial_cmp(&db).unwrap()
        }).map(|(i, _)| i)
    }
}
#[derive(Default)]
pub struct PixelNode {
    pub dirty: bool,
    pub rebuild: bool,
    pub tiles: Vec<UdimTilePixels>,
    pub tri_indices: Vec<i32>,
    pub pixel_to_position: Vec<[[f32; 3]; 3]>,
    pub original_tris: Vec<bool>,
    pub has_search_data: bool,
}
impl PixelNode {
    pub fn new() -> Self { Self { rebuild: true, ..Default::default() } }
    pub fn find_tile_data(&mut self, tile_number: i32) -> Option<&mut UdimTilePixels> {
        self.tiles.iter_mut().find(|t| t.tile_number == tile_number)
    }
    pub fn collect_dirty_tiles(&self, out: &mut Vec<i32>) {
        for tile in &self.tiles {
            if tile.dirty && !out.contains(&tile.tile_number) { out.push(tile.tile_number); }
        }
    }
    pub fn clear_data(&mut self) {
        self.tiles.clear(); self.tri_indices.clear();
        self.pixel_to_position.clear(); self.original_tris.clear();
        self.has_search_data = false;
    }
    pub fn clear(&mut self) { self.clear_data(); self.dirty = false; self.rebuild = true; }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DeltaCopyPixelCommand {
    pub src_tile: i32, pub dst_tile: i32,
    pub src_coord: [i32; 2], pub dst_coord: [i32; 2],
}
#[derive(Clone, Debug, Default)]
pub struct CopyPixelGroup { pub commands: Vec<DeltaCopyPixelCommand> }
#[derive(Clone, Debug, Default)]
pub struct CopyPixelTile { pub tile_number: i32, pub groups: Vec<CopyPixelGroup> }
#[derive(Clone, Debug, Default)]
pub struct CopyPixelTiles { pub tiles: Vec<CopyPixelTile> }
impl CopyPixelTiles {
    pub fn find_tile(&self, tile_number: i32) -> Option<&CopyPixelTile> {
        self.tiles.iter().find(|t| t.tile_number == tile_number)
    }
    pub fn total_commands(&self) -> usize {
        self.tiles.iter().flat_map(|t| &t.groups).map(|g| g.commands.len()).sum()
    }
}
#[derive(Default)]
pub struct PixelData {
    pub nodes: Vec<PixelNode>,
    pub seam_tiles: CopyPixelTiles,
}
impl PixelData {
    pub fn reinitialize(&mut self, node_count: usize) {
        self.nodes = (0..node_count).map(|_| PixelNode::new()).collect();
    }
    pub fn reset(&mut self) { self.nodes.clear(); self.seam_tiles = CopyPixelTiles::default(); }
    pub fn mark_image_dirty(&self) -> Vec<i32> {
        let mut out = Vec::new();
        for node in &self.nodes { node.collect_dirty_tiles(&mut out); }
        out
    }
    pub fn data_get(&mut self, node_index: usize) -> Option<&mut PixelNode> {
        self.nodes.get_mut(node_index)
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn dirty_tiles() {
    let mut node = PixelNode::new();
    let mut tile = UdimTilePixels::new(1001);
    tile.mark_dirty([2, 3], [5, 9]);
    assert_eq!(tile.dirty_region.width(), 4);
    node.tiles.push(tile);
    let mut out = Vec::new(); node.collect_dirty_tiles(&mut out);
    assert_eq!(out, vec![1001]);
    let sd = SearchData::new(vec![[0.0;3],[10.0,0.0,0.0]], vec![PixelSource::default(); 2]);
    assert_eq!(sd.nearest([9.0,0.0,0.0]), Some(1));
} }
