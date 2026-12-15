//! Rust mirror of upstream `intern/cycles/scene/light_tree.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light_tree.h";
pub const ORIGINAL_LINES: u32 = 464;
pub const STATUS: &str = "written-partial: emitter scene/object references are id records; tree build in cpp mirror";

//! Light tree declaration: orientation bounds, measure, nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0/l) } else { self } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(f32::MIN, f32::MIN, f32::MIN) } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y),
                               self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y),
                               self.max.z.max(p.z));
    }
    pub fn grow(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); } }
    pub fn size(&self) -> Float3 {
        if self.is_empty() { Float3::default() } else { self.max.sub(self.min) } }
    pub fn area(&self) -> f32 {
        let s = self.size();
        2.0 * (s.x*s.y + s.y*s.z + s.z*s.x) }
    pub fn center(&self) -> Float3 {
        self.min.add(self.max).scale(0.5) }
}
/// Orientation cone bounding normals and emission (`OrientationBounds`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrientationBounds {
    pub axis: Float3, pub theta_o: f32, pub theta_e: f32 }
impl Default for OrientationBounds {
    fn default() -> Self {
        Self { axis: Float3::default(), theta_o: 0.0, theta_e: 0.0 } } }
impl OrientationBounds {
    pub fn new(axis: Float3, theta_o: f32, theta_e: f32) -> Self {
        Self { axis, theta_o, theta_e } }
    pub fn empty() -> Self {
        Self { axis: Float3::default(), theta_o: f32::MIN_POSITIVE,
               theta_e: f32::MIN_POSITIVE } }
    pub fn is_empty(&self) -> bool { self.axis.is_zero() }
}
/// SAOH measure of a cluster (`LightTreeMeasure`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightTreeMeasure {
    pub bbox: BoundBox, pub bcone: OrientationBounds, pub energy: f32 }
impl Default for LightTreeMeasure {
    fn default() -> Self {
        Self { bbox: BoundBox::empty(), bcone: OrientationBounds::empty(),
               energy: 0.0 } } }
impl LightTreeMeasure {
    pub fn new(bbox: BoundBox, bcone: OrientationBounds, energy: f32) -> Self {
        Self { bbox, bcone, energy } }
    pub fn is_zero(&self) -> bool { self.energy == 0.0 }
    pub fn reset(&mut self) { *self = Self::default(); }
    /// Uniform-scale transform; returns false for non-uniform scale.
    pub fn transform(&mut self, cols: [Float3; 3], trans: Float3) -> bool {
        let (lx, ly, lz) = (cols[0].len(), cols[1].len(), cols[2].len());
        let scale = lx;
        if scale == 0.0 || (ly-scale).abs() > 1e-6*scale
            || (lz-scale).abs() > 1e-6*scale { return false; }
        let mut bbox = BoundBox::empty();
        for i in 0..8 {
            let c = Float3::new(
                if i & 1 == 0 { self.bbox.min.x } else { self.bbox.max.x },
                if i & 2 == 0 { self.bbox.min.y } else { self.bbox.max.y },
                if i & 4 == 0 { self.bbox.min.z } else { self.bbox.max.z });
            bbox.grow_point(cols[0].scale(c.x).add(cols[1].scale(c.y))
                .add(cols[2].scale(c.z)).add(trans));
        }
        self.bbox = bbox;
        let axis = cols[0].scale(self.bcone.axis.x)
            .add(cols[1].scale(self.bcone.axis.y))
            .add(cols[2].scale(self.bcone.axis.z));
        self.bcone.axis = axis.scale(1.0/scale);
        self.energy *= scale * scale;
        true
    }
}
/// Light-linking membership (`LightTreeLightLink`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightTreeLightLink {
    pub set_membership: u64, pub shareable: bool,
    pub shared_node_index: i32 }
impl Default for LightTreeLightLink {
    fn default() -> Self {
        Self { set_membership: 0, shareable: true, shared_node_index: -1 } } }
impl LightTreeLightLink {
    pub fn new(set_membership: u64) -> Self {
        Self { set_membership, ..Default::default() } }
    pub fn add_prim(&mut self, prim_set_membership: u64) {
        if self.set_membership == 0 {
            self.set_membership = prim_set_membership;
        } else if prim_set_membership != self.set_membership {
            self.set_membership |= prim_set_membership;
            self.shareable = false;
        }
    }
    pub fn add(&mut self, other: &LightTreeLightLink) {
        if other.set_membership == 0 { return; }
        if self.set_membership == 0 {
            self.set_membership = other.set_membership;
            self.shareable = other.shareable;
        } else if other.set_membership != self.set_membership {
            self.set_membership |= other.set_membership;
            self.shareable = false;
        } else if !other.shareable {
            self.shareable = false;
        }
    }
}
pub const LIGHT_TREE_INSTANCE: i32 = 1 << 0;
pub const LIGHT_TREE_INNER: i32 = 1 << 1;
pub const LIGHT_TREE_LEAF: i32 = 1 << 2;
pub const LIGHT_TREE_DISTANT: i32 = 1 << 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf { pub num_emitters: i32, pub first_emitter_index: i32 }
impl Default for Leaf {
    fn default() -> Self { Self { num_emitters: -1, first_emitter_index: -1 } } }
/// Node variant (`Leaf` / `Inner` / `Instance`).
#[derive(Clone, Debug, PartialEq)]
pub enum LightTreeNodeKind {
    Leaf(Leaf),
    Inner([Option<Box<LightTreeNode>>; 2]),
    Instance { reference_index: i32 },
}
impl Default for LightTreeNodeKind {
    fn default() -> Self { Self::Inner([None, None]) } }
#[derive(Clone, Debug, PartialEq)]
pub struct LightTreeNode {
    pub measure: LightTreeMeasure, pub light_link: LightTreeLightLink,
    pub bit_trail: u32, pub object_id: i32, pub node_type: i32,
    pub kind: LightTreeNodeKind,
}
impl LightTreeNode {
    pub fn new(measure: LightTreeMeasure, bit_trail: u32) -> Self {
        Self { measure, light_link: LightTreeLightLink::default(),
            bit_trail, object_id: -1, node_type: LIGHT_TREE_INNER,
            kind: LightTreeNodeKind::default() } }
    pub fn make_leaf(&mut self, first_emitter_index: i32, num_emitters: i32) {
        self.kind = LightTreeNodeKind::Leaf(Leaf {
            num_emitters, first_emitter_index });
        self.node_type = LIGHT_TREE_LEAF;
    }
    pub fn make_distant(&mut self, first_emitter_index: i32,
                        num_emitters: i32) {
        self.kind = LightTreeNodeKind::Leaf(Leaf {
            num_emitters, first_emitter_index });
        self.node_type = LIGHT_TREE_DISTANT;
    }
    pub fn make_instance(&mut self, reference_index: i32, object_id: i32) {
        self.kind = LightTreeNodeKind::Instance { reference_index };
        self.object_id = object_id;
        self.node_type = LIGHT_TREE_INSTANCE;
    }
    pub fn is_instance(&self) -> bool {
        self.node_type & LIGHT_TREE_INSTANCE != 0 }
    pub fn is_leaf(&self) -> bool { self.node_type & LIGHT_TREE_LEAF != 0 }
    pub fn is_inner(&self) -> bool { self.node_type & LIGHT_TREE_INNER != 0 }
    pub fn is_distant(&self) -> bool {
        self.node_type == LIGHT_TREE_DISTANT }
    pub fn get_leaf(&self) -> Option<Leaf> {
        if let LightTreeNodeKind::Leaf(l) = self.kind { Some(l) } else { None } }
}
/// Emitter record (`LightTreeEmitter`): mesh subtree, triangle or light.
#[derive(Clone, Debug, PartialEq)]
pub struct LightTreeEmitter {
    pub root: Option<Box<LightTreeNode>>,
    pub prim_id: i32, pub object_id: i32, pub centroid: Float3,
    pub light_set_membership: u64, pub measure: LightTreeMeasure,
}
impl Default for LightTreeEmitter {
    fn default() -> Self {
        Self { root: None, prim_id: -1, object_id: -1,
            centroid: Float3::default(), light_set_membership: 0,
            measure: LightTreeMeasure::default() } } }
impl LightTreeEmitter {
    pub fn is_mesh(&self) -> bool { self.root.is_some() }
    pub fn is_triangle(&self) -> bool { !self.is_mesh() && self.prim_id >= 0 }
    pub fn is_light(&self) -> bool { !self.is_mesh() && self.prim_id < 0 }
}
pub const LIGHT_TREE_NUM_BUCKETS: i32 = 12;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightTreeBucket {
    pub measure: LightTreeMeasure, pub light_link: LightTreeLightLink,
    pub count: i32 }
pub const MIN_EMITTERS_PER_THREAD: i32 = 4096;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Child { #[default] SelfNode = -1, Left = 0, Right = 1 }
/// `LightTree` record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightTree {
    pub root: Option<Box<LightTreeNode>>,
    pub emitters: Vec<LightTreeEmitter>,
    pub local_lights: Vec<LightTreeEmitter>,
    pub distant_lights: Vec<LightTreeEmitter>,
    pub mesh_lights: Vec<LightTreeEmitter>,
    pub max_lights_in_leaf: u32, pub num_nodes: i32,
    pub num_triangles: usize, pub light_link_receiver_used: u64,
}
impl LightTree {
    pub fn new(max_lights_in_leaf: u32) -> Self {
        Self { max_lights_in_leaf, light_link_receiver_used: 1,
               ..Default::default() } }
    pub fn create_node(&mut self, measure: LightTreeMeasure, bit_trail: u32)
        -> Box<LightTreeNode> {
        self.num_nodes += 1;
        Box::new(LightTreeNode::new(measure, bit_trail))
    }
    pub fn num_emitters(&self) -> usize { self.emitters.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn link_and_node() {
        let mut link = LightTreeLightLink::default();
        link.add_prim(0b01); assert!(link.shareable);
        link.add_prim(0b10);
        assert_eq!(link.set_membership, 0b11); assert!(!link.shareable);
        let mut node = LightTreeNode::new(LightTreeMeasure::default(), 0);
        assert!(node.is_inner());
        node.make_leaf(3, 2);
        assert!(node.is_leaf());
        assert_eq!(node.get_leaf().unwrap().num_emitters, 2);
        assert_eq!(LIGHT_TREE_NUM_BUCKETS, 12);
        assert!(OrientationBounds::empty().is_empty());
    }
}
