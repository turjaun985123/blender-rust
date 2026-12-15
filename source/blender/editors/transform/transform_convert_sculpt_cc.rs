//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_sculpt.cc`.
//! Write-only; sculpt session calls are stand-in effects.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_sculpt.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str =
    "written-partial: sculpt session init/update/end and reports are stand-in effects";
pub const TD_SELECTED: u32 = 1 << 0;
pub const ROT_MODE_QUAT: i32 = 6;
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub const IDENTITY4: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                             [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn invert_m3(m: &Mat3) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= 1e-12 { return [[0.0;3];3]; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
pub fn normalize_m3(m: &Mat3) -> Mat3 {
    let mut out = *m;
    for col in 0..3 {
        let len = (m[0][col]*m[0][col]+m[1][col]*m[1][col]+m[2][col]*m[2][col]).sqrt();
        if len > f32::EPSILON { for row in 0..3 { out[row][col] = m[row][col]/len; } }
    } out
}
pub fn mul_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2]+m[0][3],
     m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2]+m[1][3],
     m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]+m[2][3]]
}
pub fn mat3_of_mat4(m: &Mat4) -> Mat3 {
    [[m[0][0],m[0][1],m[0][2]],[m[1][0],m[1][1],m[1][2]],[m[2][0],m[2][1],m[2][2]]] }
#[derive(Clone, Debug)]
pub struct SculptSession { pub pivot_pos: Vec3, pub pivot_rot: [f32;4],
    pub pivot_scale: Vec3, pub init_pivot_scale: Vec3 }
impl Default for SculptSession { fn default() -> Self { Self { pivot_pos:[0.0;3],
    pivot_rot:[1.0,0.0,0.0,0.0], pivot_scale:[1.0;3], init_pivot_scale:[1.0;3] } } }
#[derive(Clone, Debug)]
pub struct Object { pub object_to_world: Mat4, pub sculpt: SculptSession }
impl Default for Object { fn default() -> Self {
    Self { object_to_world: IDENTITY4, sculpt: SculptSession::default() } } }
#[derive(Clone, Debug)]
pub struct TransData { pub flag: u32, pub center: Vec3, pub iloc: Vec3,
    pub mtx: Mat3, pub smtx: Mat3, pub axismtx: Mat3 }
#[derive(Clone, Debug)]
pub struct TransDataExtension { pub iquat: [f32;4], pub obmat: Mat4,
    pub l_smtx: Mat3, pub r_mtx: Mat3, pub r_smtx: Mat3,
    pub iscale: Vec3, pub rot_order: i32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>,
    pub data_ext: Vec<TransDataExtension>, pub is_active: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Dummy, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SculptError { LinkedScene, LockedShapeKey }
impl SculptError { pub fn report(self) -> &'static str { match self {
    SculptError::LinkedScene => "Cannot create transform on linked data",
    SculptError::LockedShapeKey => "Shape key is locked" } } }
/// Create the single pivot transform element. Fails on linked scene data
/// or (outside dummy mode) a locked shape key. Pivot scale resets to one
/// and the session transform is initialised via the stand-in callback.
pub fn create_trans_sculpt(scene_editable: bool, mode: TransMode, shape_key_ok: bool,
                           ob: &mut Object, init_transform: &mut dyn FnMut())
    -> Result<TransDataContainer, SculptError> {
    if !scene_editable { return Err(SculptError::LinkedScene); }
    if mode != TransMode::Dummy && !shape_key_ok {
        return Err(SculptError::LockedShapeKey); }
    let obmat3 = mat3_of_mat4(&ob.object_to_world);
    let obmat_inv = invert_m3(&obmat3);
    let center = mul_m4_v3(&ob.object_to_world, ob.sculpt.pivot_pos);
    let iloc = ob.sculpt.pivot_pos;
    let iquat = ob.sculpt.pivot_rot;
    ob.sculpt.pivot_scale = [1.0,1.0,1.0];
    ob.sculpt.init_pivot_scale = ob.sculpt.pivot_scale;
    let tc = TransDataContainer { is_active: true,
        data: vec![TransData { flag: TD_SELECTED, center, iloc, mtx: obmat3,
            smtx: obmat_inv, axismtx: normalize_m3(&obmat3) }],
        data_ext: vec![TransDataExtension { iquat, obmat: ob.object_to_world,
            l_smtx: obmat_inv, r_mtx: obmat3, r_smtx: obmat_inv,
            iscale: [1.0,1.0,1.0], rot_order: ROT_MODE_QUAT }] };
    init_transform();
    Ok(tc)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SculptRecalc { CancelModal, UpdateModal }
pub fn recalc_data_sculpt(state: TransState) -> SculptRecalc {
    if state == TransState::Cancel { SculptRecalc::CancelModal }
    else { SculptRecalc::UpdateModal }
}
/// After-transform: end the session transform unless the scene was linked
/// (in which case init never ran).
pub fn special_aftertrans_update_sculpt(scene_editable: bool,
                                        end_transform: &mut dyn FnMut()) -> bool {
    if !scene_editable { return false; }
    end_transform(); true
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_SCULPT: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: 0, create_trans_data: "createTransSculpt", recalc_data: "recalcData_sculpt",
    special_aftertrans_update: Some("special_aftertrans_update__sculpt") };
#[cfg(test)]
mod tests { use super::*;
    #[test] fn creates_pivot_element() {
        let mut ob = Object::default();
        ob.sculpt.pivot_pos = [1.0,2.0,3.0];
        ob.sculpt.pivot_scale = [2.0,2.0,2.0];
        let mut inited = false;
        let tc = create_trans_sculpt(true, TransMode::Other, true, &mut ob,
                                     &mut || inited = true).unwrap();
        assert!(inited && tc.is_active);
        assert_eq!(tc.data[0].center, [1.0,2.0,3.0]);
        assert_eq!(ob.sculpt.pivot_scale, [1.0;3]);
        assert_eq!(tc.data_ext[0].rot_order, ROT_MODE_QUAT); }
    #[test] fn center_is_world_space() {
        let mut ob = Object::default();
        ob.object_to_world[0][3] = 10.0;
        let tc = create_trans_sculpt(true, TransMode::Other, true, &mut ob,
                                     &mut || {}).unwrap();
        assert_eq!(tc.data[0].center[0], 10.0);
        assert_eq!(tc.data[0].iloc[0], 0.0); }
    #[test] fn linked_and_locked_rejected_dummy_bypasses_lock() {
        let mut ob = Object::default();
        assert_eq!(create_trans_sculpt(false, TransMode::Other, true, &mut ob,
            &mut || {}).unwrap_err(), SculptError::LinkedScene);
        assert_eq!(create_trans_sculpt(true, TransMode::Other, false, &mut ob,
            &mut || {}).unwrap_err(), SculptError::LockedShapeKey);
        assert!(create_trans_sculpt(true, TransMode::Dummy, false, &mut ob,
            &mut || {}).is_ok()); }
    #[test] fn recalc_and_aftertrans() {
        assert_eq!(recalc_data_sculpt(TransState::Cancel), SculptRecalc::CancelModal);
        assert_eq!(recalc_data_sculpt(TransState::Running), SculptRecalc::UpdateModal);
        let mut ended = false;
        assert!(!special_aftertrans_update_sculpt(false, &mut || ended = true));
        assert!(!ended);
        assert!(special_aftertrans_update_sculpt(true, &mut || ended = true));
        assert!(ended); }
}
