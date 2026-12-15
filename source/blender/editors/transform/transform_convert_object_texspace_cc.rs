//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_object_texspace.cc`.
//! Write-only; local stand-ins replace DNA/context/depsgraph types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_object_texspace.cc";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: reports and depsgraph tagging are stand-in effects";
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_SKIP: u32 = 1 << 7;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const PSEUDOINVERSE_EPSILON: f32 = 1e-6;
pub const OB_TEXSPACE: u32 = 1 << 0;
pub const ME_TEXSPACE_FLAG_AUTO: u8 = 1 << 0;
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
pub fn normalize_m3(m: &Mat3) -> Mat3 {
    let mut out = *m;
    for col in 0..3 {
        let len = (m[0][col]*m[0][col]+m[1][col]*m[1][col]+m[2][col]*m[2][col]).sqrt();
        if len > f32::EPSILON { for row in 0..3 { out[row][col] = m[row][col]/len; } }
    } out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType { Mesh, CurveLegacy, MetaBall, Other }
impl IdType { pub fn supports_texspace(self) -> bool {
    matches!(self, IdType::Mesh | IdType::CurveLegacy | IdType::MetaBall) } }
#[derive(Clone, Debug)]
pub struct Object { pub data_type: Option<IdType>, pub linked_data: bool,
    pub object_to_world: Mat3, pub dtx: u32, pub texspace_flag: u8,
    pub texspace_loc: Vec3, pub texspace_size: Vec3, pub has_texspace: bool }
impl Default for Object { fn default() -> Self { Self { data_type: Some(IdType::Mesh),
    linked_data:false, object_to_world: IDENTITY3, dtx:0,
    texspace_flag: ME_TEXSPACE_FLAG_AUTO, texspace_loc:[0.0;3],
    texspace_size:[1.0;3], has_texspace:true } } }
#[derive(Clone, Debug)]
pub struct TransData { pub flag: u32, pub mtx: Mat3, pub axismtx: Mat3, pub smtx: Mat3,
    pub iloc: Vec3, pub center: Vec3, pub iscale: Vec3 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TexspaceError { NoActiveObject, UnsupportedType, LinkedData }
impl TexspaceError { pub fn report(self) -> &'static str { match self {
    TexspaceError::NoActiveObject => "",
    TexspaceError::UnsupportedType => "Unsupported object type for texture space transform",
    TexspaceError::LinkedData => "Cannot create transform on linked data" } } }
/// Single texspace element for the active object; marks explicit texspace
/// and clears the auto flag, matching upstream side effects.
pub fn create_trans_texspace(ob: Option<&mut Object>)
    -> Result<TransDataContainer, TexspaceError> {
    let ob = ob.ok_or(TexspaceError::NoActiveObject)?;
    match ob.data_type { Some(t) if t.supports_texspace() => {}
        _ => return Err(TexspaceError::UnsupportedType) }
    if ob.linked_data { return Err(TexspaceError::LinkedData); }
    let mtx = ob.object_to_world;
    let (loc, size) = if ob.has_texspace {
        ob.dtx |= OB_TEXSPACE; ob.texspace_flag &= !ME_TEXSPACE_FLAG_AUTO;
        (ob.texspace_loc, ob.texspace_size) } else { ([0.0;3], [0.0;3]) };
    Ok(TransDataContainer { data: vec![TransData { flag: TD_SELECTED, mtx,
        axismtx: normalize_m3(&mtx), smtx: pseudoinverse_m3(&mtx, PSEUDOINVERSE_EPSILON),
        iloc: loc, center: loc, iscale: size }] })
}
pub fn flush_trans_texspace(tc: &TransDataContainer, ob: &mut Object, loc: Vec3, size: Vec3) {
    if tc.data.first().map(|td| td.flag & TD_SKIP == 0).unwrap_or(false) {
        ob.texspace_loc = loc; ob.texspace_size = size; }
}
pub fn recalc_data_texspace(state: TransState, tc: &TransDataContainer,
                            snap_project: &mut dyn FnMut()) -> Vec<u32> {
    if state != TransState::Cancel { snap_project(); }
    tc.data.iter().filter(|td| td.flag & TD_SKIP == 0)
        .map(|_| ID_RECALC_GEOMETRY).collect()
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_OBJECT_TEX_SPACE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: 0, create_trans_data: "createTransTexspace",
    recalc_data: "recalcData_texspace", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    #[test] fn creates_single_element_and_clears_auto() {
        let mut ob = Object { texspace_loc:[1.0,2.0,3.0], texspace_size:[2.0,2.0,2.0],
                              ..Default::default() };
        let tc = create_trans_texspace(Some(&mut ob)).unwrap();
        assert_eq!(tc.data.len(), 1); assert_eq!(tc.data[0].iloc, [1.0,2.0,3.0]);
        assert_eq!(ob.texspace_flag & ME_TEXSPACE_FLAG_AUTO, 0);
        assert_ne!(ob.dtx & OB_TEXSPACE, 0); }
    #[test] fn rejects_unsupported_and_linked() {
        let mut ob = Object { data_type: Some(IdType::Other), ..Default::default() };
        assert_eq!(create_trans_texspace(Some(&mut ob)).unwrap_err(),
                   TexspaceError::UnsupportedType);
        let mut ob = Object { linked_data:true, ..Default::default() };
        assert_eq!(create_trans_texspace(Some(&mut ob)).unwrap_err(),
                   TexspaceError::LinkedData);
        assert_eq!(create_trans_texspace(None).unwrap_err(),
                   TexspaceError::NoActiveObject); }
    #[test] fn axis_matrix_normalized() {
        let mut ob = Object::default();
        ob.object_to_world = [[2.0,0.0,0.0],[0.0,3.0,0.0],[0.0,0.0,4.0]];
        let tc = create_trans_texspace(Some(&mut ob)).unwrap();
        assert_eq!(tc.data[0].axismtx, IDENTITY3);
        assert!((tc.data[0].smtx[0][0]-0.5).abs() < 1e-6); }
    #[test] fn recalc_skips_flagged() {
        let mut ob = Object::default();
        let mut tc = create_trans_texspace(Some(&mut ob)).unwrap();
        tc.data[0].flag |= TD_SKIP;
        let mut called = false;
        let tags = recalc_data_texspace(TransState::Cancel, &tc, &mut || called = true);
        assert!(tags.is_empty() && !called); }
}
