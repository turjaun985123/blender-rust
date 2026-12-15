//! Rust port of `source/blender/editors/pointcloud/intern/undo.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/undo.cc";
pub const ORIGINAL_LINES: u32 = 179;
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

pub const UNDO_IDENTIFIER: &str = "EDIT_POINT_CLOUD";
pub const UNDO_FLAGS: &[&str] = &["UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE",
    "UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED"];
pub const LOG_CHANNEL: &str = "undo.pointcloud";
#[derive(Clone, Debug, PartialEq)]
pub struct StepObject { pub object_id: u64, pub cloud: PointCloud, pub totpoint: usize,
    pub bounds: Option<([f32;3],[f32;3])> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloudUndoStep { pub scene_id: u64, pub objects: Vec<StepObject> }
pub fn bounds_of(pc: &PointCloud) -> Option<([f32;3],[f32;3])> {
    let first = *pc.positions.first()?; let (mut lo, mut hi) = (first, first);
    for p in &pc.positions { for a in 0..3 { lo[a] = lo[a].min(p[a]); hi[a] = hi[a].max(p[a]); } }
    Some((lo, hi)) }
/// Encode: snapshot attribute storage + bounds caches per edit-mode object.
pub fn step_encode(scene_id: u64, objects: &[(u64, PointCloud)]) -> PointCloudUndoStep {
    PointCloudUndoStep { scene_id, objects: objects.iter().map(|(id, pc)| StepObject {
        object_id: *id, totpoint: pc.totpoint(), bounds: bounds_of(pc), cloud: pc.clone() }).collect() } }
/// Decode: restore each object; returns ids whose positions changed (BVH dirty).
pub fn step_decode(step: &PointCloudUndoStep, live: &mut [(u64, PointCloud)]) -> Vec<u64> {
    let mut dirty = Vec::new();
    for obj in &step.objects {
        if let Some((_, pc)) = live.iter_mut().find(|(id, _)| *id == obj.object_id) {
            if pc.positions != obj.cloud.positions { dirty.push(obj.object_id); }
            *pc = obj.cloud.clone();
        } }
    dirty }
pub fn step_free(step: &mut PointCloudUndoStep) { step.objects.clear(); }
/// ID references visited by the undo system: scene first, then objects.
pub fn foreach_id_ref(step: &PointCloudUndoStep) -> Vec<u64> {
    std::iter::once(step.scene_id).chain(step.objects.iter().map(|o| o.object_id)).collect() }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoTypeDef { pub identifier: &'static str, pub poll: &'static str, pub flags: &'static [&'static str] }
pub fn undosys_type_register() -> UndoTypeDef { UndoTypeDef { identifier: UNDO_IDENTIFIER,
    poll: "editable_pointcloud_in_edit_mode_poll", flags: UNDO_FLAGS } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn roundtrip() { let pc = PointCloud { positions: vec![[1.0,2.0,3.0]], ..Default::default() };
        let step = step_encode(7, &[(3, pc.clone())]);
        let mut live = vec![(3, PointCloud::default())];
        assert_eq!(step_decode(&step, &mut live), vec![3]); assert_eq!(live[0].1, pc);
        assert_eq!(foreach_id_ref(&step), vec![7, 3]); } }
