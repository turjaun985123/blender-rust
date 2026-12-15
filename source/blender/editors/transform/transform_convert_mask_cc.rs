//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mask.cc`.
//! Write-only; local stand-ins replace DNA mask/context types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mask.cc";
pub const ORIGINAL_LINES: u32 = 496;
pub const STATUS: &str =
    "written-partial: parent tracking, autokey and notifier effects are stand-ins";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_PROP_EDIT: u32 = 1 << 4;
    pub const T_PROP_CONNECTED: u32 = 1 << 5; pub const T_2D_EDIT: u32 = 1 << 8;
    pub const T_ALT_TRANSFORM: u32 = 1 << 12; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const SELECT: u8 = 1;
pub const MASK_HIDE_VIEW: u32 = 1 << 0;
pub const MASK_HIDE_SELECT: u32 = 1 << 1;
pub const MASK_SPLINE_CYCLIC: u32 = 1 << 0;
pub type Vec2 = [f32; 2];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn mul_v2_m3v2(m: &Mat3, v: Vec2) -> Vec2 {
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2], m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]] }
pub fn invert_m3(m: &Mat3) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= 1e-12 { return IDENTITY3; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Vector, Auto, Align, AlignDoubleSide }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhichHandle { Left, Right, Stick, Knot }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleMode { Stick, Separate }
#[derive(Clone, Debug)]
pub struct BezTriple { pub vec: [Vec2;3], pub f1: u8, pub f2: u8, pub f3: u8,
    pub h1: HandleType, pub h2: HandleType, pub weight: f32 }
impl Default for BezTriple { fn default() -> Self { Self { vec:[[0.0;2];3],
    f1:0, f2:0, f3:0, h1:HandleType::Free, h2:HandleType::Free, weight:1.0 } } }
#[derive(Clone, Debug)]
pub struct MaskSplinePoint { pub bezt: BezTriple, pub handle_mode: HandleMode,
    pub parent_matrix: Mat3 }
impl Default for MaskSplinePoint { fn default() -> Self { Self {
    bezt: BezTriple::default(), handle_mode: HandleMode::Separate,
    parent_matrix: IDENTITY3 } } }
impl MaskSplinePoint {
    pub fn selected_knot(&self) -> bool { self.bezt.f2 & SELECT != 0 }
    pub fn selected_any(&self) -> bool {
        (self.bezt.f1 | self.bezt.f2 | self.bezt.f3) & SELECT != 0 }
    pub fn handle(&self, which: WhichHandle) -> Vec2 { match which {
        WhichHandle::Left => self.bezt.vec[0], WhichHandle::Right => self.bezt.vec[2],
        WhichHandle::Stick | WhichHandle::Knot => self.bezt.vec[1] } }
    pub fn set_handle(&mut self, which: WhichHandle, co: Vec2, _alt: bool) {
        match which { WhichHandle::Left => self.bezt.vec[0] = co,
            WhichHandle::Right => self.bezt.vec[2] = co,
            WhichHandle::Stick | WhichHandle::Knot => {
                let delta = [co[0]-self.bezt.vec[1][0], co[1]-self.bezt.vec[1][1]];
                for v in &mut self.bezt.vec { v[0] += delta[0]; v[1] += delta[1]; } } }
    }
}
#[derive(Clone, Debug, Default)]
pub struct MaskSpline { pub points: Vec<MaskSplinePoint>, pub flag: u32 }
#[derive(Clone, Debug, Default)]
pub struct MaskLayer { pub splines: Vec<MaskSpline>, pub visibility_flag: u32 }
impl MaskLayer { pub fn hidden(&self) -> bool {
    self.visibility_flag & (MASK_HIDE_VIEW | MASK_HIDE_SELECT) != 0 } }
#[derive(Clone, Debug, Default)]
pub struct Mask { pub layers: Vec<MaskLayer> }
#[derive(Clone, Debug)]
pub struct TransDataMasking { pub is_handle: bool, pub handle: Vec2,
    pub orig_handle: Vec2, pub layer: usize, pub spline: usize, pub point: usize,
    pub parent_matrix: Mat3, pub parent_inverse_matrix: Mat3,
    pub orig_handle_type: HandleType, pub which_handle: WhichHandle,
    pub vec_index: Option<usize> }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub ival: Option<f32>, pub custom: TransDataMasking }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>, pub aspect: Vec2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub state: TransState }
impl Default for TransInfo { fn default() -> Self {
    Self { flag:0, state:TransState::Running } } }
fn push_entry(out: &mut Vec<TransData2D>, layer: usize, spline: usize, point_idx: usize,
              point: &MaskSplinePoint, which: WhichHandle, vec_index: Option<usize>,
              asp: Vec2) {
    let parent = point.parent_matrix;
    let raw = match vec_index { Some(i) => point.bezt.vec[i], None => point.handle(which) };
    let mut loc2 = mul_v2_m3v2(&parent, raw);
    loc2[0] *= asp[0]; loc2[1] *= asp[1];
    let mut center2 = mul_v2_m3v2(&parent, point.bezt.vec[1]);
    center2[0] *= asp[0]; center2[1] *= asp[1];
    let orig_handle_type = match which { WhichHandle::Left => point.bezt.h1,
        WhichHandle::Right => point.bezt.h2, _ => point.bezt.h1 };
    out.push(TransData2D { loc:[loc2[0],loc2[1],0.0], iloc:[loc2[0],loc2[1],0.0],
        center:[center2[0],center2[1],0.0],
        flag: if point.selected_any() { TD_SELECTED } else { 0 },
        ival: if vec_index == Some(1) { Some(point.bezt.weight) } else { None },
        custom: TransDataMasking { is_handle: vec_index.is_none(),
            handle: raw, orig_handle: raw, layer, spline, point: point_idx,
            parent_matrix: parent, parent_inverse_matrix: invert_m3(&parent),
            orig_handle_type, which_handle: which, vec_index } });
}
/// Entries for one point: selected knot (or prop edit) takes all three
/// vecs; stick mode takes the single stick handle; otherwise each
/// selected handle, promoting vector/auto handle types as upstream does.
fn point_entries(out: &mut Vec<TransData2D>, mask: &mut Mask, layer: usize,
                 spline: usize, point_idx: usize, prop: bool, asp: Vec2) {
    let point = &mask.layers[layer].splines[spline].points[point_idx];
    if prop || point.selected_knot() {
        let snapshot = point.clone();
        for i in 0..3 {
            let which = [WhichHandle::Left, WhichHandle::Knot, WhichHandle::Right][i];
            push_entry(out, layer, spline, point_idx, &snapshot, which, Some(i), asp);
        }
        return;
    }
    if point.handle_mode == HandleMode::Stick {
        if point.selected_any() {
            let snapshot = point.clone();
            push_entry(out, layer, spline, point_idx, &snapshot,
                       WhichHandle::Stick, None, asp);
        }
        return;
    }
    for (which, sel) in [(WhichHandle::Left, point.bezt.f1 & SELECT != 0),
                         (WhichHandle::Right, point.bezt.f3 & SELECT != 0)] {
        if !sel { continue; }
        let snapshot = mask.layers[layer].splines[spline].points[point_idx].clone();
        push_entry(out, layer, spline, point_idx, &snapshot, which, None, asp);
        let bezt = &mut mask.layers[layer].splines[spline].points[point_idx].bezt;
        match which {
            WhichHandle::Left => match bezt.h1 {
                HandleType::Vector => bezt.h1 = HandleType::Free,
                HandleType::Auto => { bezt.h1 = HandleType::AlignDoubleSide;
                                      bezt.h2 = HandleType::AlignDoubleSide; }
                _ => {} },
            WhichHandle::Right => match bezt.h2 {
                HandleType::Vector => bezt.h2 = HandleType::Free,
                HandleType::Auto => { bezt.h1 = HandleType::AlignDoubleSide;
                                      bezt.h2 = HandleType::AlignDoubleSide; }
                _ => {} },
            _ => {}
        }
    }
}
pub fn create_trans_masking_data(t: &TransInfo, mask: &mut Mask, aspect: Vec2)
    -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let mut any_selected = false;
    for layer in &mask.layers { if layer.hidden() { continue; }
        for spline in &layer.splines { for p in &spline.points {
            if p.selected_any() { any_selected = true; } } } }
    let mut tc = TransDataContainer { data: Vec::new(), aspect };
    if !any_selected { return tc; }
    for li in 0..mask.layers.len() {
        if mask.layers[li].hidden() { continue; }
        for si in 0..mask.layers[li].splines.len() {
            for pi in 0..mask.layers[li].splines[si].points.len() {
                let include = prop
                    || mask.layers[li].splines[si].points[pi].selected_any();
                if include { point_entries(&mut tc.data, mask, li, si, pi, prop, aspect); }
            }
        }
    }
    tc
}
/// Flush: undo aspect and parent transform, then write handle/vec back;
/// handle entries restore their original handle type.
pub fn flush_trans_masking(t: &TransInfo, tc: &TransDataContainer, mask: &mut Mask) {
    let inv = [if tc.aspect[0] != 0.0 { 1.0/tc.aspect[0] } else { 0.0 },
               if tc.aspect[1] != 0.0 { 1.0/tc.aspect[1] } else { 0.0 }];
    for td in &tc.data {
        let local = mul_v2_m3v2(&td.custom.parent_inverse_matrix,
                                 [td.loc[0]*inv[0], td.loc[1]*inv[1]]);
        let Some(point) = mask.layers.get_mut(td.custom.layer)
            .and_then(|l| l.splines.get_mut(td.custom.spline))
            .and_then(|s| s.points.get_mut(td.custom.point)) else { continue };
        if td.custom.is_handle {
            point.set_handle(td.custom.which_handle, local,
                             t.flag & t_flag::T_ALT_TRANSFORM != 0);
            match td.custom.which_handle {
                WhichHandle::Left => point.bezt.h1 = td.custom.orig_handle_type,
                WhichHandle::Right => point.bezt.h2 = td.custom.orig_handle_type,
                _ => {} }
        } else if let Some(i) = td.custom.vec_index {
            point.bezt.vec[i] = local;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskRecalc { Flush, Nothing }
pub fn recalc_data_mask_common(t: &TransInfo, tc: &TransDataContainer,
                               mask: &mut Mask) -> MaskRecalc {
    if tc.data.is_empty() { return MaskRecalc::Nothing; }
    flush_trans_masking(t, tc, mask); MaskRecalc::Flush
}
/// After-transform effects: compositor update and autokey when not canceled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AfterTransEffects { pub compositor_update: bool, pub autokey: bool,
    pub notifier: bool }
pub fn special_aftertrans_update_mask(canceled: bool, compositor_enabled: bool,
                                      autokey_on: bool) -> AfterTransEffects {
    AfterTransEffects { compositor_update: compositor_enabled,
        autokey: autokey_on && !canceled, notifier: true }
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MASK: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransMaskingData", recalc_data: "recalcData_mask_common",
    special_aftertrans_update: Some("special_aftertrans_update__mask") };
#[cfg(test)]
mod tests { use super::*;
    fn mask() -> Mask { let mut p = MaskSplinePoint::default();
        p.bezt.vec = [[-1.0,0.0],[0.0,0.0],[1.0,0.0]]; p.bezt.f2 = SELECT;
        let mut q = MaskSplinePoint::default();
        q.bezt.vec = [[1.0,1.0],[2.0,1.0],[3.0,1.0]]; q.bezt.f1 = SELECT;
        q.bezt.h1 = HandleType::Vector;
        Mask { layers: vec![MaskLayer { visibility_flag:0,
            splines: vec![MaskSpline { flag:0, points: vec![p,q] }] }] } }
    #[test] fn knot_and_handle_entries() {
        let mut m = mask();
        let tc = create_trans_masking_data(&TransInfo::default(), &mut m, [1.0,1.0]);
        assert_eq!(tc.data.len(), 4);
        assert_eq!(tc.data[3].custom.which_handle, WhichHandle::Left);
        // Vector handle promoted to free during creation.
        assert_eq!(m.layers[0].splines[0].points[1].bezt.h1, HandleType::Free); }
    #[test] fn aspect_and_flush_roundtrip() {
        let mut m = mask();
        let mut tc = create_trans_masking_data(&TransInfo::default(), &mut m, [2.0,1.0]);
        assert_eq!(tc.data[2].loc[0], 2.0);
        tc.data[1].loc = [4.0, 3.0, 0.0];
        flush_trans_masking(&TransInfo::default(), &tc, &mut m);
        assert_eq!(m.layers[0].splines[0].points[0].bezt.vec[1], [2.0,3.0]); }
    #[test] fn hidden_layer_skipped_and_no_selection_empty() {
        let mut m = mask(); m.layers[0].visibility_flag = MASK_HIDE_VIEW;
        assert!(create_trans_masking_data(&TransInfo::default(), &mut m,
            [1.0,1.0]).data.is_empty());
        let mut m = mask();
        for p in &mut m.layers[0].splines[0].points {
            p.bezt.f1 = 0; p.bezt.f2 = 0; p.bezt.f3 = 0; }
        assert!(create_trans_masking_data(&TransInfo::default(), &mut m,
            [1.0,1.0]).data.is_empty()); }
    #[test] fn prop_includes_all_points() {
        let mut m = mask();
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_masking_data(&t, &mut m, [1.0,1.0]);
        assert_eq!(tc.data.len(), 6); }
    #[test] fn aftertrans_effects() {
        assert!(special_aftertrans_update_mask(false, true, true).autokey);
        assert!(!special_aftertrans_update_mask(true, true, true).autokey); }
}
