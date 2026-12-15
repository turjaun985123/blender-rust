//! Rust mirror of upstream `intern/cycles/scene/light_tree_debug.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light_tree_debug.cpp";
pub const ORIGINAL_LINES: u32 = 327;
pub const STATUS: &str = "written-partial: scene/kernel nodes are stand-in records; DOT text generated, file write by caller";

//! Light tree debug plots: Graphviz DOT generation.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z,
                  self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0/l) } else { self } }
    pub fn component(self, dim: usize) -> f32 {
        [self.x, self.y, self.z][dim] }
    pub fn average_abs(self) -> f32 {
        (self.x.abs() + self.y.abs() + self.z.abs()) / 3.0 }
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
                               self.max.z.max(p.z)); }
    pub fn grow(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); } }
    pub fn size(&self) -> Float3 {
        if self.is_empty() { Float3::default() }
        else { self.max.sub(self.min) } }
    pub fn area(&self) -> f32 {
        let s = self.size(); 2.0 * (s.x*s.y + s.y*s.z + s.z*s.x) }
    pub fn center(&self) -> Float3 { self.min.add(self.max).scale(0.5) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrientationBounds {
    pub axis: Float3, pub theta_o: f32, pub theta_e: f32 }
impl Default for OrientationBounds {
    fn default() -> Self {
        Self { axis: Float3::default(), theta_o: 0.0, theta_e: 0.0 } } }
impl OrientationBounds {
    pub fn empty() -> Self {
        Self { axis: Float3::default(), theta_o: f32::MIN_POSITIVE,
               theta_e: f32::MIN_POSITIVE } }
    pub fn is_empty(&self) -> bool { self.axis.is_zero() }
    pub fn calculate_measure(&self) -> f32 {
        if self.is_empty() { return 0.0; }
        let pi = std::f32::consts::PI;
        let theta_w = pi.min(self.theta_o + self.theta_e);
        let cos_o = self.theta_o.cos();
        let sin_o = self.theta_o.sin();
        2.0 * pi * (1.0 - cos_o)
            + (pi / 2.0) * (2.0 * theta_w * sin_o
                - (self.theta_o - 2.0 * theta_w).cos()
                - 2.0 * self.theta_o * sin_o + cos_o)
    }
}
fn orthonormals(axis: Float3) -> (Float3, Float3) {
    let a = if axis.x.abs() < 0.9 { Float3::new(1.0, 0.0, 0.0) }
            else { Float3::new(0.0, 1.0, 0.0) };
    let u = axis.cross(a).normalized();
    (u, axis.cross(u).normalized())
}
pub fn merge_orientation(a_in: &OrientationBounds, b_in: &OrientationBounds)
    -> OrientationBounds {
    if a_in.is_empty() { return *b_in; }
    if b_in.is_empty() { return *a_in; }
    let (a, b) = if b_in.theta_o > a_in.theta_o { (b_in, a_in) }
                 else { (a_in, b_in) };
    let pi = std::f32::consts::PI;
    let cos_a_b = a.axis.dot(b.axis).clamp(-1.0, 1.0);
    let theta_d = cos_a_b.acos();
    let theta_e = a.theta_e.max(b.theta_e);
    if a.theta_o + 5e-4 >= pi.min(theta_d + b.theta_o) {
        return OrientationBounds { axis: a.axis, theta_o: a.theta_o,
                                   theta_e }; }
    let theta_o = (theta_d + a.theta_o + b.theta_o) * 0.5;
    if theta_o >= pi {
        return OrientationBounds { axis: a.axis, theta_o: pi, theta_e }; }
    let new_axis = if cos_a_b < -0.9995 {
        orthonormals(a.axis).0
    } else {
        let theta_r = theta_o - a.theta_o;
        let ortho = b.axis.sub(a.axis.scale(cos_a_b)).normalized();
        a.axis.scale(theta_r.cos()).add(ortho.scale(theta_r.sin()))
    };
    OrientationBounds { axis: new_axis, theta_o, theta_e }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightTreeMeasure {
    pub bbox: BoundBox, pub bcone: OrientationBounds, pub energy: f32 }
impl Default for LightTreeMeasure {
    fn default() -> Self {
        Self { bbox: BoundBox::empty(), bcone: OrientationBounds::empty(),
               energy: 0.0 } } }
impl LightTreeMeasure {
    pub fn is_zero(&self) -> bool { self.energy == 0.0 }
    pub fn add(&mut self, other: &LightTreeMeasure) {
        if !other.is_zero() {
            self.bbox.grow(&other.bbox);
            self.bcone = merge_orientation(&self.bcone, &other.bcone);
            self.energy += other.energy;
        }
    }
    pub fn calculate(&self) -> f32 {
        if self.is_zero() { return 0.0; }
        let area = self.bbox.area();
        let area_measure = if area == 0.0 {
            self.bbox.size().len() } else { area };
        self.energy * area_measure * self.bcone.calculate_measure()
    }
    pub fn reset(&mut self) { *self = Self::default(); }
}
impl std::ops::Add for LightTreeMeasure {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { let mut c = self; c.add(&rhs); c }
}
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
    pub fn add_prim(&mut self, prim: u64) {
        if self.set_membership == 0 { self.set_membership = prim; }
        else if prim != self.set_membership {
            self.set_membership |= prim; self.shareable = false; } }
    pub fn add(&mut self, other: &LightTreeLightLink) {
        if other.set_membership == 0 { return; }
        if self.set_membership == 0 {
            self.set_membership = other.set_membership;
            self.shareable = other.shareable;
        } else if other.set_membership != self.set_membership {
            self.set_membership |= other.set_membership;
            self.shareable = false;
        } else if !other.shareable { self.shareable = false; }
    }
}
impl std::ops::Add for LightTreeLightLink {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { let mut c = self; c.add(&rhs); c }
}
pub const LIGHT_TREE_INSTANCE: i32 = 1 << 0;
pub const LIGHT_TREE_INNER: i32 = 1 << 1;
pub const LIGHT_TREE_LEAF: i32 = 1 << 2;
pub const LIGHT_TREE_DISTANT: i32 = 1 << 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf { pub num_emitters: i32, pub first_emitter_index: i32 }
impl Default for Leaf {
    fn default() -> Self { Self { num_emitters: -1, first_emitter_index: -1 } } }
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
    pub kind: LightTreeNodeKind }
impl LightTreeNode {
    pub fn new(measure: LightTreeMeasure, bit_trail: u32) -> Self {
        Self { measure, light_link: LightTreeLightLink::default(),
            bit_trail, object_id: -1, node_type: LIGHT_TREE_INNER,
            kind: LightTreeNodeKind::default() } }
    pub fn add_emitter(&mut self, e: &LightTreeEmitter) {
        self.measure.add(&e.measure);
        self.light_link.add_prim(e.light_set_membership); }
    pub fn make_leaf(&mut self, first: i32, num: i32) {
        self.kind = LightTreeNodeKind::Leaf(Leaf {
            num_emitters: num, first_emitter_index: first });
        self.node_type = LIGHT_TREE_LEAF; }
    pub fn make_distant(&mut self, first: i32, num: i32) {
        self.kind = LightTreeNodeKind::Leaf(Leaf {
            num_emitters: num, first_emitter_index: first });
        self.node_type = LIGHT_TREE_DISTANT; }
    pub fn make_instance(&mut self, reference_index: i32, object_id: i32) {
        self.kind = LightTreeNodeKind::Instance { reference_index };
        self.object_id = object_id;
        self.node_type = LIGHT_TREE_INSTANCE; }
    pub fn is_leaf(&self) -> bool { self.node_type & LIGHT_TREE_LEAF != 0 }
    pub fn is_inner(&self) -> bool { self.node_type & LIGHT_TREE_INNER != 0 }
    pub fn is_distant(&self) -> bool { self.node_type == LIGHT_TREE_DISTANT }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LightTreeEmitter {
    pub root: Option<Box<LightTreeNode>>, pub prim_id: i32,
    pub object_id: i32, pub centroid: Float3,
    pub light_set_membership: u64, pub measure: LightTreeMeasure }
impl Default for LightTreeEmitter {
    fn default() -> Self {
        Self { root: None, prim_id: -1, object_id: -1,
            centroid: Float3::default(), light_set_membership: 0,
            measure: LightTreeMeasure::default() } } }
impl LightTreeEmitter {
    pub fn is_mesh(&self) -> bool { self.root.is_some() }
    pub fn is_triangle(&self) -> bool { !self.is_mesh() && self.prim_id >= 0 }
    pub fn is_light(&self) -> bool { !self.is_mesh() && self.prim_id < 0 }
    /// Mesh emitter: centroid from object bounds.
    pub fn mesh(object_id: i32, bounds: BoundBox, membership: u64) -> Self {
        Self { object_id, centroid: bounds.center(),
               light_set_membership: membership, ..Default::default() } }
    /// Triangle emitter measure from vertices + emission estimate.
    /// `emission_sampling`: 0 none, 1 front, 2 back, 3 auto/double.
    pub fn triangle(prim_id: i32, object_id: i32, verts: [Float3; 3],
        emission_estimate: Float3, emission_sampling: i32,
        membership: u64, negative_scale: bool) -> Self {
        let pi = std::f32::consts::PI;
        let mut measure = LightTreeMeasure::default();
        let area = 0.5 * verts[1].sub(verts[0])
            .cross(verts[2].sub(verts[0])).len();
        measure.energy = area * emission_estimate.average_abs();
        let centroid = verts[0].add(verts[1]).add(verts[2]).scale(1.0/3.0);
        if emission_sampling == 1 || emission_sampling == 2 {
            let mut axis = verts[1].sub(verts[0])
                .cross(verts[2].sub(verts[0])).normalized();
            if emission_sampling == 2 { axis = axis.scale(-1.0); }
            if negative_scale { axis = axis.scale(-1.0); }
            measure.bcone.axis = axis;
            measure.bcone.theta_o = 0.0;
        } else {
            measure.bcone.axis = verts[0].sub(verts[1]).normalized();
            measure.bcone.theta_o = pi / 2.0;
        }
        measure.bcone.theta_e = pi / 2.0;
        for v in verts { measure.bbox.grow_point(v); }
        Self { prim_id, object_id, centroid,
               light_set_membership: membership, measure,
               ..Default::default() }
    }
}
pub const NUM_BUCKETS: usize = 12;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightTreeBucket {
    pub measure: LightTreeMeasure, pub light_link: LightTreeLightLink,
    pub count: i32 }
impl LightTreeBucket {
    pub fn add(&mut self, e: &LightTreeEmitter) {
        self.measure.add(&e.measure);
        self.light_link.add_prim(e.light_set_membership);
        self.count += 1; }
}
impl std::ops::Add for LightTreeBucket {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self { measure: self.measure + rhs.measure,
               light_link: self.light_link + rhs.light_link,
               count: self.count + rhs.count } }
}

pub fn get_node_id(node: &LightTreeNode, ids: &[(usize, usize)]) -> usize {
    let ptr = node as *const LightTreeNode as usize;
    ids.iter().find(|(p, _)| *p == ptr).map(|(_, id)| *id).unwrap_or(0) }
pub fn get_emitter_id(emitter: &LightTreeEmitter) -> String {
    if emitter.is_mesh() {
        format!("mesh object {}", emitter.object_id)
    } else if emitter.is_triangle() {
        format!("triangle {} object {}", emitter.prim_id, emitter.object_id)
    } else {
        format!("light {} object {}", !emitter.prim_id, emitter.object_id)
    }
}
pub fn set_membership_str(membership: u64) -> String {
    if membership == 0 { return "none".into(); }
    let bits: Vec<String> = (0..64)
        .filter(|i| membership & (1u64 << i) != 0)
        .map(|i| i.to_string()).collect();
    bits.join(",")
}
fn node_label(node: &LightTreeNode) -> String {
    let kind = if node.is_distant() { "distant" }
        else if node.is_leaf() { "leaf" }
        else if matches!(node.kind, LightTreeNodeKind::Instance { .. }) {
            "instance" } else { "inner" };
    format!("{} energy={:.4} sets=[{}] shareable={}", kind,
            node.measure.energy,
            set_membership_str(node.light_link.set_membership),
            node.light_link.shareable)
}
fn recursive_print_node(node: &LightTreeNode, emitters: &[LightTreeEmitter],
    next_id: &mut usize, out: &mut String) -> usize {
    let id = *next_id; *next_id += 1;
    out.push_str(&format!("  n{} [label=\"{}\"];\n", id, node_label(node)));
    match &node.kind {
        LightTreeNodeKind::Inner(children) => {
            for child in children.iter().flatten() {
                let cid = recursive_print_node(child, emitters, next_id, out);
                out.push_str(&format!("  n{} -> n{};\n", id, cid));
            }
        }
        LightTreeNodeKind::Leaf(leaf) => {
            for i in 0..leaf.num_emitters.max(0) {
                let idx = (leaf.first_emitter_index + i) as usize;
                if let Some(e) = emitters.get(idx) {
                    let eid = *next_id; *next_id += 1;
                    out.push_str(&format!(
                        "  n{} [label=\"{}\", shape=box];\n",
                        eid, get_emitter_id(e)));
                    out.push_str(&format!("  n{} -> n{};\n", id, eid));
                }
            }
        }
        LightTreeNodeKind::Instance { reference_index } => {
            out.push_str(&format!(
                "  n{} [label=\"instance of {} object {}\"];\n",
                id, reference_index, node.object_id));
        }
    }
    id
}
pub fn print_emitters(emitters: &[LightTreeEmitter]) -> String {
    emitters.iter().map(|e| format!("{} energy={:.4}",
        get_emitter_id(e), e.measure.energy))
        .collect::<Vec<_>>().join("\n") }
pub fn recursive_print_node_relations(node: &LightTreeNode) -> Vec<(i32, i32)> {
    // (parent object_id, child object_id) pairs.
    let mut out = Vec::new();
    if let LightTreeNodeKind::Inner(children) = &node.kind {
        for child in children.iter().flatten() {
            out.push((node.object_id, child.object_id));
            out.extend(recursive_print_node_relations(child));
        }
    }
    out
}
/// `light_tree_plot_to_file` content (caller writes `filename`).
pub fn light_tree_plot_to_file(root: &LightTreeNode,
    emitters: &[LightTreeEmitter], _filename: &str) -> String {
    let mut out = String::from("digraph light_tree {\n");
    let mut next_id = 0;
    recursive_print_node(root, emitters, &mut next_id, &mut out);
    out.push_str("}\n");
    out
}
/// Kernel node record for the flattened tree plot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelLightTreeNode {
    pub node_type: i32, pub left_child: i32, pub right_child: i32,
    pub first_emitter: i32, pub num_emitters: i32,
    pub set_membership: u64 }
pub fn get_knode_id(index: usize) -> String { format!("k{}", index) }
fn recursive_print_knode(knodes: &[KernelLightTreeNode], index: usize,
                         out: &mut String, seen: &mut Vec<bool>) {
    if index >= knodes.len() || seen[index] { return; }
    seen[index] = true;
    let node = &knodes[index];
    let kind = if node.node_type == LIGHT_TREE_DISTANT { "distant" }
        else if node.node_type & LIGHT_TREE_LEAF != 0 { "leaf" }
        else { "inner" };
    out.push_str(&format!(
        "  {} [label=\"{} emitters={} sets=[{}]\"];\n",
        get_knode_id(index), kind, node.num_emitters,
        set_membership_str(node.set_membership)));
    for child in [node.left_child, node.right_child] {
        if child >= 0 {
            out.push_str(&format!("  {} -> {};\n",
                get_knode_id(index), get_knode_id(child as usize)));
            recursive_print_knode(knodes, child as usize, out, seen);
        }
    }
}
pub fn klight_tree_plot_to_file(root_index: usize,
    knodes: &[KernelLightTreeNode], _filename: &str) -> String {
    let mut out = String::from("digraph kernel_light_tree {\n");
    let mut seen = vec![false; knodes.len()];
    recursive_print_knode(knodes, root_index, &mut out, &mut seen);
    out.push_str("}\n");
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dot_output() {
        let mut root = LightTreeNode::new(LightTreeMeasure::default(), 0);
        let mut leaf = LightTreeNode::new(LightTreeMeasure::default(), 0);
        leaf.make_leaf(0, 1);
        root.kind = LightTreeNodeKind::Inner([Some(Box::new(leaf)), None]);
        let mut e = LightTreeEmitter::default();
        e.prim_id = -1; e.object_id = 3;
        let dot = light_tree_plot_to_file(&root, &[e], "tree.dot");
        assert!(dot.contains("digraph light_tree"));
        assert!(dot.contains("light 0 object 3"));
        assert_eq!(set_membership_str(0b101), "0,2");
        let knodes = vec![KernelLightTreeNode {
            node_type: LIGHT_TREE_LEAF, left_child: -1, right_child: -1,
            first_emitter: 0, num_emitters: 2, set_membership: 1 }];
        let kdot = klight_tree_plot_to_file(0, &knodes, "k.dot");
        assert!(kdot.contains("leaf emitters=2"));
    }
}
