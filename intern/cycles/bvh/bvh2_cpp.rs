//! Binary BVH packing and refit: the build tree is flattened into
//! float4 node records (aligned or unaligned), primitives are written in
//! leaf order, and refit recomputes bounds/visibility bottom-up.
//! Own-word implementation over stand-ins; see STATUS for omissions.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/bvh2.cpp";
pub const ORIGINAL_LINES: u32 = 646;
pub const STATUS: &str = "written-partial: instance-BVH merging into the top level, motion prim_time packing, device upload";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn splat(v: f32) -> Self { Self { x: v, y: v, z: v } }
    pub fn axis(&self, d: usize) -> f32 { [self.x, self.y, self.z][d] }
    pub fn set_axis(&mut self, d: usize, v: f32) {
        match d { 0 => self.x = v, 1 => self.y = v, _ => self.z = v }
    }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self { x: self.x+o.x, y: self.y+o.y, z: self.z+o.z } } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self { x: self.x-o.x, y: self.y-o.y, z: self.z-o.z } } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self { x: self.x*o.x, y: self.y*o.y, z: self.z*o.z } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Vec3, pub max: Vec3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Vec3) {
        for d in 0..3 {
            self.min.set_axis(d, self.min.axis(d).min(p.axis(d)));
            self.max.set_axis(d, self.max.axis(d).max(p.axis(d)));
        }
    }
    pub fn grow_box(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
    pub fn center(&self) -> Vec3 { (self.min + self.max) * Vec3::splat(0.5) }
    pub fn half_area(&self) -> f32 {
        if self.is_empty() { return 0.0; }
        let s = self.max - self.min;
        (s.x * s.y + s.y * s.z + s.z * s.x).max(0.0)
    }
    pub fn union(a: &BoundBox, b: &BoundBox) -> BoundBox {
        let mut u = *a; u.grow_box(b); u
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub bounds: BoundBox, pub prim_index: i32, pub object_index: i32,
    pub prim_type: i32, pub visibility: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange { pub start: usize, pub end: usize, pub bounds: BoundBox }
impl BvhRange { pub fn size(&self) -> usize { self.end.saturating_sub(self.start) } }
#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Leaf { start: usize, end: usize, bounds: BoundBox, visibility: u32 },
    Inner { bounds: BoundBox, visibility: u32, left: Box<BvhNode>, right: Box<BvhNode> },
}
impl BvhNode {
    pub fn bounds(&self) -> BoundBox {
        match self { Self::Leaf { bounds, .. } | Self::Inner { bounds, .. } => *bounds }
    }
    pub fn visibility(&self) -> u32 {
        match self { Self::Leaf { visibility, .. } | Self::Inner { visibility, .. } => *visibility }
    }
    pub fn is_leaf(&self) -> bool { matches!(self, Self::Leaf { .. }) }
    pub fn leaf_count(&self) -> usize {
        match self { Self::Leaf { .. } => 1,
            Self::Inner { left, right, .. } => left.leaf_count() + right.leaf_count() }
    }
    pub fn prim_count(&self) -> usize {
        match self { Self::Leaf { start, end, .. } => end - start,
            Self::Inner { left, right, .. } => left.prim_count() + right.prim_count() }
    }
}

pub const BVH_NODE_SIZE: usize = 4;
pub const BVH_NODE_LEAF_SIZE: usize = 1;
pub const BVH_UNALIGNED_NODE_SIZE: usize = 7;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub origin: Vec3, pub scale: Vec3 }
impl Default for Transform {
    fn default() -> Self { Self { origin: Vec3::default(), scale: Vec3::splat(1.0) } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BvhStackEntry { pub idx: i32, pub is_leaf: bool }
impl BvhStackEntry {
    pub fn encode_idx(&self) -> i32 { if self.is_leaf { -(self.idx + 1) } else { self.idx } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedBvh {
    pub nodes: Vec<[f32; 4]>,
    pub prim_type: Vec<i32>, pub prim_index: Vec<i32>, pub prim_object: Vec<i32>,
    pub instances: Vec<i32>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhParams { pub use_unaligned_nodes: bool, pub max_leaf_size: usize }
impl Default for BvhParams {
    fn default() -> Self { Self { use_unaligned_nodes: false, max_leaf_size: 1 } }
}
#[derive(Clone, Debug, Default)] pub struct Progress { pub fraction: f64 }
#[derive(Clone, Debug, Default)] pub struct Stats { pub num_nodes: usize, pub num_leaves: usize }

pub struct Bvh2 {
    pub params: BvhParams,
    pub num_geometry: usize,
    pub num_objects: usize,
    pub references: Vec<BvhReference>,
    pub root: Option<BvhNode>,
    pub pack: PackedBvh,
}
impl Bvh2 {
    pub fn new(params: BvhParams, num_geometry: usize, num_objects: usize,
               references: Vec<BvhReference>) -> Self {
        Self { params, num_geometry, num_objects, references, root: None,
               pack: PackedBvh::default() }
    }
    fn stride(&self) -> usize {
        if self.params.use_unaligned_nodes { BVH_UNALIGNED_NODE_SIZE } else { BVH_NODE_SIZE }
    }
    /// BVH2 keeps binary children as built; widening is a no-op here
    /// (wider layouts override it).
    pub fn widen_children_nodes(&self, root: BvhNode) -> BvhNode { root }
    pub fn build(&mut self, root: BvhNode, progress: &mut Progress, stats: &mut Stats) {
        let root = self.widen_children_nodes(root);
        stats.num_leaves = root.leaf_count();
        self.pack_nodes(&root);
        self.pack_primitives(&root);
        stats.num_nodes = self.pack.nodes.len() / self.stride().max(1);
        self.root = Some(root);
        progress.fraction = 1.0;
    }
    /// Flatten the tree depth-first. Inner record (aligned): child bounds
    /// mins/maxs with encoded child indices and visibility packed into
    /// the w lanes; leaf record: primitive range and visibility.
    pub fn pack_nodes(&mut self, root: &BvhNode) {
        self.pack.nodes.clear();
        // Reserve slots in a first pass so child indices are stable.
        fn count(node: &BvhNode) -> usize {
            match node { BvhNode::Leaf { .. } => 1,
                BvhNode::Inner { left, right, .. } => 1 + count(left) + count(right) }
        }
        let stride = self.stride();
        self.pack.nodes = vec![[0.0; 4]; count(root) * stride];
        let mut next = 0usize;
        self.pack_node(root, &mut next);
    }
    fn pack_node(&mut self, node: &BvhNode, next: &mut usize) -> BvhStackEntry {
        let idx = *next as i32;
        *next += 1;
        match node {
            BvhNode::Leaf { start, end, bounds, visibility } => {
                self.pack_leaf(idx, *start, *end, *bounds, *visibility);
                BvhStackEntry { idx, is_leaf: true }
            }
            BvhNode::Inner { left, right, .. } => {
                let e0 = self.pack_node(left, next);
                let e1 = self.pack_node(right, next);
                if self.params.use_unaligned_nodes {
                    self.pack_unaligned_inner(idx, left, right, e0, e1);
                } else {
                    self.pack_aligned_inner(idx, left, right, e0, e1);
                }
                BvhStackEntry { idx, is_leaf: false }
            }
        }
    }
    fn write(&mut self, idx: i32, lane: usize, v: [f32; 4]) {
        let at = idx as usize * self.stride() + lane;
        if at < self.pack.nodes.len() { self.pack.nodes[at] = v; }
    }
    pub fn pack_leaf(&mut self, idx: i32, start: usize, end: usize,
                     bounds: BoundBox, visibility: u32) {
        self.write(idx, 0, [start as f32, end as f32, visibility as f32, 1.0]);
        if self.stride() > 1 {
            self.write(idx, 1, [bounds.min.x, bounds.min.y, bounds.min.z, 0.0]);
            self.write(idx, 2, [bounds.max.x, bounds.max.y, bounds.max.z, 0.0]);
            self.write(idx, 3, [0.0; 4]);
        }
    }
    pub fn pack_aligned_node(&mut self, idx: i32, b0: BoundBox, b1: BoundBox,
                             c0: i32, c1: i32, vis0: u32, vis1: u32) {
        self.write(idx, 0, [b0.min.x, b0.min.y, b0.min.z, c0 as f32]);
        self.write(idx, 1, [b0.max.x, b0.max.y, b0.max.z, vis0 as f32]);
        self.write(idx, 2, [b1.min.x, b1.min.y, b1.min.z, c1 as f32]);
        self.write(idx, 3, [b1.max.x, b1.max.y, b1.max.z, vis1 as f32]);
    }
    pub fn pack_aligned_inner(&mut self, idx: i32, left: &BvhNode, right: &BvhNode,
                              e0: BvhStackEntry, e1: BvhStackEntry) {
        self.pack_aligned_node(idx, left.bounds(), right.bounds(),
            e0.encode_idx(), e1.encode_idx(), left.visibility(), right.visibility());
    }
    pub fn pack_unaligned_node(&mut self, idx: i32, t0: Transform, t1: Transform,
                               b0: BoundBox, b1: BoundBox, c0: i32, c1: i32,
                               vis0: u32, vis1: u32) {
        // Transform rows precede the aligned-style bounds record.
        self.write(idx, 0, [t0.origin.x, t0.origin.y, t0.origin.z, t0.scale.x]);
        self.write(idx, 1, [t1.origin.x, t1.origin.y, t1.origin.z, t1.scale.x]);
        self.write(idx, 2, [t0.scale.y, t0.scale.z, t1.scale.y, t1.scale.z]);
        self.write(idx, 3, [b0.min.x, b0.min.y, b0.min.z, c0 as f32]);
        self.write(idx, 4, [b0.max.x, b0.max.y, b0.max.z, vis0 as f32]);
        self.write(idx, 5, [b1.min.x, b1.min.y, b1.min.z, c1 as f32]);
        self.write(idx, 6, [b1.max.x, b1.max.y, b1.max.z, vis1 as f32]);
    }
    pub fn pack_unaligned_inner(&mut self, idx: i32, left: &BvhNode, right: &BvhNode,
                                e0: BvhStackEntry, e1: BvhStackEntry) {
        self.pack_unaligned_node(idx, Transform::default(), Transform::default(),
            left.bounds(), right.bounds(), e0.encode_idx(), e1.encode_idx(),
            left.visibility(), right.visibility());
    }
    /// Primitives in leaf order (depth-first), matching leaf ranges when
    /// the build already ordered references that way.
    pub fn pack_primitives(&mut self, root: &BvhNode) {
        self.pack.prim_type.clear(); self.pack.prim_index.clear(); self.pack.prim_object.clear();
        fn walk(node: &BvhNode, refs: &[BvhReference], pack: &mut PackedBvh) {
            match node {
                BvhNode::Leaf { start, end, .. } => {
                    for r in &refs[*start..(*end).min(refs.len())] {
                        pack.prim_type.push(r.prim_type);
                        pack.prim_index.push(r.prim_index);
                        pack.prim_object.push(r.object_index);
                    }
                }
                BvhNode::Inner { left, right, .. } => { walk(left, refs, pack); walk(right, refs, pack); }
            }
        }
        walk(root, &self.references, &mut self.pack);
    }
    pub fn pack_instances(&mut self, object_ids: &[i32]) {
        self.pack.instances = object_ids.to_vec();
    }
    /// Recompute bounds/visibility from current primitive bounds, then
    /// repack nodes (primitive order unchanged).
    pub fn refit(&mut self, progress: &mut Progress) {
        if let Some(root) = self.root.take() {
            let root = self.refit_node(root);
            self.pack_nodes(&root);
            self.root = Some(root);
        }
        progress.fraction = 1.0;
    }
    fn refit_node(&self, node: BvhNode) -> BvhNode {
        match node {
            BvhNode::Leaf { start, end, .. } => {
                let (bounds, visibility) = self.refit_primitives(start, end);
                BvhNode::Leaf { start, end, bounds, visibility }
            }
            BvhNode::Inner { left, right, .. } => {
                let left = self.refit_node(*left);
                let right = self.refit_node(*right);
                BvhNode::Inner { bounds: BoundBox::union(&left.bounds(), &right.bounds()),
                    visibility: left.visibility() | right.visibility(),
                    left: Box::new(left), right: Box::new(right) }
            }
        }
    }
    pub fn refit_primitives(&self, start: usize, end: usize) -> (BoundBox, u32) {
        let mut bounds = BoundBox::empty();
        let mut visibility = 0u32;
        for r in &self.references[start..end.min(self.references.len())] {
            bounds.grow_box(&r.bounds);
            visibility |= r.visibility;
        }
        (bounds, visibility)
    }
    pub fn refit_nodes(&mut self) {
        let mut p = Progress::default();
        self.refit(&mut p);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn leaf(start: usize, x: f32) -> BvhNode {
        BvhNode::Leaf { start, end: start + 1, visibility: 1,
            bounds: BoundBox { min: Vec3 { x, y: 0.0, z: 0.0 },
                               max: Vec3 { x: x + 1.0, y: 1.0, z: 1.0 } } }
    }
    fn refs() -> Vec<BvhReference> {
        (0..2).map(|i| BvhReference { prim_index: i, object_index: 0, prim_type: 0,
            visibility: 1, bounds: BoundBox { min: Vec3 { x: i as f32 * 10.0, y: 0.0, z: 0.0 },
            max: Vec3 { x: i as f32 * 10.0 + 1.0, y: 1.0, z: 1.0 } } }).collect()
    }
    #[test] fn pack_and_refit() {
        let root = BvhNode::Inner { bounds: BoundBox::empty(), visibility: 1,
            left: Box::new(leaf(0, 0.0)), right: Box::new(leaf(1, 10.0)) };
        let mut b = Bvh2::new(BvhParams::default(), 1, 1, refs());
        let (mut p, mut s) = (Progress::default(), Stats::default());
        b.build(root, &mut p, &mut s);
        assert_eq!(s.num_leaves, 2);
        assert_eq!(b.pack.nodes.len(), 3 * BVH_NODE_SIZE);
        assert_eq!(b.pack.prim_index, vec![0, 1]);
        // Move a primitive; refit must widen the root bounds.
        b.references[1].bounds.max.x = 50.0;
        b.refit(&mut p);
        assert_eq!(b.root.as_ref().unwrap().bounds().max.x, 50.0);
    }
    #[test] fn unaligned_stride() {
        let mut b = Bvh2::new(BvhParams { use_unaligned_nodes: true, max_leaf_size: 1 },
                              1, 1, refs());
        let (mut p, mut s) = (Progress::default(), Stats::default());
        b.build(leaf(0, 0.0), &mut p, &mut s);
        assert_eq!(b.pack.nodes.len(), BVH_UNALIGNED_NODE_SIZE);
    }
}
