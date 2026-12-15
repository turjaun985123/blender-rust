//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_paintcurve.cc`.
//! Write-only; local stand-ins replace DNA paint-curve types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_paintcurve.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_2D_EDIT: u32 = 1 << 8; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const SELECT: u8 = 1;
pub type Vec2 = [f32; 2];
/// Bezier triple: vec[0] left handle, vec[1] knot, vec[2] right handle;
/// f1/f2/f3 are the matching selection flags.
#[derive(Clone, Debug)]
pub struct BezTriple { pub vec: [Vec2;3], pub f1: u8, pub f2: u8, pub f3: u8,
    pub radius: f32, pub weight: f32 }
impl Default for BezTriple { fn default() -> Self { Self { vec:[[0.0;2];3],
    f1:0, f2:0, f3:0, radius:1.0, weight:1.0 } } }
impl BezTriple {
    pub fn flag(&self, id: usize) -> u8 { [self.f1,self.f2,self.f3][id.min(2)] }
    pub fn is_any_selected(&self) -> bool {
        (self.f1 | self.f2 | self.f3) & SELECT != 0 }
}
#[derive(Clone, Debug, Default)]
pub struct PaintCurvePoint { pub bez: BezTriple }
#[derive(Clone, Debug, Default)]
pub struct PaintCurve { pub points: Vec<PaintCurvePoint> }
#[derive(Clone, Debug)]
pub struct TransDataPaintCurve { pub point_index: usize, pub id: usize }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub custom: TransDataPaintCurve }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D> }
fn convert_handle(point_index: usize, pcp: &PaintCurvePoint, id: usize,
                  out: &mut Vec<TransData2D>) {
    let bezt = &pcp.bez;
    let loc = [bezt.vec[id][0], bezt.vec[id][1], 0.0];
    out.push(TransData2D { loc, iloc: loc,
        center: [bezt.vec[1][0], bezt.vec[1][1], 0.0],
        flag: if bezt.flag(id) & SELECT != 0 { TD_SELECTED } else { 0 },
        custom: TransDataPaintCurve { point_index, id } });
}
fn point_to_trans_data(point_index: usize, pcp: &PaintCurvePoint,
                       out: &mut Vec<TransData2D>) {
    // A selected knot drags both handles with it; otherwise only the
    // individually selected handles participate.
    if pcp.bez.f2 & SELECT != 0 {
        for id in 0..3 { convert_handle(point_index, pcp, id, out); }
    } else {
        if pcp.bez.f1 & SELECT != 0 { convert_handle(point_index, pcp, 0, out); }
        if pcp.bez.f3 & SELECT != 0 { convert_handle(point_index, pcp, 2, out); }
    }
}
/// Count entries a point contributes, mirroring the creation pass.
pub fn paint_curve_point_trans_count(pcp: &PaintCurvePoint) -> usize {
    if pcp.bez.f2 & SELECT != 0 { 3 }
    else { usize::from(pcp.bez.f1 & SELECT != 0)
         + usize::from(pcp.bez.f3 & SELECT != 0) }
}
pub fn create_trans_paint_curve_verts(pc: &PaintCurve) -> TransDataContainer {
    let mut tc = TransDataContainer::default();
    for (i, pcp) in pc.points.iter().enumerate() {
        if pcp.bez.is_any_selected() { point_to_trans_data(i, pcp, &mut tc.data); } }
    tc
}
/// Write transformed 2D locations back into the bezier triples.
pub fn flush_trans_paint_curve(tc: &TransDataContainer, pc: &mut PaintCurve) {
    for td in &tc.data {
        if let Some(pcp) = pc.points.get_mut(td.custom.point_index) {
            pcp.bez.vec[td.custom.id] = [td.loc[0], td.loc[1]]; } }
}
/// Apply a uniform translation to every entry then flush (convenience
/// equivalent of the generic transform step for tests/callers).
pub fn translate_and_flush(tc: &mut TransDataContainer, pc: &mut PaintCurve, delta: Vec2) {
    for td in &mut tc.data {
        if td.flag & TD_SELECTED != 0 {
            td.loc[0] = td.iloc[0] + delta[0];
            td.loc[1] = td.iloc[1] + delta[1];
        } else {
            // Unselected handles of a selected knot follow the knot.
            td.loc[0] = td.iloc[0] + delta[0];
            td.loc[1] = td.iloc[1] + delta[1];
        }
    }
    flush_trans_paint_curve(tc, pc);
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_PAINT_CURVE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransPaintCurveVerts",
    recalc_data: "flushTransPaintCurve", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn pc() -> PaintCurve { PaintCurve { points: vec![
        PaintCurvePoint { bez: BezTriple { vec:[[-1.0,0.0],[0.0,0.0],[1.0,0.0]],
            f2: SELECT, ..Default::default() } },
        PaintCurvePoint { bez: BezTriple { vec:[[1.0,1.0],[2.0,1.0],[3.0,1.0]],
            f1: SELECT, ..Default::default() } },
        PaintCurvePoint { bez: BezTriple { vec:[[4.0,0.0],[5.0,0.0],[6.0,0.0]],
            ..Default::default() } } ] } }
    #[test] fn knot_selection_includes_handles() {
        let tc = create_trans_paint_curve_verts(&pc());
        assert_eq!(tc.data.len(), 4);
        assert_eq!(tc.data[0].custom.id, 0);
        assert_eq!(tc.data[0].flag, 0);
        assert_eq!(tc.data[1].flag, TD_SELECTED);
        assert_eq!(tc.data[3].custom.point_index, 1); }
    #[test] fn count_matches_creation() {
        let p = pc();
        let total: usize = p.points.iter().map(paint_curve_point_trans_count).sum();
        assert_eq!(total, create_trans_paint_curve_verts(&p).data.len()); }
    #[test] fn flush_writes_back() {
        let mut p = pc();
        let mut tc = create_trans_paint_curve_verts(&p);
        translate_and_flush(&mut tc, &mut p, [10.0, 5.0]);
        assert_eq!(p.points[0].bez.vec[1], [10.0,5.0]);
        assert_eq!(p.points[0].bez.vec[0], [9.0,5.0]);
        assert_eq!(p.points[1].bez.vec[0], [11.0,6.0]);
        assert_eq!(p.points[1].bez.vec[1], [2.0,1.0]);
        assert_eq!(p.points[2].bez.vec[1], [5.0,0.0]); }
    #[test] fn empty_when_nothing_selected() {
        let mut p = pc();
        for pt in &mut p.points { pt.bez.f1 = 0; pt.bez.f2 = 0; pt.bez.f3 = 0; }
        assert!(create_trans_paint_curve_verts(&p).data.is_empty()); }
}
