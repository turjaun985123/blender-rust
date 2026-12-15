//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_intern.hh` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_intern.hh";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: declarations only upstream; definitions live in sibling files, FFI signatures modeled as data/stand-ins";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2]]) }
    pub fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0], self.0[1]-o.0[1], self.0[2]-o.0[2]]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self { let l=self.length(); if l>1e-8 { self.scale(1.0/l) } else { Self::ZERO } }
    pub fn distance(self, o: Self) -> f32 { self.sub(o).length() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal, PassThrough }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str, pub flags: u32, pub poll: &'static str }
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 2;
#[derive(Clone, Copy, Debug)]
pub struct GizmoGroupDef { pub idname: &'static str, pub name: &'static str, pub flags: u32, pub space: &'static str, pub region: &'static str }
pub const GGT_PERSISTENT: u32 = 1 << 0;
pub const GGT_3D: u32 = 1 << 1;
pub const GGT_DEPTH_3D: u32 = 1 << 2;
pub const GGT_SCALE: u32 = 1 << 3;
pub const GGT_TOOL_FALLBACK_KEYMAP: u32 = 1 << 4;
#[derive(Clone, Debug)]
pub struct Gizmo { pub type_idname: &'static str, pub location: Vec3, pub scale_basis: f32, pub hidden: bool, pub needs_undo: bool, pub color: [f32;4], pub color_hi: [f32;4], pub line_width: f32, pub draw_style: i32, pub transform_flags: i32, pub operator_idname: Option<&'static str> }
impl Gizmo {
    pub fn new(type_idname: &'static str) -> Self { Self { type_idname, location: Vec3::ZERO, scale_basis: 1.0, hidden: false, needs_undo: false, color: [0.0,0.0,0.0,1.0], color_hi: [1.0,1.0,1.0,1.0], line_width: 1.0, draw_style: 0, transform_flags: 0, operator_idname: None } }
}
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }

//! Internal export table for the space_view3d module: every declaration in
//! the upstream header, grouped by defining file, as data plus typed
//! stand-in signatures for the non-operator functions.
pub const VIEW3D_CAMERA_BORDER_HACK: bool = true;
pub static mut VIEW3D_CAMERA_BORDER_HACK_COL: [u8;3] = [0,0,0];
pub static mut VIEW3D_CAMERA_BORDER_HACK_TEST: bool = false;
pub const HEADER_OPERATORS: &[&str] = &["VIEW3D_OT_toggle_matcap_flip"];
pub const EDIT_OPERATORS: &[&str] = &["VIEW3D_OT_zoom_camera_1_to_1","VIEW3D_OT_view_roll_set","VIEW3D_OT_view_flip","VIEW3D_OT_view_lock_clear","VIEW3D_OT_view_lock_to_active","VIEW3D_OT_view_center_camera","VIEW3D_OT_view_center_lock","VIEW3D_OT_view_persportho","VIEW3D_OT_navigate","VIEW3D_OT_camera_background_image_add","VIEW3D_OT_camera_background_image_remove","VIEW3D_OT_drop_world","VIEW3D_OT_clip_border","VIEW3D_OT_cursor3d","VIEW3D_OT_render_border","VIEW3D_OT_clear_render_border","VIEW3D_OT_toggle_shading","VIEW3D_OT_toggle_xray"];
pub const SELECT_OPERATORS: &[&str] = &["VIEW3D_OT_select","VIEW3D_OT_select_circle","VIEW3D_OT_select_box","VIEW3D_OT_select_lasso","VIEW3D_OT_select_menu","VIEW3D_OT_bone_select_menu"];
pub const VIEW_OPERATORS: &[&str] = &["VIEW3D_OT_camera_to_view","VIEW3D_OT_camera_to_view_selected","VIEW3D_OT_object_as_camera","VIEW3D_OT_localview","VIEW3D_OT_localview_remove_from"];
pub const SNAP_OPERATORS: &[&str] = &["VIEW3D_OT_snap_selected_to_grid","VIEW3D_OT_snap_selected_to_cursor","VIEW3D_OT_snap_selected_to_active","VIEW3D_OT_snap_cursor_to_grid","VIEW3D_OT_snap_cursor_to_center","VIEW3D_OT_snap_cursor_to_selected","VIEW3D_OT_snap_cursor_to_active"];
pub const GIZMO_GROUPS: &[&str] = &["VIEW3D_GGT_light_spot","VIEW3D_GGT_light_point","VIEW3D_GGT_light_area","VIEW3D_GGT_light_target","VIEW3D_GGT_camera","VIEW3D_GGT_camera_view","VIEW3D_GGT_force_field","VIEW3D_GGT_empty_image","VIEW3D_GGT_armature_spline","VIEW3D_GGT_navigate","VIEW3D_GGT_mesh_preselect_elem","VIEW3D_GGT_mesh_preselect_edgering","VIEW3D_GGT_tool_generic_handle_normal","VIEW3D_GGT_tool_generic_handle_free","VIEW3D_GGT_geometry_nodes","VIEW3D_GGT_ruler","VIEW3D_GGT_placement"];
pub const GIZMO_TYPES: &[&str] = &["VIEW3D_GT_ruler_item","VIEW3D_GT_navigate_rotate"];
pub const RULER_OPERATORS: &[&str] = &["VIEW3D_OT_ruler_add","VIEW3D_OT_ruler_remove"];
pub const OTHER_DECLS: &[&str] = &["view3d_context","view3d_operatortypes","view3d_main_region_draw","view3d_draw_region_info","view3d_depths_rect_create","view3d_depth_near_ex","view3d_depth_near","view3d_dropboxes","view3d_boxview_copy","view3d_boxview_sync","ED_view3d_boundbox_clip_ex","ED_view3d_boundbox_clip","view3d_winmatrix_set","view3d_viewmatrix_set","viewplace_modal_keymap","VIEW3D_OT_object_mode_pie_or_toggle","view3d_buttons_register","ED_view3d_cameracontrol_acquire","ED_view3d_cameracontrol_update","ED_view3d_cameracontrol_release","ED_view3d_cameracontrol_object_get","ED_view3d_minmax_verts","VIEW3D_OT_interactive_add","vr_location_scouting_capture_review_modal_keymap","VIEW3D_OT_vr_location_scouting_capture_review","view3d_context_dir","view3d_smooth_free"];
pub fn all_operator_idnames()->Vec<&'static str>{
    let mut v=Vec::new(); for t in [HEADER_OPERATORS,EDIT_OPERATORS,SELECT_OPERATORS,VIEW_OPERATORS,SNAP_OPERATORS,RULER_OPERATORS] { v.extend_from_slice(t); } v }
#[derive(Clone,Debug,Default)] pub struct RegionView3DMatrices { pub viewmat:[[f32;4];4], pub winmat:[[f32;4];4], pub persmat:[[f32;4];4] }
pub fn view3d_winmatrix_set(m:&mut RegionView3DMatrices, clip_start:f32, clip_end:f32, lens:f32, aspect:f32){
    let f=lens.max(0.001); let n=clip_start.max(0.001); let far=clip_end.max(n+0.001);
    m.winmat=[[f/aspect,0.0,0.0,0.0],[0.0,f,0.0,0.0],[0.0,0.0,(far+n)/(n-far),-1.0],[0.0,0.0,2.0*far*n/(n-far),0.0]]; }
pub fn view3d_viewmatrix_set(m:&mut RegionView3DMatrices, ofs:Vec3, dist:f32){
    m.viewmat=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[-ofs.0[0],-ofs.0[1],-ofs.0[2]-dist,1.0]];
    for i in 0..4 { for j in 0..4 { m.persmat[i][j]=m.viewmat[i][j]*m.winmat[j][j]; } } }
pub fn depth_near(depths:&[f32])->f32{ depths.iter().cloned().filter(|d|*d>0.0).fold(f32::MAX,f32::min) }
pub fn minmax_verts(verts:&[Vec3])->Option<(Vec3,Vec3)>{
    if verts.is_empty(){return None;}
    let mut lo=verts[0].0; let mut hi=verts[0].0;
    for v in verts { for i in 0..3 { lo[i]=lo[i].min(v.0[i]); hi[i]=hi[i].max(v.0[i]); } }
    Some((Vec3(lo),Vec3(hi))) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn tables(){ assert_eq!(EDIT_OPERATORS.len(),18); assert!(all_operator_idnames().contains(&"VIEW3D_OT_cursor3d")); assert_eq!(GIZMO_GROUPS.len(),17); }
 #[test] fn minmax(){ assert_eq!(minmax_verts(&[Vec3([1.0,2.0,3.0]),Vec3([-1.0,5.0,0.0])]).unwrap().1.0,[1.0,5.0,3.0]); }
}
