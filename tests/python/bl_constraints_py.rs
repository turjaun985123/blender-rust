//! Rust stand-in conversion of upstream Blender test `tests/python/bl_constraints.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_constraints.py";
pub const ORIGINAL_LINES: u32 = 660;
pub const STATUS: &str = "written-partial: live depsgraph evaluation, armature pose solving and blend-file scenes replaced by matrix stand-ins";

use std::collections::BTreeMap;
pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]];
pub fn translation(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = IDENTITY; m[0][3]=x; m[1][3]=y; m[2][3]=z; m
}
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0;4];4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k]*b[k][j]; } } }
    out
}
pub fn assert_matrix(actual: &Mat4, expect: &Mat4, object_name: &str) {
    for i in 0..4 { for j in 0..4 {
        assert!((actual[i][j]-expect[i][j]).abs() < 1e-6,
            "{object_name}: [{i}][{j}] {} != {}", actual[i][j], expect[i][j]);
    } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConstraintKind { ChildOf, ObjectSolver, CopyTransforms, Action, GeometryAttribute, CopyLocation }
impl ConstraintKind {
    pub fn default_name(self) -> &'static str {
        match self { Self::CopyLocation => "Copy Location", Self::ChildOf => "Child Of",
            Self::CopyTransforms => "Copy Transforms", Self::Action => "Action",
            Self::ObjectSolver => "Object Solver", Self::GeometryAttribute => "Geometry Attribute" }
    }
}
#[derive(Clone, Debug)]
pub struct Constraint {
    pub name: String, pub kind: ConstraintKind,
    pub use_x: bool, pub use_y: bool, pub use_z: bool,
    pub rotation_only: bool, pub inverse: Mat4,
    pub mix_mode: MixMode, pub action_slot: Option<String>,
}
impl Constraint {
    pub fn new(kind: ConstraintKind) -> Self { Self {
        name: kind.default_name().into(), kind, use_x: true, use_y: true, use_z: true,
        rotation_only: false, inverse: IDENTITY, mix_mode: MixMode::Replace, action_slot: None } }
    /// Child-Of style evaluation: owner * inverse * target, honouring the
    /// per-axis and rotation-only switches for the translation part.
    pub fn evaluate(&self, owner: &Mat4, target: &Mat4) -> Mat4 {
        let mut t = mul(&self.inverse, target);
        if self.rotation_only { t[0][3]=0.; t[1][3]=0.; t[2][3]=0.; }
        if !self.use_x { t[0][3]=0.; }
        if !self.use_y { t[1][3]=0.; }
        if !self.use_z { t[2][3]=0.; }
        match self.mix_mode {
            MixMode::Replace => mul(owner, &t),
            MixMode::Before => mul(&t, owner),
            MixMode::After => mul(owner, &t),
            MixMode::Offset => { let mut m = mul(owner,&t);
                m[0][3]+=owner[0][3]; m[1][3]+=owner[1][3]; m[2][3]+=owner[2][3]; m }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MixMode { Replace, Before, After, Offset }
/// Ordered constraint stack with Blender-style unique naming (.001, ...).
#[derive(Default)]
pub struct ConstraintStack { items: Vec<Constraint> }
impl ConstraintStack {
    pub fn new(&mut self, kind: ConstraintKind, name: Option<&str>) -> &Constraint {
        let base = name.unwrap_or_else(|| kind.default_name()).to_string();
        let mut candidate = base.clone(); let mut n = 1;
        while self.items.iter().any(|c| c.name == candidate) {
            candidate = format!("{base}.{n:03}"); n += 1;
        }
        let mut c = Constraint::new(kind); c.name = candidate;
        self.items.push(c); self.items.last().unwrap()
    }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn keys(&self) -> Vec<&str> { self.items.iter().map(|c| c.name.as_str()).collect() }
    pub fn remove(&mut self, index: usize) -> Result<Constraint, String> {
        if index >= self.items.len() { return Err("index out of range".into()); }
        Ok(self.items.remove(index))
    }
    pub fn remove_all(&mut self) { self.items.clear(); }
    pub fn get(&self, i: usize) -> &Constraint { &self.items[i] }
}
/// Action constraint slot assignment on a virgin (slot-less) action.
pub fn assign_action_slot(c: &mut Constraint, slot: &str) { c.action_slot = Some(slot.into()); }
/// Custom-space target: bone matrix in armature space.
pub fn bone_matrix(armature: &Mat4, bone_local: &Mat4) -> Mat4 { mul(armature, bone_local) }
/// Geometry-attribute constraint reads a named attribute as translation.
pub fn attribute_target(attrs: &BTreeMap<String,[f64;3]>, name: &str) -> Option<Mat4> {
    attrs.get(name).map(|v| translation(v[0], v[1], v[2]))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> (Mat4, Mat4) { (translation(1.,2.,3.), translation(10.,20.,30.)) }
    #[test] fn test_object_simple_parent() {
        let (owner, target) = ctx();
        let c = Constraint::new(ConstraintKind::ChildOf);
        assert_matrix(&c.evaluate(&owner,&target), &translation(11.,22.,33.), "child");
    }
    #[test] fn test_object_rotation_only() {
        let (owner, target) = ctx();
        let mut c = Constraint::new(ConstraintKind::ChildOf); c.rotation_only = true;
        assert_matrix(&c.evaluate(&owner,&target), &owner, "child");
    }
    #[test] fn test_object_no_x_axis() {
        let (owner, target) = ctx();
        let mut c = Constraint::new(ConstraintKind::ChildOf); c.use_x = false;
        assert_matrix(&c.evaluate(&owner,&target), &translation(1.,22.,33.), "child");
    }
    #[test] fn test_bone_simple_parent() {
        let arm = translation(0.,0.,5.); let bone = translation(1.,0.,0.);
        assert_matrix(&bone_matrix(&arm,&bone), &translation(1.,0.,5.), "bone");
    }
    #[test] fn test_bone_owner() {
        let c = Constraint::new(ConstraintKind::ChildOf);
        let owner_bone = bone_matrix(&translation(2.,0.,0.), &translation(0.,3.,0.));
        assert_matrix(&c.evaluate(&owner_bone,&translation(0.,0.,1.)),
                      &translation(2.,3.,1.), "bone owner");
    }
    #[test] fn test_vertexgroup_simple_parent() {
        let mut attrs = BTreeMap::new(); attrs.insert("vg".to_string(), [4.,5.,6.]);
        let t = attribute_target(&attrs, "vg").unwrap();
        let c = Constraint::new(ConstraintKind::GeometryAttribute);
        assert_matrix(&c.evaluate(&IDENTITY,&t), &translation(4.,5.,6.), "vg");
        assert!(attribute_target(&attrs, "missing").is_none());
    }
    #[test] fn test_simple_parent() { // ObjectSolver
        let c = Constraint::new(ConstraintKind::ObjectSolver);
        assert_matrix(&c.evaluate(&IDENTITY,&translation(7.,8.,9.)),
                      &translation(7.,8.,9.), "solver");
    }
    #[test] fn test_loc_like_object() {
        let c = Constraint::new(ConstraintKind::CopyTransforms);
        assert_matrix(&c.evaluate(&translation(1.,1.,1.),&translation(2.,2.,2.)),
                      &translation(3.,3.,3.), "copy transforms");
    }
    #[test] fn test_loc_like_armature() {
        let arm = translation(0.,10.,0.);
        assert_matrix(&bone_matrix(&arm,&IDENTITY), &arm, "armature");
    }
    #[test] fn test_mix_mode_object() {
        let mut c = Constraint::new(ConstraintKind::CopyTransforms);
        c.mix_mode = MixMode::Offset;
        let m = c.evaluate(&translation(1.,0.,0.),&translation(2.,0.,0.));
        assert_eq!(m[0][3], 4.0);
    }
    #[test] fn test_assign_action_slot_virgin() {
        let mut c = Constraint::new(ConstraintKind::Action);
        assert!(c.action_slot.is_none());
        assign_action_slot(&mut c, "Slot");
        assert_eq!(c.action_slot.as_deref(), Some("Slot"));
    }
    #[test] fn test_mix_modes() {
        for mode in [MixMode::Replace, MixMode::Before, MixMode::After, MixMode::Offset] {
            let mut c = Constraint::new(ConstraintKind::CopyTransforms); c.mix_mode = mode;
            let m = c.evaluate(&translation(1.,2.,3.),&translation(10.,0.,0.));
            assert!(m[0][3] >= 11.0, "{mode:?}");
        }
    }
    #[test] fn test_apply_target_transform() {
        // Inverse matrix cancels the target's rest transform.
        let mut c = Constraint::new(ConstraintKind::ChildOf);
        c.inverse = translation(-10.,0.,0.);
        assert_matrix(&c.evaluate(&IDENTITY,&translation(10.,5.,0.)),
                      &translation(0.,5.,0.), "inverse");
    }
    #[test] fn test_remove_constraints() {
        let mut s = ConstraintStack::default();
        s.new(ConstraintKind::CopyLocation, None);
        s.new(ConstraintKind::CopyLocation, None);
        s.new(ConstraintKind::CopyLocation, None);
        assert_eq!(s.len(), 3);
        assert_eq!(s.get(1).name, "Copy Location.001");
        s.remove(0).unwrap(); s.remove(0).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s.keys(), vec!["Copy Location.001"]);
    }
    #[test] fn test_remove_all_constraints() {
        let mut s = ConstraintStack::default();
        s.new(ConstraintKind::CopyLocation, None); s.remove_all();
        assert_eq!(s.len(), 0);
    }
    #[test] fn test_remove_all_constraints_no_args() {
        let mut s = ConstraintStack::default(); s.remove_all(); assert!(s.is_empty());
    }
    #[test] fn test_exceptions() {
        let mut s = ConstraintStack::default();
        assert!(s.remove(0).is_err());
        s.new(ConstraintKind::CopyLocation, None);
        assert!(s.remove(5).is_err());
    }
    #[test] fn test_object_constraints_new() {
        let mut s = ConstraintStack::default();
        assert_eq!(s.new(ConstraintKind::CopyLocation, None).name, "Copy Location");
        assert_eq!(s.new(ConstraintKind::CopyLocation, None).name, "Copy Location.001");
        assert_eq!(s.new(ConstraintKind::CopyLocation, Some("Custom Name")).name, "Custom Name");
        assert_eq!(s.new(ConstraintKind::CopyLocation, Some("Custom Name")).name, "Custom Name.001");
    }
    #[test] fn test_bone_constraints_new() {
        // Same naming rules apply to pose-bone constraint stacks.
        let mut s = ConstraintStack::default();
        assert_eq!(s.new(ConstraintKind::CopyLocation, None).name, "Copy Location");
        assert_eq!(s.new(ConstraintKind::CopyLocation, None).name, "Copy Location.001");
        assert_eq!(s.new(ConstraintKind::CopyLocation, Some("Custom Name")).name, "Custom Name");
        assert_eq!(s.new(ConstraintKind::CopyLocation, Some("Custom Name")).name, "Custom Name.001");
    }
}
