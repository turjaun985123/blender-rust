//! Paint-curve undo: snapshot encode/decode of curve points and the
//! undo-system type registration data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_curve_undo.cc";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: global UndoType/UndoStep registration, ID reference remapping";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvePoint { pub vec: [[f32; 2]; 3], pub pressure: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintCurveData { pub name: String, pub points: Vec<CurvePoint> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoCurve { pub points: Vec<CurvePoint> }
pub fn undocurve_from_paintcurve(pc: &PaintCurveData) -> UndoCurve {
    UndoCurve { points: pc.points.clone() }
}
pub fn undocurve_to_paintcurve(uc: &UndoCurve, pc: &mut PaintCurveData) {
    pc.points = uc.points.clone();
}
pub fn undocurve_free_data(uc: &mut UndoCurve) { uc.points.clear(); uc.points.shrink_to_fit(); }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintCurveUndoStep {
    pub name: String, pub curve_id: Option<u64>, pub undo: Option<UndoCurve>,
    pub encoded: bool,
}
pub fn paintcurve_undosys_poll(has_paint_curve: bool) -> bool { has_paint_curve }
pub fn paintcurve_undosys_step_encode_init(step: &mut PaintCurveUndoStep, name: &str, curve_id: Option<u64>) {
    step.name = name.to_string(); step.curve_id = curve_id; step.undo = None; step.encoded = false;
}
pub fn paintcurve_undosys_step_encode(step: &mut PaintCurveUndoStep, pc: Option<&PaintCurveData>) -> bool {
    match pc {
        Some(pc) => { step.undo = Some(undocurve_from_paintcurve(pc)); step.encoded = true; true }
        None => false,
    }
}
pub fn paintcurve_undosys_step_decode(step: &PaintCurveUndoStep, pc: &mut PaintCurveData) -> bool {
    match &step.undo { Some(uc) => { undocurve_to_paintcurve(uc, pc); true } None => false }
}
pub fn paintcurve_undosys_step_free(step: &mut PaintCurveUndoStep) {
    if let Some(uc) = &mut step.undo { undocurve_free_data(uc); }
    step.undo = None; step.encoded = false;
}
/// ID references visited by the foreach-ID-ref callback.
pub fn paintcurve_undosys_foreach_id_ref(step: &PaintCurveUndoStep) -> Vec<u64> {
    step.curve_id.into_iter().collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoTypeDef { pub name: &'static str, pub has_poll: bool, pub has_encode: bool,
    pub has_decode: bool, pub has_free: bool, pub has_foreach_id_ref: bool }
pub fn ed_paintcurve_undosys_type() -> UndoTypeDef {
    UndoTypeDef { name: "Paint Curve", has_poll: true, has_encode: true,
        has_decode: true, has_free: true, has_foreach_id_ref: true }
}
#[derive(Clone, Debug, Default)]
pub struct UndoPushState { pub pending_name: Option<String>, pub pushed: Vec<PaintCurveUndoStep> }
pub fn ed_paintcurve_undo_push_begin(state: &mut UndoPushState, name: &str) {
    state.pending_name = Some(name.to_string());
}
pub fn ed_paintcurve_undo_push_end(state: &mut UndoPushState, pc: &PaintCurveData, curve_id: Option<u64>) -> bool {
    let name = match state.pending_name.take() { Some(n) => n, None => return false };
    let mut step = PaintCurveUndoStep::default();
    paintcurve_undosys_step_encode_init(&mut step, &name, curve_id);
    if !paintcurve_undosys_step_encode(&mut step, Some(pc)) { return false; }
    state.pushed.push(step); true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn encode_decode_round_trip() {
        let pc = PaintCurveData { name: "c".into(), points: vec![CurvePoint { vec: [[0.0,0.0],[1.0,1.0],[2.0,2.0]], pressure: 0.5 }] };
        let mut step = PaintCurveUndoStep::default();
        paintcurve_undosys_step_encode_init(&mut step, "edit", Some(7));
        assert!(paintcurve_undosys_step_encode(&mut step, Some(&pc)));
        let mut restored = PaintCurveData::default();
        assert!(paintcurve_undosys_step_decode(&step, &mut restored));
        assert_eq!(restored.points, pc.points);
        assert_eq!(paintcurve_undosys_foreach_id_ref(&step), vec![7]);
        paintcurve_undosys_step_free(&mut step);
        assert!(!paintcurve_undosys_step_decode(&step, &mut restored));
    }
    #[test] fn push_begin_end() {
        let mut s = UndoPushState::default();
        assert!(!ed_paintcurve_undo_push_end(&mut s, &PaintCurveData::default(), None));
        ed_paintcurve_undo_push_begin(&mut s, "add");
        assert!(ed_paintcurve_undo_push_end(&mut s, &PaintCurveData::default(), Some(1)));
        assert_eq!(s.pushed.len(), 1);
    }
}
