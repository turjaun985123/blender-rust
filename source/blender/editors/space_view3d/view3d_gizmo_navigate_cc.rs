//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_navigate.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_navigate.cc";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial: icon drawing, preference lookup and operator property wiring omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_navigate",name:"View3D Navigate",flags:GGT_PERSISTENT|GGT_SCALE,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const GIZMO_SIZE: f32 = 80.0;
pub const GIZMO_MINI_SIZE: f32 = 28.0;
/// Axis parts in draw order; operator enum values for view_axis.
pub const AXIS_PARTS: &[(&str,i32)] = &[("TOP",1),("BOTTOM",2),("FRONT",3),("BACK",4),("RIGHT",5),("LEFT",6)];
#[derive(Clone,Debug)]
pub struct NavigateGroup { pub rotate: Gizmo, pub mini: Vec<Gizmo>, pub show_mini: bool, pub show_rotate: bool }
impl NavigateGroup {
    pub fn setup(&mut self){
        self.rotate=Gizmo::new("VIEW3D_GT_navigate_rotate"); self.rotate.scale_basis=GIZMO_SIZE/2.0;
        self.rotate.operator_idname=Some("VIEW3D_OT_view_axis");
        self.mini.clear();
        for (name,_) in [("zoom",0),("pan",0),("camera",0),("persp",0)] {
            let mut gz=Gizmo::new("GIZMO_GT_button_2d"); gz.scale_basis=GIZMO_MINI_SIZE/2.0;
            gz.color=[0.0,0.0,0.0,0.0]; gz.color_hi=[0.5,0.5,0.5,0.5];
            gz.operator_idname=Some(match name {"zoom"=>"VIEW3D_OT_zoom", "pan"=>"VIEW3D_OT_move", "camera"=>"VIEW3D_OT_view_camera", _=>"VIEW3D_OT_view_persportho"});
            self.mini.push(gz);
        }
    }
    pub fn draw_prepare(&mut self, region_w:f32, region_h:f32, prefs_show:bool, in_camera:bool, lock_camera:bool){
        self.show_rotate=prefs_show; self.show_mini=prefs_show;
        self.rotate.hidden=!self.show_rotate;
        self.rotate.location=Vec3([region_w-GIZMO_SIZE*0.5-8.0, region_h-GIZMO_SIZE*0.5-8.0, 0.0]);
        for (i,gz) in self.mini.iter_mut().enumerate() {
            gz.hidden=!self.show_mini || (i==2 && !in_camera) || (i==3 && lock_camera);
            gz.location=Vec3([region_w-GIZMO_MINI_SIZE*0.5-8.0, region_h-GIZMO_SIZE-16.0-(i as f32)*(GIZMO_MINI_SIZE+4.0), 0.0]);
        }
    }
}
impl Default for NavigateGroup { fn default()->Self{ Self{rotate:Gizmo::new("VIEW3D_GT_navigate_rotate"),mini:Vec::new(),show_mini:true,show_rotate:true} } }
pub fn poll(show_navigate_gizmo:bool)->bool{ show_navigate_gizmo }
/// Camera-lock toggle shown on the mini camera button.
pub fn toggle_camera_lock(lock_camera:&mut bool)->bool{ *lock_camera=!*lock_camera; *lock_camera }
#[cfg(test)] mod tests { use super::*;
 #[test] fn setup_counts(){ let mut g=NavigateGroup::default(); g.setup(); assert_eq!(g.mini.len(),4); g.draw_prepare(800.0,600.0,true,false,false); assert!(g.mini[2].hidden); assert!(!g.rotate.hidden); }
}
