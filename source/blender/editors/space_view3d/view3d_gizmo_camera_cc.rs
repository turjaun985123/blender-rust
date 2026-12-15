//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_camera.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_camera.cc";
pub const ORIGINAL_LINES: u32 = 664;
pub const STATUS: &str = "written-partial: message subscription, theme colors and RNA matrix binding omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_camera",name:"Camera Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_DEPTH_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const VIEW_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_camera_view",name:"Camera View Widgets",flags:GGT_PERSISTENT|GGT_SCALE,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const ARROW_CROSS: i32 = 4; pub const ARROW_CONE: i32 = 1; pub const CAGE2D_BOX: i32 = 1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CameraType { Persp, Ortho, Pano }
#[derive(Clone,Debug)]
pub struct CameraData { pub cam_type: CameraType, pub lens: f32, pub ortho_scale: f32, pub drawsize: f32, pub show_limits: bool, pub dof_use: bool, pub dof_distance: f32, pub location: Vec3, pub view_dir: Vec3, pub selected: bool }
impl Default for CameraData { fn default()->Self{ Self{cam_type:CameraType::Persp,lens:50.0,ortho_scale:6.0,drawsize:1.0,show_limits:false,dof_use:false,dof_distance:10.0,location:Vec3::ZERO,view_dir:Vec3([0.0,0.0,-1.0]),selected:true} } }
#[derive(Clone,Debug,Default)]
pub struct CameraGizmoGroup { pub dop_dist: Gizmo, pub focal_len: Gizmo, pub ortho_scale: Gizmo, pub shift: Gizmo }
impl Default for Gizmo { fn default()->Self{ Gizmo::new("GIZMO_GT_arrow_3d") } }
impl CameraGizmoGroup {
    pub fn setup(&mut self){
        self.dop_dist=Gizmo::new("GIZMO_GT_arrow_3d"); self.dop_dist.draw_style=ARROW_CROSS; self.dop_dist.needs_undo=true;
        self.focal_len=Gizmo::new("GIZMO_GT_arrow_3d"); self.focal_len.draw_style=ARROW_CONE; self.focal_len.needs_undo=true;
        self.ortho_scale=Gizmo::new("GIZMO_GT_arrow_3d"); self.ortho_scale.draw_style=ARROW_CONE; self.ortho_scale.needs_undo=true;
        self.shift=Gizmo::new("GIZMO_GT_move_3d"); self.shift.needs_undo=true;
    }
    pub fn refresh(&mut self, cam:&CameraData, is_active_camera:bool){
        let show=cam.selected;
        self.dop_dist.hidden=!(show && cam.show_limits && cam.dof_use);
        self.dop_dist.location=cam.location.add(cam.view_dir.normalized().scale(cam.dof_distance));
        self.dop_dist.scale_basis=cam.drawsize;
        self.focal_len.hidden=!(show && cam.cam_type!=CameraType::Ortho);
        self.focal_len.location=cam.location.add(cam.view_dir.normalized().scale(cam.lens/50.0*cam.drawsize));
        self.ortho_scale.hidden=!(show && cam.cam_type==CameraType::Ortho);
        self.ortho_scale.location=cam.location.add(cam.view_dir.normalized().scale(cam.ortho_scale*0.5));
        self.shift.hidden=!show;
        let _=is_active_camera;
    }
}
/// Ortho-scale matrix property: dragging scales ortho_scale by the offset
/// along the camera axis, clamped positive.
pub fn orthoscale_get(cam:&CameraData)->f32{ cam.ortho_scale }
pub fn orthoscale_set(cam:&mut CameraData, value:f32){ cam.ortho_scale=value.max(0.001); }
pub fn focal_length_set(cam:&mut CameraData, value:f32){ cam.lens=clamp(value,1.0,5000.0); }
pub fn poll(active_is_camera:bool, gizmos_enabled:bool)->bool{ active_is_camera && gizmos_enabled }
#[derive(Clone,Debug)]
pub struct CameraViewGroup { pub border: Gizmo, pub is_camera: bool }
impl CameraViewGroup {
    pub fn setup(&mut self){ self.border=Gizmo::new("GIZMO_GT_cage_2d"); self.border.draw_style=CAGE2D_BOX; self.border.scale_basis=10.0/0.15; }
    pub fn refresh(&mut self, in_camera_view:bool, show_border:bool){ self.border.hidden=!(in_camera_view&&show_border); self.border.needs_undo=self.is_camera; }
    pub fn draw_prepare(&mut self, border:[f32;4]){ self.border.location=Vec3([(border[0]+border[1])*0.5,(border[2]+border[3])*0.5,0.0]); }
}
pub fn camera_view_poll(in_camera_view:bool)->bool{ in_camera_view }
/// Render-border matrix property converts a dragged cage matrix back into
/// normalized border coordinates.
pub fn render_border_from_drag(center:[f32;2], half:[f32;2])->[f32;4]{
    [clamp(center[0]-half[0],0.0,1.0),clamp(center[0]+half[0],0.0,1.0),clamp(center[1]-half[1],0.0,1.0),clamp(center[1]+half[1],0.0,1.0)] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn ortho_shows_scale_not_focal(){ let mut g=CameraGizmoGroup::default(); g.setup(); let cam=CameraData{cam_type:CameraType::Ortho,..Default::default()}; g.refresh(&cam,true); assert!(!g.ortho_scale.hidden); assert!(g.focal_len.hidden); }
 #[test] fn border_clamp(){ assert_eq!(render_border_from_drag([0.5,0.5],[0.6,0.25]),[0.0,1.0,0.25,0.75]); }
}
