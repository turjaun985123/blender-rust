//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_edit.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_edit.cc";
pub const ORIGINAL_LINES: u32 = 1434;
pub const STATUS: &str = "written-partial: live bContext/RNA/notifiers, gesture modal, smooth-view and depsgraph tagging omitted";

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

// DNA view flags (DNA_view3d_types.h).
pub const V3D_RENDER_BORDER: u32 = 1 << 11;
pub const V3D_LOCK_CAMERA: u32 = 1 << 5;
pub const RV3D_ORTHO: i32 = 0;
pub const RV3D_PERSP: i32 = 1;
pub const RV3D_CAMOB: i32 = 2;
pub const RV3D_FLIP_X: u32 = 1 << 12;
pub const RV3D_WAS_CAMOB: u32 = 1 << 13;
pub const RV3D_LOCK_ROTATION: u32 = 1 << 0;
pub const RV3D_LOCK_LOCATION: u32 = 1 << 3;
pub const RV3D_LOCK_ZOOM_AND_DOLLY: u32 = 1 << 4;
pub const RV3D_LOCK_ANY_TRANSFORM: u32 = RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION | RV3D_LOCK_ZOOM_AND_DOLLY;
// eDrawType values.
pub const OB_WIRE: i32 = 1; pub const OB_SOLID: i32 = 2; pub const OB_MATERIAL: i32 = 3; pub const OB_RENDER: i32 = 4;

pub const OPERATORS: &[OperatorDef] = &[
 OperatorDef{idname:"VIEW3D_OT_view_lock_clear",name:"View Lock Clear",description:"Clear all view locking",flags:0,poll:"region_view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_view_lock_to_active",name:"View Lock to Active",description:"Lock the view to the active object/bone",flags:0,poll:"region_view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_view_center_camera",name:"Frame Camera Bounds",description:"Center the camera view, resizing the view to fit its bounds",flags:0,poll:"camera_user"},
 OperatorDef{idname:"VIEW3D_OT_view_center_lock",name:"View Lock Center",description:"Center the view lock offset",flags:0,poll:"lock"},
 OperatorDef{idname:"VIEW3D_OT_render_border",name:"Set Render Region",description:"Set the boundaries of the border render and enable border render",flags:OPTYPE_REGISTER,poll:"region_view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_clear_render_border",name:"Clear Render Region",description:"Clear the boundaries of the border render and disable border render",flags:OPTYPE_REGISTER,poll:"view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_zoom_camera_1_to_1",name:"Zoom Camera 1:1",description:"Match the camera to 1:1 to the render output",flags:0,poll:"camera_user"},
 OperatorDef{idname:"VIEW3D_OT_view_roll_set",name:"Set View Roll",description:"Set the view roll angle",flags:0,poll:"rv3d_user_region"},
 OperatorDef{idname:"VIEW3D_OT_view_flip",name:"Flip View",description:"Flip the camera view along the given direction",flags:0,poll:"camera_user"},
 OperatorDef{idname:"VIEW3D_OT_view_persportho",name:"View Perspective/Orthographic",description:"Switch the current view from perspective/orthographic projection",flags:0,poll:"rv3d_user_region"},
 OperatorDef{idname:"VIEW3D_OT_navigate",name:"View Navigation (Walk/Fly)",description:"Interactively navigate around the scene (uses the mode (walk/fly) preference)",flags:0,poll:"rv3d_user_region"},
 OperatorDef{idname:"VIEW3D_OT_camera_background_image_add",name:"Add Camera Background Image",description:"Add a new background image to the active camera",flags:OPTYPE_UNDO|OPTYPE_REGISTER,poll:"camera_background_image_add"},
 OperatorDef{idname:"VIEW3D_OT_camera_background_image_remove",name:"Remove Camera Background Image",description:"Remove a background image from the camera",flags:0,poll:"camera"},
 OperatorDef{idname:"VIEW3D_OT_drop_world",name:"Drop World",description:"Drop a world into the scene",flags:OPTYPE_UNDO|OPTYPE_INTERNAL,poll:"scene_editable"},
 OperatorDef{idname:"VIEW3D_OT_clip_border",name:"Clipping Region",description:"Set the view clipping region",flags:0,poll:"region_wire_or_solid"},
 OperatorDef{idname:"VIEW3D_OT_cursor3d",name:"Set 3D Cursor",description:"Set the location of the 3D cursor",flags:0,poll:"view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_toggle_shading",name:"Toggle Shading Type",description:"Toggle shading type in 3D viewport",flags:0,poll:"view3d_active"},
 OperatorDef{idname:"VIEW3D_OT_toggle_xray",name:"Toggle X-Ray",description:"Transparent scene display. Allow selecting through items",flags:0,poll:"view3d_active"},
];
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FlipDirection { Horizontal=0, Vertical=1 }
pub const FLIP_ITEMS: &[(i32,&str,&str)] = &[(0,"HORIZONTAL","Horizontal"),(1,"VERTICAL","Vertical")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CursorOrient { None=0, View=1, X=2, Y=3, Z=4, Geom=5 }
pub const CURSOR_ORIENT_ITEMS: &[(i32,&str,&str)] = &[(0,"NONE","None"),(1,"VIEW","View"),(2,"X","X"),(3,"Y","Y"),(4,"Z","Z"),(5,"GEOM","Geometry")];
pub const SHADING_ITEMS: &[(i32,&str,&str)] = &[(OB_WIRE,"WIREFRAME","Wireframe"),(OB_SOLID,"SOLID","Solid"),(OB_MATERIAL,"MATERIAL","Material Preview"),(OB_RENDER,"RENDERED","Rendered")];
/// Operator properties: angle (float, skip-save), direction (enum, default
/// HORIZONTAL, skip-save), filepath/relative_path (hidden, skip-save),
/// index (int >= 0), orientation, type.
#[derive(Clone,Debug,Default)]
pub struct EditProps { pub angle: f32, pub direction: i32, pub filepath: String, pub relative_path: bool, pub index: i32, pub orientation: i32, pub shading_type: i32 }

#[derive(Clone,Debug)]
pub struct ViewState {
    pub persp: i32, pub rflag: u32, pub flag2: u32, pub camroll: f32,
    pub ofs: Vec3, pub dist: f32, pub lock_object: Option<String>, pub lock_bone: Option<String>,
    pub lock_offset: Vec3, pub render_border: [f32;4], pub clip_planes: Option<[[f32;4];6]>,
    pub shading_type: i32, pub prev_shading_type: i32, pub xray: bool, pub cursor: Vec3,
    pub camera_user: bool, pub region_active: bool, pub redraw_tagged: bool,
}
impl Default for ViewState { fn default()->Self{ Self{persp:RV3D_PERSP,rflag:0,flag2:0,camroll:0.0,ofs:Vec3::ZERO,dist:10.0,lock_object:None,lock_bone:None,lock_offset:Vec3::ZERO,render_border:[0.0,1.0,0.0,1.0],clip_planes:None,shading_type:OB_SOLID,prev_shading_type:OB_SOLID,xray:false,cursor:Vec3::ZERO,camera_user:false,region_active:true,redraw_tagged:false} } }
impl ViewState {
    pub fn camera_user_poll(&self)->bool{ self.region_active && self.camera_user }
    pub fn lock_poll(&self)->bool{ self.region_active && self.lock_object.is_some() }
    pub fn view_lock_clear(&mut self)->OpStatus{ self.lock_object=None; self.lock_bone=None; self.lock_offset=Vec3::ZERO; self.redraw_tagged=true; OpStatus::Finished }
    pub fn view_lock_to_active(&mut self, active: Option<(&str,bool)>, active_bone: Option<&str>)->OpStatus{
        match active { None=>OpStatus::Cancelled, Some((name,is_armature))=>{ self.lock_object=Some(name.to_string()); self.lock_bone=if is_armature {active_bone.map(|s|s.to_string())} else {None}; self.redraw_tagged=true; OpStatus::Finished } } }
    pub fn view_center_lock(&mut self)->OpStatus{ if !self.lock_poll(){return OpStatus::Cancelled;} self.lock_offset=Vec3::ZERO; self.redraw_tagged=true; OpStatus::Finished }
    pub fn center_camera(&mut self, region_w:f32, region_h:f32, border:[f32;4])->OpStatus{
        if !self.camera_user_poll(){return OpStatus::Cancelled;}
        let bw=(border[1]-border[0]).abs().max(1e-6); let bh=(border[3]-border[2]).abs().max(1e-6);
        self.dist *= (region_w/bw).min(region_h/bh).max(1e-6); self.ofs=Vec3::ZERO; self.redraw_tagged=true; OpStatus::Finished }
    pub fn render_border_set(&mut self, rect:[i32;4], region:[i32;2], camera:bool)->OpStatus{
        if region[0]<=0||region[1]<=0{return OpStatus::Cancelled;}
        let mut b=[rect[0] as f32/region[0] as f32, rect[2] as f32/region[0] as f32, rect[1] as f32/region[1] as f32, rect[3] as f32/region[1] as f32];
        if b[0]>b[1]{b.swap(0,1);} if b[2]>b[3]{b.swap(2,3);}
        // A border covering (nearly) the whole frame disables border render.
        if camera && b[0]<=0.0 && b[1]>=1.0 && b[2]<=0.0 && b[3]>=1.0 { self.flag2&=!V3D_RENDER_BORDER; }
        else { self.render_border=b; self.flag2|=V3D_RENDER_BORDER; }
        self.redraw_tagged=true; OpStatus::Finished }
    pub fn clear_render_border(&mut self)->OpStatus{ self.flag2&=!V3D_RENDER_BORDER; self.render_border=[0.0,1.0,0.0,1.0]; self.redraw_tagged=true; OpStatus::Finished }
    pub fn zoom_1_to_1(&mut self, render_px:[f32;2], region_px:[f32;2])->OpStatus{
        if !self.camera_user_poll(){return OpStatus::Cancelled;}
        let s=(render_px[0]/region_px[0].max(1.0)).min(render_px[1]/region_px[1].max(1.0));
        if s>0.0 { self.dist/=s; } self.redraw_tagged=true; OpStatus::Finished }
    pub fn set_roll(&mut self, angle:f32)->OpStatus{ self.camroll=wrap_angle(angle); self.redraw_tagged=true; OpStatus::Finished }
    pub fn flip_view(&mut self, dir:FlipDirection)->OpStatus{
        if !self.camera_user_poll(){return OpStatus::Cancelled;}
        self.rflag^=RV3D_FLIP_X;
        if dir==FlipDirection::Vertical { self.camroll=wrap_angle(self.camroll+std::f32::consts::PI); }
        self.redraw_tagged=true; OpStatus::Finished }
    pub fn toggle_persportho(&mut self, lock_flags:u32)->OpStatus{
        if lock_flags & RV3D_LOCK_ANY_TRANSFORM == 0 {
            self.persp=if self.persp!=RV3D_ORTHO {RV3D_ORTHO} else {RV3D_PERSP};
            self.rflag&=!RV3D_WAS_CAMOB; self.redraw_tagged=true;
        } OpStatus::Finished }
    pub fn toggle_shading(&mut self, kind:i32)->OpStatus{
        if self.shading_type==kind { self.shading_type=self.prev_shading_type; }
        else { self.prev_shading_type=self.shading_type; self.shading_type=kind; }
        self.redraw_tagged=true; OpStatus::Finished }
    pub fn toggle_xray(&mut self)->OpStatus{ self.xray=!self.xray; self.redraw_tagged=true; OpStatus::Finished }
}
pub fn wrap_angle(a:f32)->f32{ let pi=std::f32::consts::PI; let mut x=a%(2.0*pi); if x>pi{x-=2.0*pi;} if x<-pi{x+=2.0*pi;} x }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum NavigationMethod { Fly, Walk }
pub fn navigate_operator_idname(m:NavigationMethod)->&'static str{ match m {NavigationMethod::Fly=>"VIEW3D_OT_fly", NavigationMethod::Walk=>"VIEW3D_OT_walk"} }
#[derive(Clone,Debug,Default)] pub struct CameraBgImages { pub paths: Vec<String>, pub override_library: bool }
impl CameraBgImages {
    pub fn add(&mut self, filepath:&str)->OpStatus{ if filepath.is_empty(){return OpStatus::Cancelled;} self.paths.push(filepath.to_string()); OpStatus::Finished }
    pub fn remove(&mut self, index:i32, local_override:bool)->Result<OpStatus,String>{
        if index<0 || index as usize>=self.paths.len(){return Ok(OpStatus::Cancelled);}
        if self.override_library && !local_override { return Err(format!("Cannot remove background image {index} from linked reference data")); }
        self.paths.remove(index as usize); Ok(OpStatus::Finished) }
}
pub fn drop_world(scene_world:&mut Option<String>, world:Option<&str>)->OpStatus{
    match world { None=>OpStatus::Cancelled, Some(w)=>{ *scene_world=Some(w.to_string()); OpStatus::Finished } } }
/// Local clipping planes from a border rect: six planes (normal, offset).
pub fn calc_local_clipping(border:[f32;4], dist:f32)->[[f32;4];6]{
    let (x0,x1,y0,y1)=(border[0],border[1],border[2],border[3]);
    [[1.0,0.0,0.0,-x0*dist],[-1.0,0.0,0.0,x1*dist],[0.0,1.0,0.0,-y0*dist],[0.0,-1.0,0.0,y1*dist],[0.0,0.0,1.0,0.0],[0.0,0.0,-1.0,dist]] }
pub fn clipping_exec(v:&mut ViewState, border:Option<[f32;4]>)->OpStatus{
    match border { None=>{ v.clip_planes=None; }, Some(b)=>{ v.clip_planes=Some(calc_local_clipping(b,v.dist)); } }
    v.redraw_tagged=true; OpStatus::Finished }
pub fn region_wire_or_solid_poll(shading:i32)->bool{ shading==OB_WIRE||shading==OB_SOLID }
pub fn cursor3d_position(hit:Option<Vec3>, fallback:Vec3)->Vec3{ hit.unwrap_or(fallback) }
pub fn cursor3d_invoke(v:&mut ViewState, hit:Option<Vec3>, orient:CursorOrient)->OpStatus{
    if let Some(p)=hit { v.cursor=p; }
    let _=orient; v.redraw_tagged=true; OpStatus::Finished }
#[cfg(test)] mod tests { use super::*;
 #[test] fn ops_table(){ assert_eq!(OPERATORS.len(),18); assert!(OPERATORS.iter().any(|o|o.idname=="VIEW3D_OT_cursor3d")); }
 #[test] fn flip_and_persp(){ let mut v=ViewState{camera_user:true,..Default::default()}; assert_eq!(v.flip_view(FlipDirection::Vertical),OpStatus::Finished); assert!(v.rflag&RV3D_FLIP_X!=0); v.toggle_persportho(0); assert_eq!(v.persp,RV3D_ORTHO); v.toggle_persportho(RV3D_LOCK_LOCATION); assert_eq!(v.persp,RV3D_ORTHO); }
 #[test] fn border_full_clears(){ let mut v=ViewState::default(); v.render_border_set([0,0,100,100],[100,100],true); assert_eq!(v.flag2&V3D_RENDER_BORDER,0); v.render_border_set([10,10,50,50],[100,100],true); assert_ne!(v.flag2&V3D_RENDER_BORDER,0); }
 #[test] fn bg_remove_guard(){ let mut c=CameraBgImages{paths:vec!["a.png".into()],override_library:true}; assert!(c.remove(0,false).is_err()); assert_eq!(c.remove(0,true).unwrap(),OpStatus::Finished); }
}
