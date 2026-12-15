//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_navigate.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate.cc";
pub const ORIGINAL_LINES: u32 = 1326;
pub const STATUS: &str = "written-partial: NDOF device handling, keymap merging, smooth-view and live region/context integration omitted";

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

pub const V3D_OP_PROP_MOUSE_CO: u32 = 1<<0;
pub const V3D_OP_PROP_DELTA: u32 = 1<<1;
pub const V3D_OP_PROP_USE_ALL_REGIONS: u32 = 1<<2;
pub const V3D_OP_PROP_USE_MOUSE_INIT: u32 = 1<<3;
/// Common operator properties by flag: mx/my (hidden int), delta (int),
/// use_all_regions (bool), use_cursor_init (bool).
pub fn operator_properties_common(flag:u32)->Vec<&'static str>{
    let mut v=Vec::new();
    if flag&V3D_OP_PROP_MOUSE_CO!=0 { v.push("mx"); v.push("my"); }
    if flag&V3D_OP_PROP_DELTA!=0 { v.push("delta"); }
    if flag&V3D_OP_PROP_USE_ALL_REGIONS!=0 { v.push("use_all_regions"); }
    if flag&V3D_OP_PROP_USE_MOUSE_INIT!=0 { v.push("use_cursor_init"); }
    v }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum NavKind { Zoom, Rotate, Move, Pan, NdofOrbit, NdofOrbitZoom, NdofPan, NdofAll }
#[derive(Clone,Copy,Debug)] pub struct ViewOpsType { pub kind:NavKind, pub idname:&'static str, pub poll:&'static str }
pub const NAV_TYPES: &[ViewOpsType] = &[
 ViewOpsType{kind:NavKind::Zoom,idname:"VIEW3D_OT_zoom",poll:"zoom_or_dolly"},
 ViewOpsType{kind:NavKind::Rotate,idname:"VIEW3D_OT_rotate",poll:"rotation"},
 ViewOpsType{kind:NavKind::Move,idname:"VIEW3D_OT_move",poll:"location"},
 ViewOpsType{kind:NavKind::Pan,idname:"VIEW3D_OT_pan",poll:"location"},
 ViewOpsType{kind:NavKind::NdofOrbit,idname:"VIEW3D_OT_ndof_orbit",poll:"rotation"},
 ViewOpsType{kind:NavKind::NdofOrbitZoom,idname:"VIEW3D_OT_ndof_orbit_zoom",poll:"zoom_or_dolly_or_rotation"},
 ViewOpsType{kind:NavKind::NdofPan,idname:"VIEW3D_OT_ndof_pan",poll:"location"},
 ViewOpsType{kind:NavKind::NdofAll,idname:"VIEW3D_OT_ndof_all",poll:"zoom_or_dolly_or_rotation"},
];
pub fn navigation_type_from_idname(idname:&str)->Option<&'static ViewOpsType>{
    let op=idname.strip_prefix("VIEW3D_OT_")?;
    NAV_TYPES.iter().find(|t| t.idname.strip_prefix("VIEW3D_OT_")==Some(op)) }
#[derive(Clone,Debug)]
pub struct ViewOpsData { pub nav:NavKind, pub ofs:Vec3, pub dist:f32, pub viewquat:[f32;4], pub saved_ofs:Vec3, pub saved_dist:f32, pub saved_quat:[f32;4], pub dyn_ofs:Vec3, pub mouse_prev:[i32;2], pub use_cursor_init:bool, pub cancelled:bool }
impl Default for ViewOpsData { fn default()->Self{ Self{nav:NavKind::Rotate,ofs:Vec3::ZERO,dist:10.0,viewquat:[1.0,0.0,0.0,0.0],saved_ofs:Vec3::ZERO,saved_dist:10.0,saved_quat:[1.0,0.0,0.0,0.0],dyn_ofs:Vec3::ZERO,mouse_prev:[0,0],use_cursor_init:false,cancelled:false} } }
impl ViewOpsData {
    pub fn state_backup(&mut self){ self.saved_ofs=self.ofs; self.saved_dist=self.dist; self.saved_quat=self.viewquat; }
    pub fn state_restore(&mut self){ self.ofs=self.saved_ofs; self.dist=self.saved_dist; self.viewquat=self.saved_quat; }
    pub fn init_navigation(&mut self, nav:NavKind, mouse:[i32;2], dyn_ofs:Option<Vec3>, use_cursor_init:bool){
        self.nav=nav; self.mouse_prev=mouse; self.use_cursor_init=use_cursor_init;
        if let Some(d)=dyn_ofs { self.dyn_ofs=d; } self.state_backup(); }
    pub fn end_navigation(&mut self, cancel:bool){ if cancel { self.state_restore(); self.cancelled=true; } }
}
pub fn location_poll(lock_location:bool)->bool{ !lock_location }
pub fn rotation_poll(lock_rotation:bool)->bool{ !lock_rotation }
pub fn zoom_or_dolly_poll(lock_zoom:bool)->bool{ !lock_zoom }
pub fn zoom_or_dolly_or_rotation_poll(lock_zoom:bool, lock_rotation:bool)->bool{ !(lock_zoom&&lock_rotation) }
/// Trackball vector from mouse position in a rect (sphere projection).
pub fn calctrackballvec(rect:[i32;4], xy:[i32;2])->Vec3{
    let w=(rect[2]-rect[0]).max(1) as f32; let h=(rect[3]-rect[1]).max(1) as f32;
    let x=(2.0*(xy[0]-rect[0]) as f32/w)-1.0;
    let y=(2.0*(xy[1]-rect[1]) as f32/h)-1.0;
    let d=x*x+y*y;
    let z=if d<0.5 { (1.0-d).sqrt() } else { 0.5/d.sqrt() };
    Vec3([x,y,z]).normalized() }
pub fn quat_mul(a:[f32;4],b:[f32;4])->[f32;4]{
    [a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
     a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
     a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]] }
pub fn quat_axis_angle(axis:Vec3, angle:f32)->[f32;4]{
    let a=axis.normalized(); let s=(angle*0.5).sin();
    [(angle*0.5).cos(),a.0[0]*s,a.0[1]*s,a.0[2]*s] }
pub fn orbit_apply_dyn_ofs(ofs:&mut Vec3, dyn_ofs:Vec3, rotate_about_dyn:bool){
    if rotate_about_dyn { *ofs=ofs.add(dyn_ofs); } }
pub fn viewrotate_apply_dyn_ofs(vod:&mut ViewOpsData, new_quat:[f32;4]){
    vod.viewquat=new_quat; orbit_apply_dyn_ofs(&mut vod.ofs, vod.dyn_ofs, true); }
pub fn orbit_calc_center(selected_center:Option<Vec3>, cursor:Vec3, use_cursor:bool)->Vec3{
    if use_cursor { cursor } else { selected_center.unwrap_or(cursor) } }
pub fn axis_set_view(axis:&str)->Option<[f32;4]>{
    let half=std::f32::consts::FRAC_PI_2;
    match axis { "TOP"=>Some([1.0,0.0,0.0,0.0]),
        "FRONT"=>Some(quat_axis_angle(Vec3([1.0,0.0,0.0]),half)),
        "RIGHT"=>Some(quat_mul(quat_axis_angle(Vec3([0.0,0.0,1.0]),half),quat_axis_angle(Vec3([1.0,0.0,0.0]),half))),
        "BOTTOM"=>Some(quat_axis_angle(Vec3([1.0,0.0,0.0]),std::f32::consts::PI)),
        _=>None } }
pub fn viewmove_apply(vod:&mut ViewOpsData, x:i32, y:i32, region_h:f32){
    let s=vod.dist/region_h.max(1.0);
    vod.ofs=vod.ofs.add(Vec3([-(x-vod.mouse_prev[0]) as f32*s,(y-vod.mouse_prev[1]) as f32*s,0.0]));
    vod.mouse_prev=[x,y]; }
pub fn horizon_angle_calc(quat:[f32;4])->f32{ (2.0*(quat[0]*quat[3]+quat[1]*quat[2])).atan2(1.0-2.0*(quat[2]*quat[2]+quat[3]*quat[3])) }
pub fn horizon_correct_quat(quat:&mut [f32;4], factor:f32)->f32{
    let angle=horizon_angle_calc(*quat);
    let corr=quat_axis_angle(Vec3([0.0,0.0,1.0]),-angle*clamp(factor,0.0,1.0));
    *quat=quat_mul(corr,*quat); angle }
pub fn horizon_correct_quat_ease_out(quat:&mut [f32;4], t:f32)->f32{
    let e=1.0-(1.0-clamp(t,0.0,1.0)).powi(3); horizon_correct_quat(quat,e) }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModalSwitch { Zoom, Move, Rotate }
pub fn modal_switch_type(s:ModalSwitch)->NavKind{ match s {ModalSwitch::Zoom=>NavKind::Zoom,ModalSwitch::Move=>NavKind::Move,ModalSwitch::Rotate=>NavKind::Rotate} }
pub fn navigate_modal(vod:&mut ViewOpsData, confirm:bool, cancel:bool, switch:Option<ModalSwitch>)->OpStatus{
    if let Some(s)=switch { vod.nav=modal_switch_type(s); return OpStatus::RunningModal; }
    if cancel { vod.end_navigation(true); return OpStatus::Cancelled; }
    if confirm { vod.end_navigation(false); return OpStatus::Finished; }
    OpStatus::RunningModal }
pub fn navigate_cancel(vod:&mut ViewOpsData){ vod.end_navigation(true); }
pub fn navigation_init(nav:NavKind, mouse:[i32;2])->ViewOpsData{ let mut v=ViewOpsData::default(); v.init_navigation(nav,mouse,None,false); v }
pub fn navigation_do(vod:&mut ViewOpsData, idname:&str)->bool{
    match navigation_type_from_idname(idname) { Some(t)=>{ vod.nav=t.kind; true }, None=>false } }
pub fn navigation_free(vod:&mut ViewOpsData){ vod.end_navigation(false); }
#[cfg(test)] mod tests { use super::*;
 #[test] fn nav_lookup(){ assert_eq!(navigation_type_from_idname("VIEW3D_OT_zoom").unwrap().kind,NavKind::Zoom); assert!(navigation_type_from_idname("VIEW3D_OT_fly").is_none()); }
 #[test] fn trackball_center(){ let v=calctrackballvec([0,0,100,100],[50,50]); assert!((v.0[2]-1.0).abs()<1e-5); }
 #[test] fn cancel_restores(){ let mut v=ViewOpsData::default(); v.state_backup(); v.ofs=Vec3([5.0,0.0,0.0]); navigate_cancel(&mut v); assert_eq!(v.ofs,Vec3::ZERO); }
 #[test] fn props(){ assert_eq!(operator_properties_common(V3D_OP_PROP_MOUSE_CO|V3D_OP_PROP_DELTA).len(),3); }
}
