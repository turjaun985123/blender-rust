//! Paint curve operators: point selection/add/delete/slide/draw/cursor over
//! a Bezier-point stand-in, with the upstream operator table.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_curve.cc";
pub const ORIGINAL_LINES: u32 = 766;
pub const STATUS: &str = "written-partial: DNA PaintCurve/Brush storage, RNA properties, undo push, region redraw";
pub const PAINT_CURVE_SELECT_THRESHOLD: f32 = 40.0;
pub const SEL_F1: u8 = 1 << 0;
pub const SEL_F2: u8 = 1 << 1;
pub const SEL_F3: u8 = 1 << 2;
pub const DELETE_TAG: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintCurvePoint {
    /// Handle-left, center, handle-right coordinates (bezier triple).
    pub vec: [[f32; 2]; 3], pub pressure: f32, pub selected: u8, pub tag: u8,
}
impl PaintCurvePoint {
    pub fn new(co: [f32; 2]) -> Self { Self { vec: [co, co, co], pressure: 1.0, selected: SEL_F2, tag: 0 } }
    pub fn is_selected(&self) -> bool { self.selected != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintCurve { pub name: String, pub points: Vec<PaintCurvePoint> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "PAINTCURVE_OT_new", name: "Add New Paint Curve", description: "Add new paint curve", register: true, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_add_point", name: "Add New Paint Curve Point", description: "Add New Paint Curve Point", register: true, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_delete_point", name: "Remove Paint Curve Point", description: "Remove Paint Curve Point", register: false, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_select", name: "Select Paint Curve Point", description: "Select a paint curve point", register: true, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_slide", name: "Slide Paint Curve Point", description: "Select and slide paint curve point", register: false, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_draw", name: "Draw Curve", description: "Draw curve", register: false, undo: true },
    OperatorDef { idname: "PAINTCURVE_OT_cursor", name: "Place Cursor", description: "Place cursor", register: false, undo: false },
];
pub fn paint_curve_poll(has_paint_curve_space: bool, has_brush: bool) -> bool {
    has_paint_curve_space && has_brush
}
fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 { let d = [a[0]-b[0], a[1]-b[1]]; d[0]*d[0] + d[1]*d[1] }
/// Closest point/handle within the select threshold: (point, side 0..3, dist).
pub fn paintcurve_point_get_closest(curve: &PaintCurve, co: [f32; 2]) -> Option<(usize, usize, f32)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for (i, p) in curve.points.iter().enumerate() {
        for side in 0..3 {
            let d = dist2(p.vec[side], co).sqrt();
            if d <= PAINT_CURVE_SELECT_THRESHOLD && best.map_or(true, |b| d < b.2) {
                best = Some((i, side, d));
            }
        }
    }
    best
}
pub fn paintcurve_point_co_index(sel: u8) -> Option<usize> {
    match sel { SEL_F1 => Some(0), SEL_F2 => Some(1), SEL_F3 => Some(2), _ => None }
}
pub fn paintcurve_point_side_index(p: &PaintCurvePoint, co: [f32; 2]) -> usize {
    let mut best = 1; let mut bd = f32::MAX;
    for side in 0..3 { let d = dist2(p.vec[side], co); if d < bd { bd = d; best = side; } }
    best
}
pub fn paintcurve_for_brush_add(curves: &mut Vec<PaintCurve>, name: &str) -> usize {
    curves.push(PaintCurve { name: name.to_string(), points: Vec::new() });
    curves.len() - 1
}
pub fn paintcurve_new_exec(curves: &mut Vec<PaintCurve>, name: &str) -> OpStatus {
    paintcurve_for_brush_add(curves, name); OpStatus::Finished
}
pub fn paintcurve_point_add(curve: &mut PaintCurve, loc: [f32; 2]) {
    for p in &mut curve.points { p.selected = 0; }
    curve.points.push(PaintCurvePoint::new(loc));
}
pub fn paintcurve_add_point_exec(curve: &mut PaintCurve, loc: [f32; 2]) -> OpStatus {
    paintcurve_point_add(curve, loc); OpStatus::Finished
}
pub fn paintcurve_delete_point_exec(curve: &mut PaintCurve) -> OpStatus {
    for p in &mut curve.points { if p.is_selected() { p.tag = DELETE_TAG; } }
    let before = curve.points.len();
    curve.points.retain(|p| p.tag != DELETE_TAG);
    if curve.points.len() == before { OpStatus::Cancelled } else { OpStatus::Finished }
}
pub fn paintcurve_point_select(curve: &mut PaintCurve, co: [f32; 2], extend: bool) -> bool {
    match paintcurve_point_get_closest(curve, co) {
        Some((i, side, _)) => {
            if !extend { for p in &mut curve.points { p.selected = 0; } }
            curve.points[i].selected = [SEL_F1, SEL_F2, SEL_F3][side]; true
        }
        None => false,
    }
}
pub fn paintcurve_select_point_exec(curve: &mut PaintCurve, co: [f32; 2], extend: bool) -> OpStatus {
    if paintcurve_point_select(curve, co, extend) { OpStatus::Finished } else { OpStatus::Cancelled }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PointSlideData { pub index: Option<usize>, pub side: usize, pub start: [f32; 2] }
pub fn paintcurve_slide_invoke(curve: &mut PaintCurve, co: [f32; 2]) -> (OpStatus, PointSlideData) {
    match paintcurve_point_get_closest(curve, co) {
        Some((i, side, _)) => {
            paintcurve_point_select(curve, co, false);
            (OpStatus::RunningModal, PointSlideData { index: Some(i), side, start: co })
        }
        None => (OpStatus::Cancelled, PointSlideData::default()),
    }
}
pub fn paintcurve_slide_modal(curve: &mut PaintCurve, data: &PointSlideData, co: [f32; 2], confirm: bool) -> OpStatus {
    if let Some(i) = data.index {
        if let Some(p) = curve.points.get_mut(i) {
            let delta = [co[0] - data.start[0], co[1] - data.start[1]];
            if data.side == 1 { for v in &mut p.vec { v[0] += delta[0]; v[1] += delta[1]; } }
            else { p.vec[data.side] = co; }
        }
    }
    if confirm { OpStatus::Finished } else { OpStatus::RunningModal }
}
pub fn paintcurve_draw_exec(curve: &PaintCurve) -> OpStatus {
    if curve.points.len() >= 2 { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn paintcurve_cursor_invoke(cursor: &mut [f32; 2], co: [f32; 2]) -> OpStatus {
    *cursor = co; OpStatus::Finished
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_select_slide_delete() {
        let mut c = PaintCurve::default();
        paintcurve_add_point_exec(&mut c, [0.0, 0.0]);
        paintcurve_add_point_exec(&mut c, [100.0, 0.0]);
        assert_eq!(c.points.len(), 2);
        assert!(paintcurve_point_select(&mut c, [2.0, 0.0], false));
        let (st, data) = paintcurve_slide_invoke(&mut c, [0.0, 0.0]);
        assert_eq!(st, OpStatus::RunningModal);
        paintcurve_slide_modal(&mut c, &data, [10.0, 5.0], true);
        assert_eq!(c.points[0].vec[1], [10.0, 5.0]);
        assert_eq!(paintcurve_delete_point_exec(&mut c), OpStatus::Finished);
        assert_eq!(c.points.len(), 1);
    }
    #[test] fn threshold_and_table() {
        let mut c = PaintCurve::default(); paintcurve_point_add(&mut c, [0.0, 0.0]);
        assert!(paintcurve_point_get_closest(&c, [41.0, 0.0]).is_none());
        assert_eq!(OPERATORS.len(), 7);
        assert_eq!(paintcurve_point_co_index(SEL_F3), Some(2));
    }
}
