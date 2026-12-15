//! Edit-mode undo for Curves: snapshots geometry per edit object.
//! Scene/object identity is by id; depsgraph tagging is recorded.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_undo.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";

pub const LOG_CHANNEL: &str = "undo.curves";
pub const UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE: u32 = 1 << 0;
pub const UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED: u32 = 1 << 1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub cyclic: Vec<bool>,
}
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StepObject {
    pub object_id: usize,
    pub geometry: CurvesGeometry,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesUndoStep {
    pub name: String,
    pub scene_id: usize,
    pub objects: Vec<StepObject>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagGeometry(usize),
    SetActiveOrWarn(usize),
    NotifyGeomData,
    FlushMemfileUndo,
}
/// step_encode: snapshot every edit-mode curves object in the layer.
pub fn step_encode(
    scene_id: usize, edit_objects: &[(usize, CurvesGeometry)],
) -> Option<(CurvesUndoStep, Vec<Action>)> {
    if edit_objects.is_empty() { return None; }
    let step = CurvesUndoStep {
        name: String::new(),
        scene_id,
        objects: edit_objects.iter()
            .map(|(id, geo)| StepObject { object_id: *id, geometry: geo.clone() })
            .collect(),
    };
    Some((step, vec![Action::FlushMemfileUndo]))
}
/// step_decode: overwrite each object's geometry with the snapshot,
/// tag for recalc, restore the active object, notify.
pub fn step_decode(
    step: &CurvesUndoStep, current: &mut [(usize, CurvesGeometry)],
) -> Vec<Action> {
    let mut actions = Vec::new();
    for saved in &step.objects {
        if let Some((_, geo)) = current.iter_mut().find(|(id, _)| *id == saved.object_id) {
            *geo = saved.geometry.clone();
            actions.push(Action::TagGeometry(saved.object_id));
        }
    }
    if let Some(first) = step.objects.first() {
        actions.push(Action::SetActiveOrWarn(first.object_id));
    }
    actions.push(Action::FlushMemfileUndo);
    actions.push(Action::NotifyGeomData);
    actions
}
/// foreach_ID_ref: scene first, then each edit object.
pub fn foreach_id_ref(step: &CurvesUndoStep) -> Vec<usize> {
    let mut ids = vec![step.scene_id];
    ids.extend(step.objects.iter().map(|o| o.object_id));
    ids
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UndoType {
    pub identifier: &'static str,
    pub poll: &'static str,
    pub flags: u32,
    pub step_size_approx: usize,
}
pub fn undosys_type_register() -> UndoType {
    UndoType {
        identifier: "EDIT_CURVES",
        poll: "editable_curves_in_edit_mode_poll",
        flags: UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE
            | UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED,
        step_size_approx: std::mem::size_of::<CurvesUndoStep>(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geo(x: f32) -> CurvesGeometry {
        CurvesGeometry { offsets: vec![0, 2], positions: vec![[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0]],
                         cyclic: vec![false] }
    }
    #[test]
    fn encode_decode_round_trip() {
        let (step, _) = step_encode(7, &[(1, geo(0.0)), (2, geo(5.0))]).unwrap();
        let mut current = vec![(1, geo(99.0)), (2, geo(99.0))];
        let actions = step_decode(&step, &mut current);
        assert_eq!(current[0].1.positions[0][0], 0.0);
        assert_eq!(current[1].1.positions[0][0], 5.0);
        assert!(actions.contains(&Action::NotifyGeomData));
        assert_eq!(foreach_id_ref(&step), vec![7, 1, 2]);
    }
    #[test]
    fn empty_encode_fails() { assert!(step_encode(1, &[]).is_none()); }
}
