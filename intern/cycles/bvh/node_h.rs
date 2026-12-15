//! Rust port of `intern/cycles/bvh/node.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/node.h";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written";

/// Axis-aligned bounding box stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn empty() -> Self {
        Self { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] }
    }
    pub fn size(&self) -> [f32; 3] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1], self.max[2] - self.min[2]]
    }
    /// Surface area guarded against degenerate/empty boxes.
    pub fn safe_area(&self) -> f32 {
        let s = self.size();
        if s.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return 0.0;
        }
        2.0 * (s[0] * s[1] + s[1] * s[2] + s[2] * s[0])
    }
    pub fn grow(&mut self, other: &BoundBox) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(other.min[i]);
            self.max[i] = self.max[i].max(other.max[i]);
        }
    }
}

/// Affine transform stand-in (3x4, row major).
pub type Transform = [[f32; 4]; 3];

pub fn transform_identity() -> Transform {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]
}

/// Statistic kinds queryable over a subtree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhStat {
    NodeCount,
    InnerCount,
    LeafCount,
    TriangleCount,
    ChildNodeCount,
    AlignedCount,
    UnalignedCount,
    AlignedInnerCount,
    UnalignedInnerCount,
    AlignedLeafCount,
    UnalignedLeafCount,
    Depth,
}

/// Shared node fields: bounds, visibility mask, optional oriented
/// (unaligned) space, and the motion time range.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhNodeBase {
    pub bounds: BoundBox,
    pub visibility: u32,
    pub is_unaligned: bool,
    pub aligned_space: Option<Box<Transform>>,
    pub time_from: f32,
    pub time_to: f32,
}

impl BvhNodeBase {
    pub fn new(bounds: BoundBox) -> Self {
        Self {
            bounds,
            visibility: 0,
            is_unaligned: false,
            aligned_space: None,
            time_from: 0.0,
            time_to: 1.0,
        }
    }
    pub fn set_aligned_space(&mut self, aligned_space: Transform) {
        self.is_unaligned = true;
        self.aligned_space = Some(Box::new(aligned_space));
    }
    pub fn get_aligned_space(&self) -> Transform {
        self.aligned_space.as_deref().copied().unwrap_or_else(transform_identity)
    }
}

/// Tree node: inner nodes hold up to eight children, leaves hold a
/// primitive range [lo, hi).
#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Inner { base: BvhNodeBase, children: Vec<Option<Box<BvhNode>>> },
    Leaf { base: BvhNodeBase, lo: i32, hi: i32 },
}

pub const MAX_CHILDREN: usize = 8;

impl BvhNode {
    pub fn leaf(bounds: BoundBox, visibility: u32, lo: i32, hi: i32) -> Self {
        let mut base = BvhNodeBase::new(bounds);
        base.visibility = visibility;
        BvhNode::Leaf { base, lo, hi }
    }
    /// Binary inner node; visibility is the union of the children, or
    /// zero when a child is missing (build cancelled).
    pub fn inner_binary(bounds: BoundBox, child0: Option<BvhNode>, child1: Option<BvhNode>) -> Self {
        let mut base = BvhNodeBase::new(bounds);
        if let (Some(a), Some(b)) = (&child0, &child1) {
            base.visibility = a.base().visibility | b.base().visibility;
        }
        BvhNode::Inner {
            base,
            children: vec![child0.map(Box::new), child1.map(Box::new)],
        }
    }
    /// Placeholder inner node with two slots to be filled during build.
    pub fn inner_placeholder(bounds: BoundBox) -> Self {
        BvhNode::Inner { base: BvhNodeBase::new(bounds), children: vec![None, None] }
    }
    pub fn base(&self) -> &BvhNodeBase {
        match self {
            BvhNode::Inner { base, .. } | BvhNode::Leaf { base, .. } => base,
        }
    }
    pub fn base_mut(&mut self) -> &mut BvhNodeBase {
        match self {
            BvhNode::Inner { base, .. } | BvhNode::Leaf { base, .. } => base,
        }
    }
    pub fn is_leaf(&self) -> bool {
        matches!(self, BvhNode::Leaf { .. })
    }
    pub fn num_children(&self) -> usize {
        match self {
            BvhNode::Inner { children, .. } => children.len(),
            BvhNode::Leaf { .. } => 0,
        }
    }
    pub fn get_child(&self, i: usize) -> Option<&BvhNode> {
        match self {
            BvhNode::Inner { children, .. } => children.get(i).and_then(|c| c.as_deref()),
            BvhNode::Leaf { .. } => None,
        }
    }
    pub fn num_triangles(&self) -> i32 {
        match self {
            BvhNode::Leaf { lo, hi, .. } => hi - lo,
            BvhNode::Inner { .. } => 0,
        }
    }
    /// True when any direct child is an unaligned node (leaves: false).
    pub fn has_unaligned(&self) -> bool {
        match self {
            BvhNode::Leaf { .. } => false,
            BvhNode::Inner { children, .. } => children
                .iter()
                .flatten()
                .any(|c| c.base().is_unaligned),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bx() -> BoundBox {
        BoundBox { min: [0.0; 3], max: [1.0; 3] }
    }
    #[test]
    fn inner_visibility_is_union() {
        let n = BvhNode::inner_binary(
            bx(),
            Some(BvhNode::leaf(bx(), 0b01, 0, 3)),
            Some(BvhNode::leaf(bx(), 0b10, 3, 5)),
        );
        assert_eq!(n.base().visibility, 0b11);
        assert_eq!(n.num_children(), 2);
        assert_eq!(n.get_child(1).unwrap().num_triangles(), 2);
        assert!(!n.has_unaligned());
    }
    #[test]
    fn cancelled_build_visibility_zero() {
        let n = BvhNode::inner_binary(bx(), Some(BvhNode::leaf(bx(), 7, 0, 1)), None);
        assert_eq!(n.base().visibility, 0);
    }
    #[test]
    fn aligned_space_roundtrip() {
        let mut base = BvhNodeBase::new(bx());
        assert_eq!(base.get_aligned_space(), transform_identity());
        let mut t = transform_identity();
        t[0][3] = 2.0;
        base.set_aligned_space(t);
        assert!(base.is_unaligned);
        assert_eq!(base.get_aligned_space()[0][3], 2.0);
        assert_eq!(bx().safe_area(), 6.0);
    }
}
