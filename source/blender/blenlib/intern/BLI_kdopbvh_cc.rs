// Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_kdopbvh.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// k-DOP bounding volume hierarchy (`BLI_bvhtree_*`). Each leaf wraps a
// point set (vertex/edge/face) in a discrete oriented polytope: slabs
// along a subset of 13 axes (6=OBB/AABB axes only, 8, 14, 18, 26=full
// k-DOP), inflated by epsilon. `balance` builds an implicit tree of
// arity `tree_type` by recursively splitting leaves at the median along
// the largest-extent axis and joining child hulls. Queries: overlap
// between trees (and self-overlap), plane intersection, nearest point,
// ray cast (single/all), range query, nearest-projected.
//
// Omissions (hence `written-partial`): threaded overlap traversal,
// skip-links, the watertight ray precalc (`IsectRayPrecalc`), optimal-
// order heap nearest search, and upstream's exact implicit-tree node
// layout / intro-sort partition are not reproduced; traversal here is
// recursive over an explicit node arena with the same query semantics.
// Callbacks are closures instead of function-pointer + userdata.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_kdopbvh.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2399;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// `MAX_TREETYPE`
pub const MAX_TREETYPE: i32 = 32;
/// `KDOPBVH_THREAD_LEAF_THRESHOLD` (release value)
pub const KDOPBVH_THREAD_LEAF_THRESHOLD: i32 = 1024;
/// Overlap flags.
pub const BVH_OVERLAP_USE_THREADING: u32 = 1 << 0;
pub const BVH_OVERLAP_RETURN_PAIRS: u32 = 1 << 1;
pub const BVH_OVERLAP_SELF: u32 = 1 << 2;
/// `BVH_NEAREST_OPTIMAL_ORDER`
pub const BVH_NEAREST_OPTIMAL_ORDER: u32 = 1 << 0;
/// `BVH_RAYCAST_WATERTIGHT` / `BVH_RAYCAST_DEFAULT`
pub const BVH_RAYCAST_WATERTIGHT: u32 = 1 << 0;
pub const BVH_RAYCAST_DEFAULT: u32 = BVH_RAYCAST_WATERTIGHT;
/// `BVH_RAYCAST_DIST_MAX`
pub const BVH_RAYCAST_DIST_MAX: f32 = f32::MAX / 2.0;

/// The 13 k-DOP axes (`bvhtree_kdop_axes`).
pub const KDOP_AXES: [[f32; 3]; 13] = [
    [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0],
    [1.0, 1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, -1.0], [1.0, -1.0, -1.0],
    [1.0, 1.0, 0.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0],
    [1.0, -1.0, 0.0], [1.0, 0.0, -1.0], [0.0, 1.0, -1.0],
];
/// Axis lengths, for epsilon correction (`bvhtree_kdop_axes_length`).
pub const KDOP_AXES_LENGTH: [f32; 13] = [
    1.0, 1.0, 1.0,
    1.7320508, 1.7320508, 1.7320508, 1.7320508,
    1.4142135, 1.4142135, 1.4142135, 1.4142135, 1.4142135, 1.4142135,
];

/// Axis subset for a k-DOP type (`axis` argument of `BLI_bvhtree_new`):
/// returns `(start_axis, stop_axis)` into `KDOP_AXES`.
pub fn axis_range(axis: i32) -> Option<(usize, usize)> {
    match axis {
        26 => Some((0, 13)),
        18 => Some((7, 13)),
        14 => Some((0, 7)),
        8 => Some((0, 4)),  // AABB (+ one diagonal slab pair upstream)
        6 => Some((0, 3)),  // OBB axes = AABB here
        _ => None,
    }
}

/// `BVHTreeOverlap`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BvhTreeOverlap {
    pub index_a: i32,
    pub index_b: i32,
}

/// `BVHTreeNearest`: in/out nearest-search state; callback updates it.
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeNearest {
    pub index: i32,
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub dist_sq: f32,
    pub flags: i32,
}
impl Default for BvhTreeNearest {
    fn default() -> Self {
        BvhTreeNearest { index: -1, co: [0.0; 3], no: [0.0; 3],
                         dist_sq: f32::MAX, flags: 0 }
    }
}

/// `BVHTreeRay`
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeRay {
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub radius: f32,
}

/// `BVHTreeRayHit`
#[derive(Clone, Copy, Debug)]
pub struct BvhTreeRayHit {
    pub index: i32,
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub dist: f32,
}
impl Default for BvhTreeRayHit {
    fn default() -> Self {
        BvhTreeRayHit { index: -1, co: [0.0; 3], no: [0.0; 3], dist: BVH_RAYCAST_DIST_MAX }
    }
}

/// One BVH node (`BVHNode`): k-DOP slabs `bv[2*axis]..=bv[2*axis+1]`.
#[derive(Clone, Debug)]
struct BvhNode {
    bv: [f32; 26],
    /// Leaf payload index, -1 for branches.
    index: i32,
    children: Vec<usize>,
    main_axis: usize,
}

impl BvhNode {
    fn empty() -> Self {
        let mut bv = [0.0f32; 26];
        for i in 0..13 {
            bv[2 * i] = f32::INFINITY;
            bv[2 * i + 1] = f32::NEG_INFINITY;
        }
        BvhNode { bv, index: -1, children: Vec::new(), main_axis: 0 }
    }
    fn is_leaf(&self) -> bool { self.children.is_empty() }
}

/// The tree (`BVHTree`). Insert leaves, then `balance`, then query.
pub struct BvhTree {
    nodes: Vec<BvhNode>,
    /// Leaf node ids in insertion order (for update by position).
    leaves: Vec<usize>,
    root: Option<usize>,
    epsilon: f32,
    tree_type: usize,
    axis: i32,
    start_axis: usize,
    stop_axis: usize,
    balanced: bool,
}

impl BvhTree {
    /// `BLI_bvhtree_new`. `maxsize` is a capacity hint; `tree_type` is
    /// the arity (2=binary, 4=quad, ...); `axis` the k-DOP type.
    pub fn new(maxsize: usize, epsilon: f32, tree_type: i32, axis: i32) -> Option<Self> {
        if !(2..=MAX_TREETYPE).contains(&tree_type) {
            return None;
        }
        let (start_axis, stop_axis) = axis_range(axis)?;
        Some(BvhTree {
            nodes: Vec::with_capacity(maxsize),
            leaves: Vec::with_capacity(maxsize),
            root: None,
            // Epsilon at least FLT_EPSILON so tangent rays can hit.
            epsilon: epsilon.max(f32::EPSILON),
            tree_type: tree_type as usize,
            axis,
            start_axis,
            stop_axis,
            balanced: false,
        })
    }

    /// `BLI_bvhtree_insert`: leaf hull over `points`, inflated by epsilon.
    pub fn insert(&mut self, index: i32, points: &[[f32; 3]]) {
        debug_assert!(!self.balanced);
        let mut node = BvhNode::empty();
        node.index = index;
        self.create_kdop_hull(&mut node, points, false);
        self.inflate(&mut node, self.epsilon);
        self.leaves.push(self.nodes.len());
        self.nodes.push(node);
    }

    /// Hull over points (`create_kdop_hull`); `expand` unions into the
    /// existing hull (moving-geometry update) instead of replacing it.
    fn create_kdop_hull(&self, node: &mut BvhNode, points: &[[f32; 3]], expand: bool) {
        if !expand {
            *node = BvhNode { index: node.index, ..BvhNode::empty() };
        }
        for p in points {
            for a in self.start_axis..self.stop_axis {
                let d = dot(KDOP_AXES[a], *p);
                node.bv[2 * a] = node.bv[2 * a].min(d);
                node.bv[2 * a + 1] = node.bv[2 * a + 1].max(d);
            }
        }
    }

    /// `bvhtree_node_inflate`
    fn inflate(&self, node: &mut BvhNode, dist: f32) {
        for a in self.start_axis..self.stop_axis {
            let corrected = dist * KDOP_AXES_LENGTH[a];
            node.bv[2 * a] -= corrected;
            node.bv[2 * a + 1] += corrected;
        }
    }

    /// Join child hulls into a branch (`node_join` / `refit_kdop_hull`).
    fn join(&self, children: &[usize]) -> BvhNode {
        let mut node = BvhNode::empty();
        node.children = children.to_vec();
        for &c in children {
            for a in self.start_axis..self.stop_axis {
                node.bv[2 * a] = node.bv[2 * a].min(self.nodes[c].bv[2 * a]);
                node.bv[2 * a + 1] = node.bv[2 * a + 1].max(self.nodes[c].bv[2 * a + 1]);
            }
        }
        node
    }

    /// `BLI_bvhtree_balance`: build the hierarchy over inserted leaves.
    pub fn balance(&mut self) {
        if self.leaves.is_empty() {
            self.root = None;
            self.balanced = true;
            return;
        }
        let mut order = self.leaves.clone();
        self.root = Some(self.div_nodes(&mut order));
        self.balanced = true;
    }

    /// Recursive median split (`non_recursive_bvh_div_nodes`): split into
    /// `tree_type` groups along the largest-extent axis.
    fn div_nodes(&mut self, leafs: &mut [usize]) -> usize {
        if leafs.len() == 1 {
            return leafs[0];
        }
        if leafs.len() <= self.tree_type {
            let node = self.join(leafs);
            self.nodes.push(node);
            return self.nodes.len() - 1;
        }
        let axis = self.largest_axis(leafs);
        // Sort by hull centre along the axis, then chunk evenly. (Upstream
        // partitions at medians with intro-sort; same balanced shape.)
        let (start, stop) = (self.start_axis, self.stop_axis);
        let _ = (start, stop);
        let nodes = &self.nodes;
        leafs.sort_by(|&a, &b| {
            let ca = nodes[a].bv[2 * axis] + nodes[a].bv[2 * axis + 1];
            let cb = nodes[b].bv[2 * axis] + nodes[b].bv[2 * axis + 1];
            ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let groups = self.tree_type.min(leafs.len());
        let mut children = Vec::with_capacity(groups);
        let mut offset = 0;
        for g in 0..groups {
            let size = (leafs.len() - offset) / (groups - g);
            let child = self.div_nodes(&mut leafs[offset..offset + size]);
            children.push(child);
            offset += size;
        }
        let mut node = self.join(&children);
        node.main_axis = axis;
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    /// Axis of largest hull extent over the leaves (`get_largest_axis`).
    fn largest_axis(&self, leafs: &[usize]) -> usize {
        let mut best = self.start_axis;
        let mut best_extent = f32::NEG_INFINITY;
        for a in self.start_axis..self.stop_axis {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for &l in leafs {
                lo = lo.min(self.nodes[l].bv[2 * a]);
                hi = hi.max(self.nodes[l].bv[2 * a + 1]);
            }
            // Normalise by axis length so diagonal axes compare fairly.
            let extent = (hi - lo) / KDOP_AXES_LENGTH[a];
            if extent > best_extent {
                best_extent = extent;
                best = a;
            }
        }
        best
    }

    /// `BLI_bvhtree_update_node`: replace leaf `index`'s hull (position in
    /// insertion order), optionally unioned with moving geometry.
    pub fn update_node(&mut self, index: usize, points: &[[f32; 3]],
                       points_moving: Option<&[[f32; 3]]>) -> bool {
        if index >= self.leaves.len() {
            return false;
        }
        let node_id = self.leaves[index];
        let mut node = self.nodes[node_id].clone();
        self.create_kdop_hull(&mut node, points, false);
        if let Some(moving) = points_moving {
            self.create_kdop_hull(&mut node, moving, true);
        }
        self.inflate(&mut node, self.epsilon);
        self.nodes[node_id] = node;
        true
    }

    /// `BLI_bvhtree_update_tree`: refit branch hulls bottom-up.
    pub fn update_tree(&mut self) {
        if let Some(root) = self.root {
            self.refit(root);
        }
    }
    fn refit(&mut self, node_id: usize) {
        let children = self.nodes[node_id].children.clone();
        if children.is_empty() {
            return;
        }
        for &c in &children {
            self.refit(c);
        }
        let joined = self.join(&children);
        self.nodes[node_id].bv = joined.bv;
    }

    /// `BLI_bvhtree_get_len`
    pub fn len(&self) -> usize { self.leaves.len() }
    pub fn is_empty(&self) -> bool { self.leaves.is_empty() }
    /// `BLI_bvhtree_get_tree_type`
    pub fn tree_type(&self) -> i32 { self.tree_type as i32 }
    /// `BLI_bvhtree_get_epsilon`
    pub fn epsilon(&self) -> f32 { self.epsilon }
    /// k-DOP type passed to `new`.
    pub fn axis(&self) -> i32 { self.axis }

    /// `BLI_bvhtree_get_bounding_box` (AABB of the root hull).
    pub fn bounding_box(&self) -> Option<([f32; 3], [f32; 3])> {
        let root = self.root?;
        let bv = &self.nodes[root].bv;
        Some(([bv[0], bv[2], bv[4]], [bv[1], bv[3], bv[5]]))
    }

    /// Slab overlap test between two hulls (`tree_overlap_test`), over the
    /// axis subset common to both trees.
    fn hulls_overlap(&self, a: &BvhNode, other: &BvhTree, b: &BvhNode) -> bool {
        let start = self.start_axis.max(other.start_axis);
        let stop = self.stop_axis.min(other.stop_axis);
        (start..stop).all(|ax| {
            a.bv[2 * ax] <= b.bv[2 * ax + 1] && b.bv[2 * ax] <= a.bv[2 * ax + 1]
        })
    }

    /// `BLI_bvhtree_overlap_ex`: all leaf pairs whose hulls overlap;
    /// `callback` may veto a pair. Stops after `max_interactions`
    /// (0 = unlimited).
    pub fn overlap_ex<F: FnMut(i32, i32) -> bool>(
        &self, other: &BvhTree, max_interactions: u32, callback: &mut F,
    ) -> Vec<BvhTreeOverlap> {
        let mut out = Vec::new();
        if let (Some(a), Some(b)) = (self.root, other.root) {
            self.overlap_traverse(a, other, b, max_interactions, callback, &mut out);
        }
        out
    }
    /// `BLI_bvhtree_overlap`
    pub fn overlap(&self, other: &BvhTree) -> Vec<BvhTreeOverlap> {
        self.overlap_ex(other, 0, &mut |_, _| true)
    }
    fn overlap_traverse<F: FnMut(i32, i32) -> bool>(
        &self, a: usize, other: &BvhTree, b: usize, max_interactions: u32,
        callback: &mut F, out: &mut Vec<BvhTreeOverlap>,
    ) {
        if max_interactions > 0 && out.len() as u32 >= max_interactions {
            return;
        }
        let (na, nb) = (&self.nodes[a], &other.nodes[b]);
        if !self.hulls_overlap(na, other, nb) {
            return;
        }
        if na.is_leaf() && nb.is_leaf() {
            if callback(na.index, nb.index) {
                out.push(BvhTreeOverlap { index_a: na.index, index_b: nb.index });
            }
            return;
        }
        // Descend the larger side (both if both are branches).
        if na.is_leaf() {
            for &cb in &nb.children.clone() {
                self.overlap_traverse(a, other, cb, max_interactions, callback, out);
            }
        } else if nb.is_leaf() {
            for &ca in &na.children.clone() {
                self.overlap_traverse(ca, other, b, max_interactions, callback, out);
            }
        } else {
            for &ca in &na.children.clone() {
                for &cb in &nb.children.clone() {
                    self.overlap_traverse(ca, other, cb, max_interactions, callback, out);
                }
            }
        }
    }

    /// `BLI_bvhtree_overlap_self`: each unordered overlapping pair once.
    pub fn overlap_self<F: FnMut(i32, i32) -> bool>(&self, callback: &mut F)
        -> Vec<BvhTreeOverlap> {
        let mut out = Vec::new();
        if let Some(root) = self.root {
            self.overlap_self_traverse(root, root, callback, &mut out);
        }
        out
    }
    fn overlap_self_traverse<F: FnMut(i32, i32) -> bool>(
        &self, a: usize, b: usize, callback: &mut F, out: &mut Vec<BvhTreeOverlap>,
    ) {
        let (na, nb) = (&self.nodes[a], &self.nodes[b]);
        if !self.hulls_overlap(na, self, nb) {
            return;
        }
        if na.is_leaf() && nb.is_leaf() {
            if a < b && callback(na.index, nb.index) {
                out.push(BvhTreeOverlap { index_a: na.index, index_b: nb.index });
            }
            return;
        }
        if a == b {
            // Within one branch: child pairs (i <= j).
            let children = na.children.clone();
            for i in 0..children.len() {
                for j in i..children.len() {
                    self.overlap_self_traverse(children[i], children[j], callback, out);
                }
            }
        } else if na.is_leaf() {
            for &cb in &nb.children.clone() {
                self.overlap_self_traverse(a, cb, callback, out);
            }
        } else if nb.is_leaf() {
            for &ca in &na.children.clone() {
                self.overlap_self_traverse(ca, b, callback, out);
            }
        } else {
            for &ca in &na.children.clone() {
                for &cb in &nb.children.clone() {
                    self.overlap_self_traverse(ca, cb, callback, out);
                }
            }
        }
    }

    /// `BLI_bvhtree_intersect_plane`: leaf indices whose hull straddles
    /// the plane `dot(n, p) + plane[3] = 0` (`tree_intersect_plane_test`
    /// over the AABB slabs).
    pub fn intersect_plane(&self, plane: [f32; 4]) -> Vec<i32> {
        let mut out = Vec::new();
        if let Some(root) = self.root {
            self.plane_traverse(root, plane, &mut out);
        }
        out
    }
    fn plane_traverse(&self, node_id: usize, plane: [f32; 4], out: &mut Vec<i32>) {
        let node = &self.nodes[node_id];
        // Signed distance range of the AABB: centre ± projected half-size.
        let mut centre_dist = plane[3];
        let mut extent = 0.0f32;
        for axis in 0..3 {
            let lo = node.bv[2 * axis];
            let hi = node.bv[2 * axis + 1];
            centre_dist += plane[axis] * (lo + hi) * 0.5;
            extent += plane[axis].abs() * (hi - lo) * 0.5;
        }
        if centre_dist.abs() > extent {
            return; // wholly on one side
        }
        if node.is_leaf() {
            out.push(node.index);
        } else {
            for &c in &node.children.clone() {
                self.plane_traverse(c, plane, out);
            }
        }
    }

    /// Squared distance from point to hull (0 inside), over AABB slabs
    /// (`calc_nearest_point_squared` analogue); also yields closest point.
    fn nearest_point_sq(&self, node: &BvhNode, co: [f32; 3]) -> (f32, [f32; 3]) {
        let mut closest = [0.0f32; 3];
        let mut dist_sq = 0.0f32;
        for axis in 0..3 {
            closest[axis] = co[axis].clamp(node.bv[2 * axis], node.bv[2 * axis + 1]);
            let d = co[axis] - closest[axis];
            dist_sq += d * d;
        }
        (dist_sq, closest)
    }

    /// `BLI_bvhtree_find_nearest_ex`: callback is invoked for candidate
    /// leaves and must update `nearest` when it finds a closer point.
    /// Returns the nearest index or -1.
    pub fn find_nearest_ex<F: FnMut(i32, [f32; 3], &mut BvhTreeNearest)>(
        &self, co: [f32; 3], nearest: &mut BvhTreeNearest, callback: &mut F,
    ) -> i32 {
        if let Some(root) = self.root {
            self.nearest_traverse(root, co, nearest, callback);
        }
        nearest.index
    }
    fn nearest_traverse<F: FnMut(i32, [f32; 3], &mut BvhTreeNearest)>(
        &self, node_id: usize, co: [f32; 3], nearest: &mut BvhTreeNearest, callback: &mut F,
    ) {
        let node = &self.nodes[node_id];
        let (dist_sq, _) = self.nearest_point_sq(node, co);
        if dist_sq > nearest.dist_sq {
            return;
        }
        if node.is_leaf() {
            callback(node.index, co, nearest);
        } else {
            // Visit children nearest-first for better pruning.
            let mut children: Vec<(f32, usize)> = node.children.iter()
                .map(|&c| (self.nearest_point_sq(&self.nodes[c], co).0, c))
                .collect();
            children.sort_by(|a, b| a.0.partial_cmp(&b.0)
                .unwrap_or(std::cmp::Ordering::Equal));
            for (_, c) in children {
                self.nearest_traverse(c, co, nearest, callback);
            }
        }
    }

    /// `BLI_bvhtree_find_nearest_first`: first leaf whose hull contains
    /// the point (within epsilon), or -1 (`dfs_find_duplicate_fast`).
    pub fn find_nearest_first(&self, co: [f32; 3], epsilon: f32) -> i32 {
        fn search(tree: &BvhTree, node_id: usize, co: [f32; 3], eps: f32) -> i32 {
            let node = &tree.nodes[node_id];
            for a in tree.start_axis..tree.stop_axis {
                let d = dot(KDOP_AXES[a], co);
                let slack = eps * KDOP_AXES_LENGTH[a];
                if d < node.bv[2 * a] - slack || d > node.bv[2 * a + 1] + slack {
                    return -1;
                }
            }
            if node.is_leaf() {
                return node.index;
            }
            for &c in &node.children {
                let found = search(tree, c, co, eps);
                if found != -1 {
                    return found;
                }
            }
            -1
        }
        self.root.map_or(-1, |root| search(self, root, co, epsilon))
    }

    /// Ray vs hull slab test (`ray_nearest_hit`): entry distance, or
    /// `None` on miss. `radius` inflates the slabs.
    fn ray_hull_hit(&self, node: &BvhNode, ray: &BvhTreeRay) -> Option<f32> {
        let mut t_min = 0.0f32;
        let mut t_max = f32::INFINITY;
        for a in self.start_axis..self.stop_axis {
            let origin_proj = dot(KDOP_AXES[a], ray.origin);
            let dir_proj = dot(KDOP_AXES[a], ray.direction);
            let slack = ray.radius * KDOP_AXES_LENGTH[a];
            let lo = node.bv[2 * a] - slack;
            let hi = node.bv[2 * a + 1] + slack;
            if dir_proj.abs() < f32::EPSILON {
                if origin_proj < lo || origin_proj > hi {
                    return None;
                }
            } else {
                let inv = 1.0 / dir_proj;
                let mut t0 = (lo - origin_proj) * inv;
                let mut t1 = (hi - origin_proj) * inv;
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                t_min = t_min.max(t0);
                t_max = t_max.min(t1);
                if t_min > t_max {
                    return None;
                }
            }
        }
        Some(t_min)
    }

    /// `BLI_bvhtree_ray_cast_ex`: callback tests candidate leaves and
    /// updates `hit` (shrinking the search distance). Returns hit index.
    pub fn ray_cast_ex<F: FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit)>(
        &self, ray: &BvhTreeRay, hit: &mut BvhTreeRayHit, callback: &mut F,
    ) -> i32 {
        if let Some(root) = self.root {
            self.ray_traverse(root, ray, hit, callback, false);
        }
        hit.index
    }
    /// `BLI_bvhtree_ray_cast_all_ex`: callback sees every leaf the ray
    /// passes, in traversal order.
    pub fn ray_cast_all_ex<F: FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit)>(
        &self, ray: &BvhTreeRay, hit: &mut BvhTreeRayHit, callback: &mut F,
    ) {
        if let Some(root) = self.root {
            self.ray_traverse(root, ray, hit, callback, true);
        }
    }
    fn ray_traverse<F: FnMut(i32, &BvhTreeRay, &mut BvhTreeRayHit)>(
        &self, node_id: usize, ray: &BvhTreeRay, hit: &mut BvhTreeRayHit,
        callback: &mut F, all: bool,
    ) {
        let node = &self.nodes[node_id];
        match self.ray_hull_hit(node, ray) {
            Some(t) if all || t <= hit.dist => {}
            _ => return,
        }
        if node.is_leaf() {
            callback(node.index, ray, hit);
        } else {
            for &c in &node.children.clone() {
                self.ray_traverse(c, ray, hit, callback, all);
            }
        }
    }

    /// `BLI_bvhtree_range_query`: callback for leaves within `radius` of
    /// `co` (hull distance), with squared hull distance.
    pub fn range_query<F: FnMut(i32, [f32; 3], f32)>(
        &self, co: [f32; 3], radius: f32, callback: &mut F,
    ) -> usize {
        let mut count = 0;
        if let Some(root) = self.root {
            self.range_traverse(root, co, radius * radius, callback, &mut count);
        }
        count
    }
    fn range_traverse<F: FnMut(i32, [f32; 3], f32)>(
        &self, node_id: usize, co: [f32; 3], radius_sq: f32,
        callback: &mut F, count: &mut usize,
    ) {
        let node = &self.nodes[node_id];
        let (dist_sq, _) = self.nearest_point_sq(node, co);
        if dist_sq > radius_sq {
            return;
        }
        if node.is_leaf() {
            *count += 1;
            callback(node.index, co, dist_sq);
        } else {
            for &c in &node.children.clone() {
                self.range_traverse(c, co, radius_sq, callback, count);
            }
        }
    }
}

/// `BLI_bvhtree_bb_raycast`: ray vs a single AABB given as
/// `[minx, maxx, miny, maxy, minz, maxz]`; entry distance or -1.
pub fn bb_raycast(bv: [f32; 6], origin: [f32; 3], direction: [f32; 3]) -> f32 {
    let ray = BvhTreeRay { origin, direction, radius: 0.0 };
    let mut node = BvhNode::empty();
    node.bv[0..6].copy_from_slice(&bv);
    // Reuse the slab test with an AABB-only pseudo-tree configuration.
    let mut t_min = 0.0f32;
    let mut t_max = f32::INFINITY;
    for a in 0..3 {
        let lo = node.bv[2 * a];
        let hi = node.bv[2 * a + 1];
        if ray.direction[a].abs() < f32::EPSILON {
            if ray.origin[a] < lo || ray.origin[a] > hi {
                return -1.0;
            }
        } else {
            let inv = 1.0 / ray.direction[a];
            let mut t0 = (lo - ray.origin[a]) * inv;
            let mut t1 = (hi - ray.origin[a]) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return -1.0;
            }
        }
    }
    t_min
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tree_of(points: &[[f32; 3]]) -> BvhTree {
        let mut tree = BvhTree::new(points.len(), 0.0, 2, 6).unwrap();
        for (i, p) in points.iter().enumerate() {
            tree.insert(i as i32, &[*p]);
        }
        tree.balance();
        tree
    }
    #[test]
    fn overlap_and_self() {
        // Two unit triangles overlapping in projection, one far away.
        let mut a = BvhTree::new(2, 0.0, 2, 6).unwrap();
        a.insert(10, &[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]]);
        a.insert(11, &[[5.0,5.0,5.0],[6.0,5.0,5.0],[5.0,6.0,5.0]]);
        a.balance();
        let mut b = BvhTree::new(1, 0.0, 2, 6).unwrap();
        b.insert(20, &[[0.5,0.5,0.0],[1.5,0.5,0.0],[0.5,1.5,0.0]]);
        b.balance();
        assert_eq!(a.overlap(&b), vec![BvhTreeOverlap { index_a: 10, index_b: 20 }]);
        assert!(a.overlap_self(&mut |_, _| true).is_empty());
        let (lo, hi) = a.bounding_box().unwrap();
        // Upstream floors epsilon at FLT_EPSILON, inflates every leaf
        // hull by it, and returns the raw root hull, so the box is
        // epsilon-inflated (6.0/5.0 + EPSILON round back to 6.0/5.0).
        assert_eq!((lo, hi),
                   ([-f32::EPSILON; 3], [6.0, 6.0, 5.0]));
    }
    #[test]
    fn nearest_ray_range_plane() {
        let pts = [[0.0,0.0,0.0],[2.0,0.0,0.0],[0.0,3.0,0.0],[9.0,9.0,9.0]];
        let tree = tree_of(&pts);
        let mut nearest = BvhTreeNearest { dist_sq: 100.0, ..Default::default() };
        let found = tree.find_nearest_ex([1.8, 0.1, 0.0], &mut nearest,
            &mut |index, co, nearest| {
                let p = pts[index as usize];
                let d = (p[0]-co[0]).powi(2) + (p[1]-co[1]).powi(2) + (p[2]-co[2]).powi(2);
                if d < nearest.dist_sq {
                    nearest.dist_sq = d;
                    nearest.index = index;
                    nearest.co = p;
                }
            });
        assert_eq!(found, 1);

        let ray = BvhTreeRay { origin: [-1.0, 0.0, 0.0], direction: [1.0, 0.0, 0.0], radius: 0.0 };
        let mut hits = Vec::new();
        let mut hit = BvhTreeRayHit::default();
        tree.ray_cast_all_ex(&ray, &mut hit, &mut |index, _, _| hits.push(index));
        hits.sort();
        assert_eq!(hits, vec![0, 1]);

        let mut in_range = Vec::new();
        tree.range_query([0.0, 0.0, 0.0], 2.5, &mut |index, _, _| in_range.push(index));
        in_range.sort();
        assert_eq!(in_range, vec![0, 1]);

        // Plane x = 0 straddles only leaves touching it.
        let mut plane_hits = tree.intersect_plane([1.0, 0.0, 0.0, 0.0]);
        plane_hits.sort();
        assert_eq!(plane_hits, vec![0, 2]);
        assert_eq!(tree.find_nearest_first([2.0, 0.0, 0.0], 0.0), 1);
    }
    #[test]
    fn update_and_bb_raycast() {
        let mut tree = tree_of(&[[0.0,0.0,0.0],[1.0,0.0,0.0]]);
        assert!(tree.update_node(0, &[[10.0,0.0,0.0]], None));
        tree.update_tree();
        let (lo, hi) = tree.bounding_box().unwrap();
        // Epsilon-inflated hulls (see overlap_and_self): lo is
        // 1.0 - FLT_EPSILON, hi 10.0 + FLT_EPSILON rounds to 10.0.
        assert_eq!((lo[0], hi[0]), (1.0 - f32::EPSILON, 10.0));
        assert!(!tree.update_node(5, &[[0.0,0.0,0.0]], None));
        assert_eq!(bb_raycast([0.0,1.0,0.0,1.0,0.0,1.0],
                               [-2.0,0.5,0.5],[1.0,0.0,0.0]), 2.0);
        assert_eq!(bb_raycast([0.0,1.0,0.0,1.0,0.0,1.0],
                               [-2.0,2.0,0.5],[1.0,0.0,0.0]), -1.0);
        assert!(BvhTree::new(4, 0.0, 2, 7).is_none());
    }
}
