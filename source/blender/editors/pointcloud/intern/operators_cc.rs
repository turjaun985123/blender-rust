//! Rust port of `source/blender/editors/pointcloud/intern/operators.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/operators.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    /// `.selection` attribute; `None` means everything selected.
    pub selection: Option<Vec<bool>>,
    pub radius: Vec<f32>,
    pub name: String,
}
impl PointCloud {
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn selected_mask(&self) -> Vec<usize> {
        match &self.selection { None => (0..self.totpoint()).collect(),
            Some(s) => s.iter().enumerate().filter(|(_, &v)| v).map(|(i, _)| i).collect() } }
    fn gather(&self, mask: &[usize]) -> PointCloud {
        PointCloud { positions: mask.iter().map(|&i| self.positions[i]).collect(),
            selection: self.selection.as_ref().map(|s| mask.iter().map(|&i| s[i]).collect()),
            radius: if self.radius.len() == self.totpoint() { mask.iter().map(|&i| self.radius[i]).collect() } else { Vec::new() },
            name: self.name.clone() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static [&'static str] }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "POINTCLOUD_OT_select_all", name: "(De)select All",
        description: "(De)select all points", poll: "editable_pointcloud_poll",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] },
    OperatorDef { idname: "POINTCLOUD_OT_select_random", name: "Select Random",
        description: "Randomize existing selection or create new random selection",
        poll: "editable_pointcloud_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] },
    OperatorDef { idname: "POINTCLOUD_OT_delete", name: "Delete",
        description: "Remove selected points", poll: "editable_pointcloud_in_edit_mode_poll",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] },
];
/// Registration order in `operatortypes_pointcloud` (incl. other files' ops).
pub const REGISTRATION_ORDER: &[&str] = &["POINTCLOUD_OT_attribute_set", "POINTCLOUD_OT_delete",
    "POINTCLOUD_OT_duplicate", "POINTCLOUD_OT_select_all", "POINTCLOUD_OT_select_random",
    "POINTCLOUD_OT_separate"];
pub const MACRO_DUPLICATE_MOVE: (&str, &str, &[(&str, bool)]) = ("POINTCLOUD_OT_duplicate_move",
    "TRANSFORM_OT_translate", &[("use_proportional_edit", false), ("mirror", false)]);
pub const KEYMAP: (&str, &str, &str, &str) = ("Point Cloud", "SPACE_EMPTY", "RGN_TYPE_WINDOW",
    "editable_pointcloud_in_edit_mode_poll");
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectAction { Select, Deselect, Invert }
#[derive(Clone, Debug)]
pub struct ObjectRef { pub editable: bool, pub is_pointcloud: bool, pub edit_mode: bool, pub cloud_id: u64 }
pub fn object_has_editable_pointcloud(o: &ObjectRef) -> bool { o.editable && o.is_pointcloud }
pub fn editable_pointcloud_poll(objects: &[ObjectRef]) -> bool {
    objects.iter().any(object_has_editable_pointcloud) }
pub fn editable_pointcloud_in_edit_mode_poll(objects: &[ObjectRef]) -> bool {
    objects.iter().any(|o| object_has_editable_pointcloud(o) && o.edit_mode) }
/// Unique cloud ids among editable point-cloud objects, order preserved.
pub fn get_unique_editable_pointclouds(objects: &[ObjectRef]) -> Vec<u64> {
    let mut out = Vec::new();
    for o in objects.iter().filter(|o| object_has_editable_pointcloud(o)) {
        if !out.contains(&o.cloud_id) { out.push(o.cloud_id); } }
    out }
pub fn select_all_exec(clouds: &mut [PointCloud], action: SelectAction) -> &'static str {
    for pc in clouds { match action {
        SelectAction::Select => pc.selection = None,
        SelectAction::Deselect => pc.selection = Some(vec![false; pc.totpoint()]),
        SelectAction::Invert => { let cur = pc.selected_mask();
            pc.selection = Some((0..pc.totpoint()).map(|i| !cur.contains(&i)).collect()); } } }
    "OPERATOR_FINISHED" }
/// Deterministic xorshift RNG seeded like the operator's `seed` property.
pub struct Rng(u64);
impl Rng { pub fn new(seed: i32) -> Self { Rng((seed as i64 as u64) ^ 0x9E37_79B9_7F4A_7C15 | 1) }
    pub fn next_f32(&mut self) -> f32 { let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32 } }
pub fn select_random_exec(clouds: &mut [PointCloud], seed: i32, probability: f32) -> &'static str {
    let p = probability.clamp(0.0, 1.0); let mut rng = Rng::new(seed);
    for pc in clouds {
        pc.selection = Some((0..pc.totpoint()).map(|_| rng.next_f32() < p).collect()); }
    "OPERATOR_FINISHED" }
pub fn delete_exec(clouds: &mut [PointCloud]) -> &'static str {
    for pc in clouds { let keep: Vec<usize> = (0..pc.totpoint())
            .filter(|i| !pc.selected_mask().contains(i)).collect();
        if keep.len() != pc.totpoint() { *pc = pc.gather(&keep); } }
    "OPERATOR_FINISHED" }
#[cfg(test)] mod tests { use super::*;
    #[test] fn random_deterministic() { let mk = || vec![PointCloud{positions:vec![[0.0;3];8],..Default::default()}];
        let (mut a, mut b) = (mk(), mk());
        select_random_exec(&mut a, 42, 0.5); select_random_exec(&mut b, 42, 0.5);
        assert_eq!(a[0].selection, b[0].selection); } }
