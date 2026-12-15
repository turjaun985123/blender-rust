//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mball.cc`.
//! Write-only; local stand-ins replace DNA/context/depsgraph types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mball.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: depsgraph tagging and snap projection are stand-in effects";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5; }
pub mod td_flag { pub const TD_SELECTED: u32 = 1 << 0; pub const TD_USEQUAT: u32 = 1 << 1;
    pub const TD_SINGLE_SCALE: u32 = 1 << 3; }
pub const SELECT: u32 = 1;
pub const MB_SCALE_RAD: u32 = 1 << 3;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const PSEUDOINVERSE_EPSILON: f32 = 1e-6;
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn pseudoinverse_m3(m: &Mat3, eps: f32) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= eps { return [[0.0;3];3]; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
pub fn quat_to_mat3(q: [f32;4]) -> Mat3 {
    let n = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
    if n <= f32::EPSILON { return IDENTITY3; }
    let (w,x,y,z) = (q[0]/n,q[1]/n,q[2]/n,q[3]/n);
    [[1.0-2.0*(y*y+z*z),2.0*(x*y-z*w),2.0*(x*z+y*w)],
     [2.0*(x*y+z*w),1.0-2.0*(x*x+z*z),2.0*(y*z-x*w)],
     [2.0*(x*z-y*w),2.0*(y*z+x*w),1.0-2.0*(x*x+y*y)]]
}
#[derive(Clone, Debug)]
pub struct MetaElem { pub loc: Vec3, pub quat: [f32;4], pub exp: Vec3,
    pub rad: f32, pub s: f32, pub flag: u32 }
impl Default for MetaElem { fn default() -> Self { Self { loc:[0.0;3],
    quat:[1.0,0.0,0.0,0.0], exp:[1.0;3], rad:1.0, s:1.0, flag:0 } } }
#[derive(Clone, Debug, Default)]
pub struct MetaBall { pub editelems: Vec<MetaElem> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValTarget { Radius, Stiffness }
#[derive(Clone, Debug)]
pub struct TransData { pub elem_index: usize, pub iloc: Vec3, pub center: Vec3,
    pub axismtx: Mat3, pub mtx: Mat3, pub smtx: Mat3, pub flag: u32,
    pub val_target: ValTarget, pub ival: f32, pub iscale: Vec3, pub iquat: [f32;4] }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>, pub object_to_world: Mat3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub state: TransState }
impl Default for TransInfo { fn default() -> Self {
    Self { flag:0, state:TransState::Running } } }
/// Proportional editing includes every element; otherwise selected only.
/// Connected proportional editing with no selection creates nothing, while
/// unconnected proportional editing may be driven by other objects.
pub fn create_trans_mball_verts(t: &TransInfo, mb: &MetaBall, object_to_world: Mat3)
    -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let connected = t.flag & t_flag::T_PROP_CONNECTED != 0;
    let countsel = mb.editelems.iter().filter(|e| e.flag & SELECT != 0).count();
    let gate = if prop && !connected { mb.editelems.len() } else { countsel };
    let mut tc = TransDataContainer { data: Vec::new(), object_to_world };
    if gate == 0 { return tc; }
    let smtx = pseudoinverse_m3(&object_to_world, PSEUDOINVERSE_EPSILON);
    for (idx, ml) in mb.editelems.iter().enumerate() {
        let selected = ml.flag & SELECT != 0;
        if !prop && !selected { continue; }
        let (val_target, ival) = if ml.flag & MB_SCALE_RAD != 0 {
            (ValTarget::Radius, ml.rad) } else { (ValTarget::Stiffness, ml.s) };
        tc.data.push(TransData { elem_index: idx, iloc: ml.loc, center: ml.loc,
            axismtx: quat_to_mat3(ml.quat), mtx: object_to_world, smtx,
            flag: if selected { td_flag::TD_SELECTED | td_flag::TD_USEQUAT
                                | td_flag::TD_SINGLE_SCALE }
                  else { td_flag::TD_USEQUAT },
            val_target, ival, iscale: ml.exp, iquat: ml.quat });
    }
    tc
}
pub fn flush_trans_mball(tc: &TransDataContainer, mb: &mut MetaBall, locs: &[Vec3],
                         vals: &[f32], scales: &[Vec3], quats: &[[f32;4]]) {
    for (i, td) in tc.data.iter().enumerate() {
        if let Some(ml) = mb.editelems.get_mut(td.elem_index) {
            if let Some(l) = locs.get(i) { ml.loc = *l; }
            if let Some(v) = vals.get(i) { match td.val_target {
                ValTarget::Radius => ml.rad = *v, ValTarget::Stiffness => ml.s = *v } }
            if let Some(s) = scales.get(i) { ml.exp = *s; }
            if let Some(q) = quats.get(i) { ml.quat = *q; }
        }
    }
}
pub fn recalc_data_mball(t: &TransInfo, tc: &TransDataContainer,
                         snap_project: &mut dyn FnMut()) -> Option<u32> {
    if t.state != TransState::Cancel { snap_project(); }
    if tc.data.is_empty() { None } else { Some(ID_RECALC_GEOMETRY) }
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_M_BALL: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS, create_trans_data: "createTransMBallVerts",
    recalc_data: "recalcData_mball", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn mb() -> MetaBall { MetaBall { editelems: vec![
        MetaElem { flag: SELECT, loc:[1.0,0.0,0.0], rad:2.0, ..Default::default() },
        MetaElem { loc:[3.0,0.0,0.0], ..Default::default() } ] } }
    #[test] fn selected_only_by_default() {
        let tc = create_trans_mball_verts(&TransInfo::default(), &mb(), IDENTITY3);
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].val_target, ValTarget::Stiffness); }
    #[test] fn prop_edit_includes_all() {
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_mball_verts(&t, &mb(), IDENTITY3);
        assert_eq!(tc.data.len(), 2); assert_eq!(tc.data[1].flag, td_flag::TD_USEQUAT); }
    #[test] fn connected_prop_without_selection_is_empty() {
        let mut m = mb(); m.editelems[0].flag = 0;
        let t = TransInfo { flag: t_flag::T_PROP_EDIT | t_flag::T_PROP_CONNECTED,
                            ..Default::default() };
        assert!(create_trans_mball_verts(&t, &m, IDENTITY3).data.is_empty());
        let t2 = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        assert_eq!(create_trans_mball_verts(&t2, &m, IDENTITY3).data.len(), 2); }
    #[test] fn radius_target_and_flush() {
        let mut m = mb(); m.editelems[0].flag |= MB_SCALE_RAD;
        let tc = create_trans_mball_verts(&TransInfo::default(), &m, IDENTITY3);
        assert_eq!(tc.data[0].ival, 2.0);
        flush_trans_mball(&tc, &mut m, &[[5.0,0.0,0.0]], &[9.0],
                          &[[2.0,2.0,2.0]], &[[1.0,0.0,0.0,0.0]]);
        assert_eq!(m.editelems[0].loc[0], 5.0); assert_eq!(m.editelems[0].rad, 9.0); }
    #[test] fn recalc_cancel_skips_snap() {
        let tc = create_trans_mball_verts(&TransInfo::default(), &mb(), IDENTITY3);
        let mut called = false;
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        assert_eq!(recalc_data_mball(&t, &tc, &mut || called = true),
                   Some(ID_RECALC_GEOMETRY)); assert!(!called); }
}
