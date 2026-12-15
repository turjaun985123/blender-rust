//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_paint_bvh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! PBVH: spatial BVH over mesh/grids/BMesh elements for sculpt/paint.
//! Omissions: BMesh/grids node payloads, draw cache GPU buffers, and
//! raycast detail; tree build, bounds, search and ray-AABB are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_paint_bvh.hh";
pub const ORIGINAL_LINES: u32 = 679;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhType { Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PbvhTopologyUpdateMode { Subdivide = 1, Collapse = 2 }
pub mod node_flags {
    pub const NONE: u32 = 0;
    pub const LEAF: u32 = 1 << 0;
    pub const FULLY_HIDDEN: u32 = 1 << 10;
    pub const FULLY_MASKED: u32 = 1 << 11;
    pub const FULLY_UNMASKED: u32 = 1 << 12;
    pub const UPDATE_TOPOLOGY: u32 = 1 << 13;
    pub const TOPOLOGY_UPDATED: u32 = 1 << 17;
}
#[derive(Clone, Debug, Default)]
pub struct PbvhNode {
    pub flags: u32,
    pub bounds_min: [f32; 3], pub bounds_max: [f32; 3],
    pub bounds_orig_min: [f32; 3], pub bounds_orig_max: [f32; 3],
    pub children: Option<(usize, usize)>,
    pub faces: Vec<i32>, pub verts: Vec<i32>,
    pub mask_min: f32, pub mask_max: f32,
}
impl PbvhNode {
    pub fn is_leaf(&self) -> bool { self.flags & node_flags::LEAF != 0 }
    pub fn fully_hidden(&self) -> bool { self.flags & node_flags::FULLY_HIDDEN != 0 }
    pub fn set_fully_hidden(&mut self, v: bool) { self.set_flag(node_flags::FULLY_HIDDEN, v); }
    pub fn fully_masked(&self) -> bool { self.flags & node_flags::FULLY_MASKED != 0 }
    pub fn set_fully_masked(&mut self, v: bool) { self.set_flag(node_flags::FULLY_MASKED, v); }
    pub fn fully_unmasked(&self) -> bool { self.flags & node_flags::FULLY_UNMASKED != 0 }
    pub fn set_fully_unmasked(&mut self, v: bool) { self.set_flag(node_flags::FULLY_UNMASKED, v); }
    pub fn mark_topology_update(&mut self) { self.flags |= node_flags::UPDATE_TOPOLOGY; }
    fn set_flag(&mut self, flag: u32, v: bool) {
        if v { self.flags |= flag; } else { self.flags &= !flag; }
    }
    pub fn store_bounds_orig(&mut self) {
        self.bounds_orig_min = self.bounds_min; self.bounds_orig_max = self.bounds_max;
    }
    pub fn center(&self) -> [f32; 3] {
        [(self.bounds_min[0]+self.bounds_max[0])/2.0,
         (self.bounds_min[1]+self.bounds_max[1])/2.0,
         (self.bounds_min[2]+self.bounds_max[2])/2.0]
    }
    pub fn ray_intersects(&self, origin: [f32; 3], dir: [f32; 3]) -> Option<f32> {
        let mut tmin = 0.0f32; let mut tmax = f32::INFINITY;
        for i in 0..3 {
            if dir[i].abs() < 1e-9 {
                if origin[i] < self.bounds_min[i] || origin[i] > self.bounds_max[i] { return None; }
            } else {
                let inv = 1.0 / dir[i];
                let (mut t0, mut t1) = ((self.bounds_min[i]-origin[i])*inv,
                                        (self.bounds_max[i]-origin[i])*inv);
                if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
                tmin = tmin.max(t0); tmax = tmax.min(t1);
                if tmax < tmin { return None; }
            }
        }
        Some(tmin)
    }
    pub fn sphere_intersects(&self, center: [f32; 3], radius: f32) -> bool {
        let mut dist2 = 0.0f32;
        for i in 0..3 {
            let d = if center[i] < self.bounds_min[i] { self.bounds_min[i] - center[i] }
                    else if center[i] > self.bounds_max[i] { center[i] - self.bounds_max[i] }
                    else { 0.0 };
            dist2 += d * d;
        }
        dist2 <= radius * radius
    }
}
#[derive(Clone, Debug, Default)]
pub struct DrawCache { pub dirty: bool, pub vert_count: usize }
pub struct PbvhTree {
    pub tree_type: PbvhType,
    pub nodes: Vec<PbvhNode>,
    pub positions_changed: bool,
    pub visibility_changed: bool,
    pub topology_changed: bool,
    pub face_sets_changed: bool,
    pub masks_changed: bool,
    pub draw_cache: DrawCache,
    pub pixels_built: bool,
}
impl PbvhTree {
    /// Build from triangles: `faces` are vertex-index triples into `positions`.
    pub fn from_mesh(positions: &[[f32; 3]], faces: &[[i32; 3]], leaf_limit: usize) -> Self {
        let mut tree = Self { tree_type: PbvhType::Mesh, nodes: Vec::new(),
            positions_changed: false, visibility_changed: false, topology_changed: false,
            face_sets_changed: false, masks_changed: false,
            draw_cache: DrawCache::default(), pixels_built: false };
        let face_ids: Vec<i32> = (0..faces.len() as i32).collect();
        tree.build_node(positions, faces, face_ids, leaf_limit.max(1));
        tree
    }
    fn build_node(&mut self, positions: &[[f32; 3]], faces: &[[i32; 3]],
                  face_ids: Vec<i32>, leaf_limit: usize) -> usize {
        let index = self.nodes.len();
        self.nodes.push(PbvhNode::default());
        let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        let mut verts: Vec<i32> = Vec::new();
        for &f in &face_ids {
            for &v in &faces[f as usize] {
                if !verts.contains(&v) { verts.push(v); }
                let p = positions[v as usize];
                for i in 0..3 { mn[i] = mn[i].min(p[i]); mx[i] = mx[i].max(p[i]); }
            }
        }
        if face_ids.is_empty() { mn = [0.0; 3]; mx = [0.0; 3]; }
        self.nodes[index].bounds_min = mn; self.nodes[index].bounds_max = mx;
        self.nodes[index].store_bounds_orig();
        if face_ids.len() <= leaf_limit {
            self.nodes[index].flags |= node_flags::LEAF;
            self.nodes[index].faces = face_ids;
            self.nodes[index].verts = verts;
            return index;
        }
        // Split along longest axis at the median face centroid.
        let extent = [mx[0]-mn[0], mx[1]-mn[1], mx[2]-mn[2]];
        let axis = (0..3).max_by(|a, b| extent[*a].partial_cmp(&extent[*b]).unwrap()).unwrap();
        let centroid = |f: i32| faces[f as usize].iter()
            .map(|v| positions[*v as usize][axis]).sum::<f32>() / 3.0;
        let mut sorted = face_ids;
        sorted.sort_by(|a, b| centroid(*a).partial_cmp(&centroid(*b)).unwrap());
        let mid = sorted.len() / 2;
        let right = sorted.split_off(mid);
        let left_child = self.build_node(positions, faces, sorted, leaf_limit);
        let right_child = self.build_node(positions, faces, right, leaf_limit);
        self.nodes[index].children = Some((left_child, right_child));
        index
    }
    pub fn nodes_num(&self) -> usize { self.nodes.len() }
    pub fn all_leaf_nodes(&self) -> Vec<usize> {
        self.nodes.iter().enumerate().filter(|(_, n)| n.is_leaf()).map(|(i, _)| i).collect()
    }
    /// Leaf nodes intersecting a sphere (brush search).
    pub fn search_nodes(&self, center: [f32; 3], radius: f32) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.nodes.is_empty() { self.search_rec(0, center, radius, &mut out); }
        out
    }
    fn search_rec(&self, index: usize, center: [f32; 3], radius: f32, out: &mut Vec<usize>) {
        let node = &self.nodes[index];
        if node.fully_hidden() || !node.sphere_intersects(center, radius) { return; }
        match node.children {
            Some((l, r)) => { self.search_rec(l, center, radius, out);
                              self.search_rec(r, center, radius, out); }
            None => out.push(index),
        }
    }
    /// Nearest leaf hit by a ray; returns (node index, distance).
    pub fn raycast(&self, origin: [f32; 3], dir: [f32; 3]) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        if !self.nodes.is_empty() { self.ray_rec(0, origin, dir, &mut best); }
        best
    }
    fn ray_rec(&self, index: usize, origin: [f32; 3], dir: [f32; 3],
               best: &mut Option<(usize, f32)>) {
        let node = &self.nodes[index];
        let Some(t) = node.ray_intersects(origin, dir) else { return };
        if best.map(|(_, bt)| t > bt).unwrap_or(false) { return; }
        match node.children {
            Some((l, r)) => { self.ray_rec(l, origin, dir, best);
                              self.ray_rec(r, origin, dir, best); }
            None => *best = Some((index, t)),
        }
    }
    pub fn tag_positions_changed(&mut self) { self.positions_changed = true; self.draw_cache.dirty = true; }
    pub fn tag_visibility_changed(&mut self) { self.visibility_changed = true; }
    pub fn tag_topology_changed(&mut self) { self.topology_changed = true; }
    pub fn tag_face_sets_changed(&mut self) { self.face_sets_changed = true; }
    pub fn tag_masks_changed(&mut self) { self.masks_changed = true; }
    /// Recompute node bounds from positions, leaves first (reverse order
    /// works because children are appended after parents).
    pub fn update_bounds(&mut self, positions: &[[f32; 3]]) {
        for i in (0..self.nodes.len()).rev() {
            if self.nodes[i].is_leaf() {
                let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for &v in &self.nodes[i].verts.clone() {
                    let p = positions[v as usize];
                    for a in 0..3 { mn[a] = mn[a].min(p[a]); mx[a] = mx[a].max(p[a]); }
                }
                if !self.nodes[i].verts.is_empty() {
                    self.nodes[i].bounds_min = mn; self.nodes[i].bounds_max = mx;
                }
            } else if let Some((l, r)) = self.nodes[i].children {
                for a in 0..3 {
                    self.nodes[i].bounds_min[a] = self.nodes[l].bounds_min[a].min(self.nodes[r].bounds_min[a]);
                    self.nodes[i].bounds_max[a] = self.nodes[l].bounds_max[a].max(self.nodes[r].bounds_max[a]);
                }
            }
        }
        self.positions_changed = false;
    }
    pub fn build_pixels(&mut self) { self.pixels_built = true; }
    pub fn pixels_free(&mut self) { self.pixels_built = false; }
    pub fn mark_rebuild_pixels(&mut self) { self.pixels_built = false; }
}
pub fn count_grid_quads(grid_size: i32, grids_num: i32) -> i32 {
    if grid_size <= 1 { 0 } else { (grid_size - 1) * (grid_size - 1) * grids_num }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn build_search_ray() {
    let pos = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0],
               [10.0,0.0,0.0],[11.0,0.0,0.0],[10.0,1.0,0.0]];
    let faces = [[0,1,2],[3,4,5]];
    let tree = PbvhTree::from_mesh(&pos, &faces, 1);
    assert_eq!(tree.all_leaf_nodes().len(), 2);
    assert_eq!(tree.search_nodes([0.0,0.0,0.0], 0.5).len(), 1);
    assert!(tree.raycast([0.2,0.2,5.0],[0.0,0.0,-1.0]).is_some());
    assert!(tree.raycast([5.0,5.0,5.0],[0.0,0.0,-1.0]).is_none());
} }
