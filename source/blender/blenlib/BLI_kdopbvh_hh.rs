//! BVH over element AABBs (upstream `BLI_kdopbvh.hh`).
//! Upstream nodes store k-DOP slabs; here each node stores an AABB plus
//! the 13-axis ranges are exposed as constants. Queries traverse the tree
//! and invoke callbacks for candidate elements (caller does exact tests,
//! matching upstream callback contract).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_kdopbvh.hh";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: AABB nodes instead of k-DOP slabs; projected-nearest approximated; no threading";
pub const BVH_OVERLAP_USE_THREADING: i32 = 1 << 0;
pub const BVH_OVERLAP_RETURN_PAIRS: i32 = 1 << 1;
pub const BVH_OVERLAP_SELF: i32 = 1 << 2;
pub const BVH_NEAREST_OPTIMAL_ORDER: i32 = 1 << 0;
pub const BVH_RAYCAST_WATERTIGHT: i32 = 1 << 0;
pub const BVH_RAYCAST_DEFAULT: i32 = BVH_RAYCAST_WATERTIGHT;
pub const BVH_RAYCAST_DIST_MAX: f32 = f32::MAX / 2.0;
/// The 13 k-DOP axes (3 coordinate + 6 edge + 4 face diagonals), normalized-ish.
pub const BVHTREE_KDOP_AXES: [[f32; 3]; 13] = [
    [1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],
    [0.7071,0.7071,0.0],[0.7071,-0.7071,0.0],[0.7071,0.0,0.7071],[0.7071,0.0,-0.7071],
    [0.0,0.7071,0.7071],[0.0,0.7071,-0.7071],
    [0.5774,0.5774,0.5774],[0.5774,0.5774,-0.5774],[0.5774,-0.5774,0.5774],[-0.5774,0.5774,0.5774],
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BvhTreeOverlap { pub index_a: i32, pub index_b: i32 }
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeNearest { pub index: i32, pub co: [f32;3], pub no: [f32;3], pub dist_sq: f32, pub flags: i32 }
impl Default for BvhTreeNearest {
    fn default() -> Self { Self { index: -1, co: [0.0;3], no: [0.0;3], dist_sq: f32::MAX, flags: 0 } }
}
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeRay { pub origin: [f32;3], pub direction: [f32;3], pub radius: f32 }
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeRayHit { pub index: i32, pub co: [f32;3], pub no: [f32;3], pub dist: f32 }
impl Default for BvhTreeRayHit {
    fn default() -> Self { Self { index: -1, co: [0.0;3], no: [0.0;3], dist: BVH_RAYCAST_DIST_MAX } }
}
#[derive(Clone, Debug)]
struct Elem { index: i32, min: [f32;3], max: [f32;3], center: [f32;3] }
#[derive(Clone, Debug)]
enum Node { Leaf(Vec<usize>), Split { left: Box<Node>, right: Box<Node>, min: [f32;3], max: [f32;3] } }
pub struct BvhTree {
    elems: Vec<Elem>, root: Option<Node>, epsilon: f32, tree_type: i8, axis: i8, balanced: bool,
}
fn aabb_overlap(a_min: [f32;3], a_max: [f32;3], b_min: [f32;3], b_max: [f32;3]) -> bool {
    (0..3).all(|k| a_min[k] <= b_max[k] && b_min[k] <= a_max[k])
}
fn aabb_dist_sq(min: [f32;3], max: [f32;3], p: [f32;3]) -> f32 {
    (0..3).map(|k| { let d = (min[k]-p[k]).max(p[k]-max[k]).max(0.0); d*d }).sum()
}
fn ray_aabb(min: [f32;3], max: [f32;3], origin: [f32;3], dir: [f32;3], radius: f32) -> Option<f32> {
    let (mut tmin, mut tmax) = (0.0f32, f32::INFINITY);
    for k in 0..3 {
        let (lo, hi) = (min[k]-radius, max[k]+radius);
        if dir[k].abs() < 1e-12 {
            if origin[k] < lo || origin[k] > hi { return None; }
        } else {
            let inv = 1.0 / dir[k];
            let (mut t0, mut t1) = ((lo-origin[k])*inv, (hi-origin[k])*inv);
            if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
            tmin = tmin.max(t0); tmax = tmax.min(t1);
            if tmax < tmin { return None; }
        }
    }
    Some(tmin)
}
impl BvhTree {
    pub fn new(_maxsize: usize, epsilon: f32, tree_type: i8, axis: i8) -> Self {
        Self { elems: Vec::new(), root: None, epsilon, tree_type, axis, balanced: false }
    }
    pub fn insert(&mut self, index: i32, points: &[[f32;3]]) {
        if points.is_empty() { return; }
        let (mut min, mut max) = (points[0], points[0]);
        for p in points { for k in 0..3 { min[k] = min[k].min(p[k]); max[k] = max[k].max(p[k]); } }
        for k in 0..3 { min[k] -= self.epsilon; max[k] += self.epsilon; }
        let center = [(min[0]+max[0])/2.0, (min[1]+max[1])/2.0, (min[2]+max[2])/2.0];
        self.elems.push(Elem { index, min, max, center });
        self.balanced = false;
    }
    pub fn balance(&mut self) {
        let mut ids: Vec<usize> = (0..self.elems.len()).collect();
        self.root = self.build(&mut ids);
        self.balanced = true;
    }
    fn build(&self, ids: &mut [usize]) -> Option<Node> {
        if ids.is_empty() { return None; }
        let (mut min, mut max) = (self.elems[ids[0]].min, self.elems[ids[0]].max);
        for &i in ids.iter() { for k in 0..3 {
            min[k] = min[k].min(self.elems[i].min[k]); max[k] = max[k].max(self.elems[i].max[k]); } }
        if ids.len() <= 4 { return Some(Node::Leaf(ids.to_vec())); }
        let axis = (0..3).max_by(|&a, &b| (max[a]-min[a]).total_cmp(&(max[b]-min[b]))).unwrap_or(0);
        let mid = ids.len() / 2;
        ids.select_nth_unstable_by(mid, |&a, &b| self.elems[a].center[axis].total_cmp(&self.elems[b].center[axis]));
        let (l, r) = ids.split_at_mut(mid);
        Some(Node::Split { left: Box::new(self.build(l).unwrap()),
                           right: Box::new(self.build(r).unwrap()), min, max })
    }
    fn ensure(&mut self) { if !self.balanced { self.balance(); } }
    pub fn len(&self) -> usize { self.elems.len() }
    pub fn is_empty(&self) -> bool { self.elems.is_empty() }
    pub fn tree_type(&self) -> i8 { self.tree_type }
    pub fn epsilon(&self) -> f32 { self.epsilon }
    pub fn bounding_box(&self) -> ([f32;3], [f32;3]) {
        if self.elems.is_empty() { return ([0.0;3], [0.0;3]); }
        let (mut min, mut max) = (self.elems[0].min, self.elems[0].max);
        for e in &self.elems { for k in 0..3 { min[k] = min[k].min(e.min[k]); max[k] = max[k].max(e.max[k]); } }
        (min, max)
    }
    pub fn update_node(&mut self, index: i32, points: &[[f32;3]]) -> bool {
        if let Some(pos) = self.elems.iter().position(|e| e.index == index) {
            self.elems.remove(pos);
            self.insert(index, points);
            true
        } else { false }
    }
    pub fn update_tree(&mut self) { self.balance(); }
    fn collect_overlap(&self, node: &Node, min: [f32;3], max: [f32;3], out: &mut Vec<usize>) {
        match node {
            Node::Leaf(ids) => for &i in ids {
                if aabb_overlap(self.elems[i].min, self.elems[i].max, min, max) { out.push(i); }
            },
            Node::Split { left, right, min: nmin, max: nmax } => {
                if aabb_overlap(*nmin, *nmax, min, max) {
                    self.collect_overlap(left, min, max, out);
                    self.collect_overlap(right, min, max, out);
                }
            }
        }
    }
    pub fn overlap(&mut self, other: &mut BvhTree, mut callback: impl FnMut(i32, i32) -> bool)
        -> Vec<BvhTreeOverlap>
    {
        self.ensure(); other.ensure();
        let mut pairs = Vec::new();
        for e in &self.elems {
            let mut hits = Vec::new();
            if let Some(root) = &other.root { other.collect_overlap(root, e.min, e.max, &mut hits); }
            for h in hits {
                let (a, b) = (e.index, other.elems[h].index);
                if callback(a, b) { pairs.push(BvhTreeOverlap { index_a: a, index_b: b }); }
            }
        }
        pairs
    }
    pub fn overlap_self(&mut self, callback: impl FnMut(i32, i32) -> bool) -> Vec<BvhTreeOverlap> {
        self.ensure();
        let mut pairs = Vec::new();
        let mut cb = callback;
        for i in 0..self.elems.len() {
            let mut hits = Vec::new();
            if let Some(root) = &self.root {
                self.collect_overlap(root, self.elems[i].min, self.elems[i].max, &mut hits);
            }
            for h in hits {
                if h > i && cb(self.elems[i].index, self.elems[h].index) {
                    pairs.push(BvhTreeOverlap { index_a: self.elems[i].index, index_b: self.elems[h].index });
                }
            }
        }
        pairs
    }
    pub fn intersect_plane(&mut self, plane: [f32;4]) -> Vec<i32> {
        self.ensure();
        self.elems.iter().filter(|e| {
            let c = e.center;
            let ext = (0..3).map(|k| ((e.max[k]-e.min[k])/2.0 * plane[k]).abs()).sum::<f32>();
            (plane[0]*c[0] + plane[1]*c[1] + plane[2]*c[2] + plane[3]).abs() <= ext
        }).map(|e| e.index).collect()
    }
    /// Callback receives candidate index and may tighten `nearest`.
    pub fn find_nearest(&mut self, co: [f32;3], nearest: &mut BvhTreeNearest,
                        mut callback: impl FnMut(i32, [f32;3], &mut BvhTreeNearest)) -> i32
    {
        self.ensure();
        fn walk(tree: &BvhTree, node: &Node, co: [f32;3], nearest: &mut BvhTreeNearest,
                cb: &mut dyn FnMut(i32, [f32;3], &mut BvhTreeNearest)) {
            match node {
                Node::Leaf(ids) => for &i in ids {
                    if aabb_dist_sq(tree.elems[i].min, tree.elems[i].max, co) <= nearest.dist_sq {
                        cb(tree.elems[i].index, co, nearest);
                    }
                },
                Node::Split { left, right, min, max } => {
                    if aabb_dist_sq(*min, *max, co) <= nearest.dist_sq {
                        walk(tree, left, co, nearest, cb);
                        walk(tree, right, co, nearest, cb);
                    }
                }
            }
        }
        if let Some(root) = &self.root {
            // Clone-free borrow trick: root borrowed from self, walk needs &self too — both shared.
            walk(self, root, co, nearest, &mut callback);
        }
        nearest.index
    }
    pub fn ray_cast(&mut self, co: [f32;3], dir: [f32;3], radius: f32, hit: &mut BvhTreeRayHit,
                    mut callback: impl FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit)) -> i32
    {
        self.ensure();
        let ray = BvhTreeRay { origin: co, direction: dir, radius };
        fn walk(tree: &BvhTree, node: &Node, ray: &BvhTreeRay, hit: &mut BvhTreeRayHit,
                cb: &mut dyn FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit)) {
            match node {
                Node::Leaf(ids) => for &i in ids {
                    if let Some(t) = ray_aabb(tree.elems[i].min, tree.elems[i].max, ray.origin, ray.direction, ray.radius) {
                        if t <= hit.dist { cb(tree.elems[i].index, ray, hit); }
                    }
                },
                Node::Split { left, right, min, max } => {
                    if let Some(t) = ray_aabb(*min, *max, ray.origin, ray.direction, ray.radius) {
                        if t <= hit.dist { walk(tree, left, ray, hit, cb); walk(tree, right, ray, hit, cb); }
                    }
                }
            }
        }
        if let Some(root) = &self.root { walk(self, root, &ray, hit, &mut callback); }
        hit.index
    }
    pub fn ray_cast_all(&mut self, co: [f32;3], dir: [f32;3], radius: f32, hit_dist: f32,
                        mut callback: impl FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit))
    {
        let mut hit = BvhTreeRayHit { dist: hit_dist, ..Default::default() };
        self.ray_cast(co, dir, radius, &mut hit, |i, ray, h| {
            let saved = h.dist;
            callback(i, ray, h);
            h.dist = saved; // all-hits: do not tighten
        });
    }
    pub fn range_query(&mut self, co: [f32;3], radius: f32,
                       mut callback: impl FnMut(i32, [f32;3], f32)) -> i32
    {
        self.ensure();
        let mut count = 0;
        let mut hits = Vec::new();
        if let Some(root) = &self.root {
            self.collect_overlap(root,
                [co[0]-radius, co[1]-radius, co[2]-radius],
                [co[0]+radius, co[1]+radius, co[2]+radius], &mut hits);
        }
        for h in hits {
            let d = aabb_dist_sq(self.elems[h].min, self.elems[h].max, co);
            if d <= radius * radius { callback(self.elems[h].index, co, d); count += 1; }
        }
        count
    }
}
/// Ray vs bounding-volume slab test; returns distance along segment or -1.
pub fn bli_bvhtree_bb_raycast(bv: [f32;6], light_start: [f32;3], light_end: [f32;3]) -> (f32, [f32;3]) {
    let dir = [light_end[0]-light_start[0], light_end[1]-light_start[1], light_end[2]-light_start[2]];
    match ray_aabb([bv[0],bv[1],bv[2]], [bv[3],bv[4],bv[5]], light_start, dir, 0.0) {
        Some(t) if t <= 1.0 => (t, [light_start[0]+dir[0]*t, light_start[1]+dir[1]*t, light_start[2]+dir[2]*t]),
        _ => (-1.0, light_start),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn queries() {
        let mut tree = BvhTree::new(16, 0.0, 6, 0);
        for i in 0..10 {
            let c = [i as f32 * 2.0, 0.0, 0.0];
            tree.insert(i, &[[c[0]-0.5,-0.5,-0.5],[c[0]+0.5,0.5,0.5]]);
        }
        tree.balance();
        assert_eq!(tree.len(), 10);
        let mut nearest = BvhTreeNearest { dist_sq: 100.0, ..Default::default() };
        let idx = tree.find_nearest([4.1, 0.0, 0.0], &mut nearest, |i, co, n| {
            let d = (co[0] - i as f32 * 2.0).powi(2);
            if d < n.dist_sq { n.dist_sq = d; n.index = i; }
        });
        assert_eq!(idx, 2);
        let mut hit = BvhTreeRayHit::default();
        let h = tree.ray_cast([-5.0,0.0,0.0], [1.0,0.0,0.0], 0.0, &mut hit, |i, ray, hit| {
            let t = i as f32 * 2.0 - 0.5 - ray.origin[0];
            if t < hit.dist { hit.dist = t; hit.index = i; }
        });
        assert_eq!(h, 0);
        assert_eq!(tree.range_query([0.0,0.0,0.0], 1.0, |_,_,_| {}), 1);
        assert!(tree.overlap_self(|_,_| true).is_empty());
    }
}
