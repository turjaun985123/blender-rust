// Rust equivalent of upstream `source/blender/editors/transform/transform_convert_object.cc`.
// Write-only; local stand-ins replace DNA object/depsgraph/RNA types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_object.cc";
pub const ORIGINAL_LINES: u32 = 1006;
pub const STATUS: &str =
    "written-partial: constraint inversion, depsgraph flags, autokey and motion paths are stand-ins";
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_SKIP: u32 = 1 << 7;
pub mod base_flag { pub const BASE_SELECTED: u32 = 1 << 0;
    pub const BASE_SELECTABLE: u32 = 1 << 1; pub const BASE_EDITABLE: u32 = 1 << 2;
    pub const BA_TRANSFORM_PARENT: u32 = 1 << 3;
    pub const BA_TRANSFORM_CHILD: u32 = 1 << 4;
    pub const BA_WAS_SEL: u32 = 1 << 5;
    pub const BA_TRANSFORM_LOCKED_IN_PLACE: u32 = 1 << 6; }
pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotMode { Quat, AxisAngle, EulerXYZ, EulerXZY, EulerYXZ, EulerYZX,
                   EulerZXY, EulerZYX }
impl RotMode { pub fn rna_path(self) -> &'static str { match self {
    RotMode::Quat => "rotation_quaternion",
    RotMode::AxisAngle => "rotation_axis_angle",
    _ => "rotation_euler" } } }
#[derive(Clone, Debug)]
pub struct Object { pub name: String, pub loc: Vec3, pub dloc: Vec3,
    pub rot: Vec3, pub drot: Vec3, pub quat: [f32;4], pub dquat: [f32;4],
    pub rot_axis: Vec3, pub rot_angle: f32, pub drot_axis: Vec3,
    pub drot_angle: f32, pub scale: Vec3, pub dscale: Vec3,
    pub rotmode: RotMode, pub parent: Option<usize>,
    pub object_to_world: Mat4, pub protectflag: u32,
    pub has_rigid_body: bool, pub neg_scale: bool,
    pub motion_path: bool, pub data_xform: bool, pub skip_child_xform: bool }
impl Object { pub fn new(name: &str) -> Self { Self { name: name.to_string(),
    loc:[0.0;3], dloc:[0.0;3], rot:[0.0;3], drot:[0.0;3],
    quat:[1.0,0.0,0.0,0.0], dquat:[1.0,0.0,0.0,0.0], rot_axis:[0.0,1.0,0.0],
    rot_angle:0.0, drot_axis:[0.0,1.0,0.0], drot_angle:0.0, scale:[1.0;3],
    dscale:[1.0;3], rotmode: RotMode::EulerXYZ, parent: None,
    object_to_world: IDENTITY4, protectflag:0, has_rigid_body:false,
    neg_scale:false, motion_path:false, data_xform:false, skip_child_xform:false } }
    pub fn world_location(&self) -> Vec3 {
        [self.object_to_world[0][3], self.object_to_world[1][3],
         self.object_to_world[2][3]] } }
#[derive(Clone, Debug)]
pub struct Base { pub object_index: usize, pub flag: u32 }
impl Base { pub fn selected(&self) -> bool {
        self.flag & base_flag::BASE_SELECTED != 0 }
    pub fn selectable(&self) -> bool { self.flag & base_flag::BASE_SELECTABLE != 0 } }
#[derive(Clone, Debug, Default)]
pub struct TransDataObject { pub xds_objects: Vec<usize>, pub xcs_objects: Vec<usize> }
impl TransDataObject { pub fn free(&mut self) {
    self.xds_objects.clear(); self.xcs_objects.clear(); } }
#[derive(Clone, Debug)]
pub struct TransData { pub object_index: usize, pub iloc: Vec3, pub center: Vec3,
    pub flag: u32, pub mtx: Mat3, pub smtx: Mat3, pub axismtx: Mat3,
    pub protectflag: u32 }
#[derive(Clone, Debug)]
pub struct TransDataExtension { pub irot: Vec3, pub drot: Vec3, pub iquat: [f32;4],
    pub dquat: [f32;4], pub irot_axis: Vec3, pub irot_angle: f32,
    pub iscale: Vec3, pub dscale: Vec3, pub rot_order: RotMode,
    pub oloc: Vec3, pub orot: Vec3, pub oquat: [f32;4] }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>,
    pub data_ext: Vec<TransDataExtension>, pub custom: TransDataObject }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Dummy, Translation, Rotation, Trackball, Resize, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub mode: TransMode, pub state: TransState,
    pub prop_edit: bool, pub around_local_origins: bool,
    pub xform_axis_align: bool, pub autokey_on: bool, pub anim_timer: bool }
impl Default for TransInfo { fn default() -> Self { Self { mode:TransMode::Translation,
    state:TransState::Running, prop_edit:false, around_local_origins:false,
    xform_axis_align:false, autokey_on:false, anim_timer:false } } }
fn mat3_of(m: &Mat4) -> Mat3 {
    [[m[0][0],m[0][1],m[0][2]],[m[1][0],m[1][1],m[1][2]],[m[2][0],m[2][1],m[2][2]]] }
/// Build one object's transform entry, capturing initial loc/rot/scale in
/// the representation matching its rotation mode.
pub fn object_to_trans_data(object_index: usize, ob: &Object, selected: bool)
    -> (TransData, TransDataExtension) {
    let mtx = mat3_of(&ob.object_to_world);
    let td = TransData { object_index, iloc: ob.loc, center: ob.world_location(),
        flag: if selected { TD_SELECTED } else { 0 },
        mtx, smtx: invert_m3(&mtx), axismtx: mtx, protectflag: ob.protectflag };
    let ext = TransDataExtension { irot: ob.rot, drot: ob.drot, iquat: ob.quat,
        dquat: ob.dquat, irot_axis: ob.rot_axis, irot_angle: ob.rot_angle,
        iscale: ob.scale, dscale: ob.dscale, rot_order: ob.rotmode,
        oloc: ob.loc, orot: ob.rot, oquat: ob.quat };
    (td, ext)
}
/// Mark children of selected bases; returns whether any child was marked.
pub fn mark_children(bases: &mut [Base], objects: &[Object]) -> bool {
    let selected_objects: Vec<usize> = bases.iter()
        .filter(|b| b.flag & base_flag::BA_TRANSFORM_PARENT != 0)
        .map(|b| b.object_index).collect();
    let child_objects: Vec<usize> = bases.iter()
        .filter(|b| b.flag & base_flag::BA_TRANSFORM_CHILD != 0)
        .map(|b| b.object_index).collect();
    let mut any = false;
    for base in bases.iter_mut() {
        if let Some(parent) = objects[base.object_index].parent {
            if selected_objects.contains(&parent) || child_objects.contains(&parent) {
                base.flag |= base_flag::BA_TRANSFORM_CHILD; any = true; } }
    }
    any
}
pub fn set_trans_object_base_flags(bases: &mut [Base], objects: &[Object],
                                   prop_edit: bool) {
    for base in bases.iter_mut() {
        if base.selected() && base.selectable() {
            base.flag |= base_flag::BA_TRANSFORM_PARENT | base_flag::BA_WAS_SEL;
        }
    }
    // Propagate to descendants until stable.
    loop { if !mark_children(bases, objects) { break; } }
    let _ = prop_edit;
}
pub fn clear_trans_object_base_flags(bases: &mut [Base]) {
    for base in bases.iter_mut() {
        base.flag &= !(base_flag::BA_TRANSFORM_PARENT | base_flag::BA_TRANSFORM_CHILD
                       | base_flag::BA_WAS_SEL | base_flag::BA_TRANSFORM_LOCKED_IN_PLACE);
    }
}
/// Proportional editing count: selectable objects not already transformed
/// as parents/children.
pub fn count_proportional_objects(bases: &[Base]) -> usize {
    bases.iter().filter(|b| b.selectable()
        && b.flag & (base_flag::BA_TRANSFORM_PARENT
                     | base_flag::BA_TRANSFORM_CHILD) == 0).count()
}
/// Create entries for transform parents (and proportional objects).
/// Children are skipped: they follow through parenting.
pub fn create_trans_object(t: &TransInfo, bases: &mut [Base], objects: &[Object])
    -> TransDataContainer {
    set_trans_object_base_flags(bases, objects, t.prop_edit);
    let mut tc = TransDataContainer::default();
    for base in bases.iter() {
        let is_parent = base.flag & base_flag::BA_TRANSFORM_PARENT != 0;
        let is_child = base.flag & base_flag::BA_TRANSFORM_CHILD != 0;
        if is_child && !is_parent { continue; }
        if !is_parent && !(t.prop_edit && base.selectable()) { continue; }
        let ob = &objects[base.object_index];
        let (td, ext) = object_to_trans_data(base.object_index, ob, is_parent);
        tc.data.push(td); tc.data_ext.push(ext);
        if ob.data_xform { tc.custom.xds_objects.push(base.object_index); }
        if ob.skip_child_xform { tc.custom.xcs_objects.push(base.object_index); }
    }
    tc
}
/// RNA paths affected by a transform mode, for autokeying.
pub fn get_affected_rna_paths_from_transform_mode(mode: TransMode, rotmode: RotMode,
    axis_align: bool, has_parent_or_constraints: bool) -> Vec<&'static str> {
    let mut paths: Vec<&'static str> = Vec::new();
    let mut push = |p: &'static str, paths: &mut Vec<&'static str>| {
        if !paths.contains(&p) { paths.push(p); } };
    if has_parent_or_constraints { push("location", &mut paths); }
    match mode {
        TransMode::Translation => push("location", &mut paths),
        TransMode::Rotation | TransMode::Trackball => {
            if !axis_align { push(rotmode.rna_path(), &mut paths); }
            push("location", &mut paths);
        }
        TransMode::Resize => {
            if !axis_align { push("scale", &mut paths); }
            push("location", &mut paths);
        }
        _ => { push("location", &mut paths);
               push(rotmode.rna_path(), &mut paths);
               push("scale", &mut paths); }
    }
    paths
}
pub fn motionpath_need_update_object(ob: &Object, autokey_can_key: bool) -> bool {
    ob.motion_path && autokey_can_key }
/// Recalc: tag transformed objects; autokey during animation playback.
#[derive(Clone, Debug, Default)]
pub struct RecalcEffects { pub tagged: Vec<usize>, pub autokey_objects: Vec<usize>,
    pub update_obdata: bool, pub update_children: bool }
pub fn recalc_data_objects(t: &TransInfo, tc: &TransDataContainer) -> RecalcEffects {
    RecalcEffects { tagged: tc.data.iter().map(|d| d.object_index).collect(),
        autokey_objects: if t.anim_timer && t.autokey_on {
            tc.data.iter().map(|d| d.object_index).collect() } else { Vec::new() },
        update_obdata: !tc.custom.xds_objects.is_empty(),
        update_children: !tc.custom.xcs_objects.is_empty() }
}
#[derive(Clone, Debug, Default)]
pub struct AfterTransEffects { pub autokey_objects: Vec<usize>,
    pub motion_path_objects: Vec<usize>, pub clear_base_flags: bool }
pub fn special_aftertrans_update_object(t: &TransInfo, tc: &TransDataContainer,
    objects: &[Object], bases: &mut [Base]) -> AfterTransEffects {
    let canceled = t.state == TransState::Cancel;
    let effects = AfterTransEffects {
        autokey_objects: if t.autokey_on && !canceled {
            tc.data.iter().map(|d| d.object_index).collect() } else { Vec::new() },
        motion_path_objects: tc.data.iter().map(|d| d.object_index)
            .filter(|&i| objects.get(i).map(|o| o.motion_path).unwrap_or(false))
            .collect(),
        clear_base_flags: true };
    clear_trans_object_base_flags(bases);
    effects
}
/// Depsgraph component tags for transformed objects.
pub fn trans_object_deps_tags(with_geometry: bool) -> u32 {
    ID_RECALC_TRANSFORM | if with_geometry { ID_RECALC_GEOMETRY } else { 0 } }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_OBJECT: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: 0, create_trans_data: "createTransObject", recalc_data: "recalcData_objects",
    special_aftertrans_update: Some("special_aftertrans_update__object") };
#[cfg(test)]
mod tests { use super::*;
    fn scene() -> (Vec<Object>, Vec<Base>) {
        let parent = Object::new("parent");
        let mut child = Object::new("child"); child.parent = Some(0);
        let other = Object::new("other");
        let bases = vec![
            Base { object_index:0, flag: base_flag::BASE_SELECTED
                   | base_flag::BASE_SELECTABLE },
            Base { object_index:1, flag: base_flag::BASE_SELECTABLE },
            Base { object_index:2, flag: base_flag::BASE_SELECTABLE } ];
        (vec![parent, child, other], bases) }
    #[test] fn child_skipped_parent_transformed() {
        let (objects, mut bases) = scene();
        let tc = create_trans_object(&TransInfo::default(), &mut bases, &objects);
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].object_index, 0);
        assert_ne!(bases[1].flag & base_flag::BA_TRANSFORM_CHILD, 0); }
    #[test] fn prop_edit_adds_other_objects() {
        let (objects, mut bases) = scene();
        let t = TransInfo { prop_edit:true, ..Default::default() };
        let tc = create_trans_object(&t, &mut bases, &objects);
        assert_eq!(tc.data.len(), 2);
        assert_eq!(count_proportional_objects(&bases), 1); }
    #[test] fn rna_paths_by_mode() {
        assert_eq!(get_affected_rna_paths_from_transform_mode(
            TransMode::Translation, RotMode::EulerXYZ, false, false), vec!["location"]);
        let p = get_affected_rna_paths_from_transform_mode(
            TransMode::Rotation, RotMode::Quat, false, false);
        assert!(p.contains(&"rotation_quaternion"));
        let p = get_affected_rna_paths_from_transform_mode(
            TransMode::Resize, RotMode::EulerXYZ, true, false);
        assert_eq!(p, vec!["location"]); }
    #[test] fn aftertrans_clears_flags_and_autokeys() {
        let (objects, mut bases) = scene();
        let t = TransInfo { autokey_on:true, ..Default::default() };
        let tc = create_trans_object(&t, &mut bases, &objects);
        let fx = special_aftertrans_update_object(&t, &tc, &objects, &mut bases);
        assert_eq!(fx.autokey_objects, vec![0]);
        assert_eq!(bases[0].flag & base_flag::BA_TRANSFORM_PARENT, 0); }
    #[test] fn rotmode_paths() {
        assert_eq!(RotMode::AxisAngle.rna_path(), "rotation_axis_angle");
        assert_eq!(RotMode::EulerZYX.rna_path(), "rotation_euler"); }
}
