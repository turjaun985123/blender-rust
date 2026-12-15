//! Rust mirror of upstream `intern/cycles/scene/light_tree.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light_tree.cpp";
pub const ORIGINAL_LINES: u32 = 650;
pub const STATUS: &str = "written-partial: scene/object/light inputs are stand-in records; parallel build sequential";

//! Light tree construction: SAOH measure, bucket split, build.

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

pub fn sort_leaf(emitters: &mut [LightTreeEmitter], start: usize, end: usize) {
    if end > start {
        emitters[start..end]
            .sort_by_key(|e| e.light_set_membership); } }
pub fn triangle_usable_as_light(shader_index: i32, num_shaders: usize,
                                emission_sampling: i32) -> bool {
    shader_index >= 0 && (shader_index as usize) < num_shaders
        && emission_sampling != 0 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightTree {
    pub root: Option<Box<LightTreeNode>>,
    pub emitters: Vec<LightTreeEmitter>,
    pub local_lights: Vec<LightTreeEmitter>,
    pub distant_lights: Vec<LightTreeEmitter>,
    pub mesh_lights: Vec<LightTreeEmitter>,
    pub max_lights_in_leaf: u32, pub num_nodes: i32,
    pub num_triangles: usize, pub light_link_receiver_used: u64,
    pub cancelled: bool }
impl LightTree {
    pub fn new(max_lights_in_leaf: u32) -> Self {
        Self { max_lights_in_leaf, light_link_receiver_used: 1,
               ..Default::default() } }
    pub fn create_node(&mut self, measure: LightTreeMeasure, bit_trail: u32)
        -> Box<LightTreeNode> {
        self.num_nodes += 1;
        Box::new(LightTreeNode::new(measure, bit_trail)) }
    pub fn add_mesh(&mut self, triangles: Vec<LightTreeEmitter>) {
        self.emitters.extend(triangles); }
    /// Build top-level tree: local+mesh left, distant leaf right.
    pub fn build(&mut self) -> bool {
        if self.local_lights.is_empty() && self.distant_lights.is_empty()
            && self.mesh_lights.is_empty() { return false; }
        let num_emissive = self.emitters.len();
        let mut local = std::mem::take(&mut self.local_lights);
        let mut mesh = std::mem::take(&mut self.mesh_lights);
        let num_local = num_emissive + local.len() + mesh.len();
        self.emitters.append(&mut local);
        self.emitters.append(&mut mesh);
        let mut root = self.create_node(LightTreeMeasure::default(), 0);
        self.recursive_build(&mut root, 0, num_emissive, num_local, 0, 1);
        if self.cancelled { self.root = None; return false; }
        let num_distant = self.distant_lights.len();
        let mut distant_node =
            self.create_node(LightTreeMeasure::default(), 1);
        for e in &self.distant_lights { distant_node.add_emitter(e); }
        sort_leaf(&mut self.distant_lights, 0, num_distant);
        distant_node.make_distant(num_local as i32, num_distant as i32);
        if let LightTreeNodeKind::Inner(children) = &mut root.kind {
            let left_measure = children[0].as_ref()
                .map(|c| c.measure).unwrap_or_default();
            let left_link = children[0].as_ref()
                .map(|c| c.light_link).unwrap_or_default();
            root.measure = left_measure + distant_node.measure;
            root.light_link = left_link + distant_node.light_link;
            children[1] = Some(distant_node);
        }
        root.light_link.shareable = false;
        let mut distant = std::mem::take(&mut self.distant_lights);
        self.emitters.append(&mut distant);
        self.root = Some(root);
        true
    }
    fn recursive_build(&mut self, parent: &mut LightTreeNode,
        child: usize, start: usize, end: usize, bit_trail: u32,
        depth: u32) {
        if self.cancelled { return; }
        let mut node = self.create_node(LightTreeMeasure::default(),
                                        bit_trail);
        let (split, middle, split_dim) = {
            let emitters = &self.emitters;
            self.should_split(emitters, start, end,
                              &mut node.measure, &mut node.light_link)
        };
        if split {
            if split_dim >= 0 {
                let dim = split_dim as usize;
                self.emitters[start..end].sort_by(|a, b|
                    a.centroid.component(dim)
                        .partial_cmp(&b.centroid.component(dim))
                        .unwrap_or(std::cmp::Ordering::Equal));
            }
            let middle = middle.clamp(start + 1, end.saturating_sub(1)
                                      .max(start + 1));
            self.recursive_build(&mut node, 0, start, middle, bit_trail,
                                 depth + 1);
            self.recursive_build(&mut node, 1, middle, end,
                                 bit_trail | (1u32 << depth.min(31)),
                                 depth + 1);
        } else {
            sort_leaf(&mut self.emitters, start, end);
            node.make_leaf(start as i32, (end - start) as i32);
        }
        if let LightTreeNodeKind::Inner(children) = &mut parent.kind {
            children[child] = Some(node);
        }
    }
    /// Returns (should_split, middle, split_dim).
    pub fn should_split(&self, emitters: &[LightTreeEmitter],
        start: usize, end: usize, measure: &mut LightTreeMeasure,
        light_link: &mut LightTreeLightLink) -> (bool, usize, i32) {
        let num = end - start;
        if num < 2 {
            if num == 1 {
                *measure = emitters[start].measure;
                *light_link = LightTreeLightLink::new(
                    emitters[start].light_set_membership);
            }
            return (false, start, -1);
        }
        let mut middle = (start + end) / 2;
        let mut split_dim = -1i32;
        let mut centroid_bbox = BoundBox::empty();
        for e in &emitters[start..end] {
            centroid_bbox.grow_point(e.centroid); }
        let extent = centroid_bbox.size();
        let max_extent = extent.x.max(extent.y).max(extent.z).max(0.0);
        let mut total_cost = 0.0f32;
        let mut min_cost = f32::MAX;
        for dim in 0..3 {
            let mut buckets = [LightTreeBucket::default(); NUM_BUCKETS];
            let inv_extent;
            if centroid_bbox.size().component(dim) == 0.0 {
                if dim != 0 { continue; }
                inv_extent = f32::MAX;
                for e in &emitters[start..end] { buckets[0].add(e); }
            } else {
                inv_extent = 1.0 / centroid_bbox.size().component(dim);
                for e in &emitters[start..end] {
                    let idx = (NUM_BUCKETS as f32
                        * (e.centroid.component(dim)
                           - centroid_bbox.min.component(dim))
                        * inv_extent) as i32;
                    buckets[idx.clamp(0, NUM_BUCKETS as i32 - 1) as usize]
                        .add(e);
                }
            }
            let mut left = [LightTreeBucket::default(); NUM_BUCKETS - 1];
            left[0] = buckets[0];
            for i in 1..NUM_BUCKETS - 1 { left[i] = left[i-1] + buckets[i]; }
            if dim == 0 {
                *measure = left[NUM_BUCKETS-2].measure
                    + buckets[NUM_BUCKETS-1].measure;
                *light_link = left[NUM_BUCKETS-2].light_link
                    + buckets[NUM_BUCKETS-1].light_link;
                if centroid_bbox.size().is_zero() { break; }
                if centroid_bbox.size().component(dim) == 0.0 { continue; }
                total_cost = measure.calculate();
                if total_cost == 0.0 { break; }
            }
            let mut right = [LightTreeBucket::default(); NUM_BUCKETS - 1];
            right[NUM_BUCKETS-2] = buckets[NUM_BUCKETS-1];
            for i in (0..NUM_BUCKETS-2).rev() {
                right[i] = right[i+1] + buckets[i+1]; }
            let regularization = max_extent * inv_extent;
            for split in 0..NUM_BUCKETS - 1 {
                let cost = regularization
                    * (left[split].measure.calculate()
                       + right[split].measure.calculate());
                if cost < total_cost && cost < min_cost {
                    min_cost = cost;
                    split_dim = dim as i32;
                    middle = start + left[split].count as usize;
                }
            }
        }
        (min_cost < total_cost
            || num > self.max_lights_in_leaf as usize, middle, split_dim)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn emitter(x: f32, energy: f32) -> LightTreeEmitter {
        let mut e = LightTreeEmitter::default();
        e.centroid = Float3::new(x, 0.0, 0.0);
        e.measure.energy = energy;
        e.measure.bbox.grow_point(e.centroid);
        e.measure.bbox.grow_point(e.centroid.add(Float3::new(0.1,0.1,0.1)));
        e.measure.bcone = OrientationBounds { axis: Float3::new(0.0,0.0,1.0),
            theta_o: 0.0, theta_e: 0.5 };
        e.light_set_membership = 1;
        e
    }
    #[test] fn orientation_merge() {
        let a = OrientationBounds { axis: Float3::new(0.0,0.0,1.0),
            theta_o: 0.1, theta_e: 0.2 };
        let m = merge_orientation(&OrientationBounds::empty(), &a);
        assert_eq!(m.theta_o, 0.1);
        assert!(a.calculate_measure() > 0.0);
        assert_eq!(OrientationBounds::empty().calculate_measure(), 0.0);
    }
    #[test] fn build_tree() {
        let mut tree = LightTree::new(2);
        tree.local_lights = (0..8).map(|i| emitter(i as f32 * 10.0, 1.0))
            .collect();
        tree.distant_lights = vec![emitter(0.0, 2.0)];
        assert!(tree.build());
        let root = tree.root.as_ref().unwrap();
        assert!(root.is_inner());
        assert!(!root.light_link.shareable);
        assert_eq!(tree.emitters.len(), 9);
        if let LightTreeNodeKind::Inner(children) = &root.kind {
            assert!(children[1].as_ref().unwrap().is_distant());
        } else { panic!("root not inner"); }
    }
}
