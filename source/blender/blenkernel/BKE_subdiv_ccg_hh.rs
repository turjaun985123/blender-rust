//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_ccg.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! CCG (Catmull-Clark grid) subdivision data and coordinate math.
//! Omissions: OpenSubdiv evaluation, mask painting and mesh building;
//! grid indexing, adjacency and hidden-vert iteration are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_ccg.hh";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CcgKey { pub level: i32, pub grid_size: i32, pub grid_area: i32,
    pub elem_size: i32, pub normal_offset: i32, pub mask_offset: i32 }
impl CcgKey {
    pub fn from_level(level: i32, need_normal: bool, need_mask: bool) -> Self {
        let grid_size = (1 << (level - 1).max(0)) + 1;
        Self { level, grid_size, grid_area: grid_size * grid_size,
            elem_size: 3 + if need_normal { 3 } else { 0 } + if need_mask { 1 } else { 0 },
            normal_offset: if need_normal { 3 } else { -1 },
            mask_offset: if need_mask { 3 + if need_normal { 3 } else { 0 } } else { -1 } }
    }
}
pub fn ccg_grid_xy_to_index(grid_size: i32, x: i32, y: i32) -> i32 { y * grid_size + x }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivCcgCoord { pub grid_index: i32, pub x: i16, pub y: i16 }
impl SubdivCcgCoord {
    pub fn from_index(key: &CcgKey, index: i32) -> Self {
        let grid_index = index / key.grid_area;
        let in_grid = index - grid_index * key.grid_area;
        Self { grid_index, x: (in_grid % key.grid_size) as i16,
            y: (in_grid / key.grid_size) as i16 }
    }
    pub fn to_index(&self, key: &CcgKey) -> i32 {
        key.grid_area * self.grid_index
            + ccg_grid_xy_to_index(key.grid_size, self.x as i32, self.y as i32)
    }
}
#[derive(Clone, Debug, Default)]
pub struct SubdivCcgMaskEvaluator { pub has_eval: bool, pub has_free: bool }
#[derive(Clone, Copy, Debug, Default)]
pub struct SubdivToCcgSettings { pub resolution: i32, pub need_normal: bool, pub need_mask: bool }
#[derive(Clone, Debug, Default)]
pub struct SubdivCcgAdjacentEdge { pub boundary_coords: Vec<Vec<SubdivCcgCoord>> }
#[derive(Clone, Debug, Default)]
pub struct SubdivCcgAdjacentVertex { pub corner_coords: Vec<SubdivCcgCoord> }
#[derive(Clone, Copy, Debug, Default)]
pub struct CcgDirty { pub coords: bool, pub hidden: bool }
#[derive(Clone, Debug, Default)]
pub struct SubdivCcg {
    pub level: i32, pub grid_size: i32, pub grid_area: i32, pub grids_num: i32,
    pub positions: Vec<Vec3>, pub normals: Vec<Vec3>, pub masks: Vec<f32>,
    pub faces: Vec<i32>, pub grid_to_face_map: Vec<bool>,
    pub adjacent_edges: Vec<SubdivCcgAdjacentEdge>,
    pub adjacent_verts: Vec<SubdivCcgAdjacentVertex>,
    pub grid_hidden: Vec<Vec<bool>>, pub dirty: CcgDirty,
}
impl SubdivCcg {
    pub fn key(&self, level: i32) -> CcgKey {
        CcgKey::from_level(level, !self.normals.is_empty(), !self.masks.is_empty())
    }
    pub fn key_top_level(&self) -> CcgKey { self.key(self.level) }
    pub fn check_coord_valid(&self, coord: &SubdivCcgCoord) -> bool {
        coord.grid_index >= 0 && coord.grid_index < self.grids_num
            && coord.x >= 0 && (coord.x as i32) < self.grid_size
            && coord.y >= 0 && (coord.y as i32) < self.grid_size
    }
    pub fn grid_to_face_index(&self, grid_index: i32) -> i32 {
        self.grid_to_face_map.iter().take(grid_index.max(0) as usize)
            .filter(|b| **b).count() as i32
    }
    /// (verts, edges, faces, loops) topology counters for the CCG mesh.
    pub fn topology_counters(&self) -> (i32, i32, i32, i32) {
        let faces = self.grids_num * (self.grid_size - 1).max(0).pow(2);
        (self.positions.len() as i32, faces * 2, faces, faces * 4)
    }
    pub fn grid_hidden_ensure(&mut self) -> &mut Vec<Vec<bool>> {
        if self.grid_hidden.is_empty() {
            self.grid_hidden = vec![vec![false; self.grid_area.max(0) as usize];
                self.grids_num.max(0) as usize];
        }
        &mut self.grid_hidden
    }
    pub fn grid_hidden_free(&mut self) { self.grid_hidden.clear(); }
    /// Average positions of duplicate grid-boundary verts (stitch step core).
    pub fn average_coords(&mut self, coords: &[SubdivCcgCoord]) {
        if coords.is_empty() { return; }
        let key = self.key_top_level();
        let mut sum = [0.0f32; 3];
        for c in coords { let p = self.positions[c.to_index(&key) as usize];
            for i in 0..3 { sum[i] += p[i]; } }
        let avg = [sum[0]/coords.len() as f32, sum[1]/coords.len() as f32, sum[2]/coords.len() as f32];
        for c in coords { let idx = c.to_index(&key) as usize; self.positions[idx] = avg; }
    }
}
#[derive(Clone, Debug, Default)]
pub struct SubdivCcgNeighbors { pub coords: Vec<SubdivCcgCoord>, pub num_duplicates: i32 }
impl SubdivCcgNeighbors {
    pub fn unique(&self) -> &[SubdivCcgCoord] {
        &self.coords[..self.coords.len().saturating_sub(self.num_duplicates.max(0) as usize)]
    }
    pub fn duplicates(&self) -> &[SubdivCcgCoord] {
        &self.coords[self.coords.len().saturating_sub(self.num_duplicates.max(0) as usize)..]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum SubdivCcgAdjacencyType { None, Vertex, Edge }
pub fn foreach_visible_grid_vert<F: FnMut(i32)>(key: &CcgKey, grid_hidden: &[Vec<bool>],
                                                grid: i32, mut f: F) {
    if grid_hidden.is_empty() {
        for i in 0..key.grid_area { f(i); }
    } else if let Some(hidden) = grid_hidden.get(grid as usize) {
        for (i, h) in hidden.iter().enumerate() { if !h { f(i as i32); } }
    }
}
pub mod ccg {
    use super::*;
    pub fn grid_range(grid_area: i32, grid: i32) -> std::ops::Range<i32> {
        grid * grid_area..grid * grid_area + grid_area
    }
    pub fn face_range(face_start: i32, face_size: i32, grid_area: i32) -> std::ops::Range<i32> {
        face_start * grid_area..(face_start + face_size) * grid_area
    }
    pub fn grid_xy_to_vert(key: &CcgKey, grid: i32, x: i32, y: i32) -> i32 {
        key.grid_area * grid + ccg_grid_xy_to_index(key.grid_size, x, y)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn coord_roundtrip() {
        let key = CcgKey::from_level(3, true, false);
        assert_eq!(key.grid_size, 5);
        let c = SubdivCcgCoord::from_index(&key, 37);
        assert_eq!(c.to_index(&key), 37);
        let mut seen = Vec::new();
        foreach_visible_grid_vert(&key, &[], 0, |i| seen.push(i));
        assert_eq!(seen.len(), 25);
    }
}
