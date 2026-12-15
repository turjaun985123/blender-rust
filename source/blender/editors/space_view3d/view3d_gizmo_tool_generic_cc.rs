//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_tool_generic.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_tool_generic.cc";
pub const ORIGINAL_LINES: u32 = 253;
pub const STATUS: &str = "written-partial: message-bus subscription and tool-system lookup omitted";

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

pub const NORMAL_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_tool_generic_handle_normal",name:"Generic Tool Widget Normal",flags:GGT_3D|GGT_TOOL_FALLBACK_KEYMAP,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const FREE_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_tool_generic_handle_free",name:"Generic Tool Widget Free",flags:GGT_3D|GGT_TOOL_FALLBACK_KEYMAP,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const HANDLE_NORMAL_RADIUS_DEFAULT: f32 = 100.0;
pub const HANDLE_FREE_RADIUS_DEFAULT: f32 = 36.0;
pub const BACKDROP_FILL_ALPHA_DEFAULT: f32 = 0.125;
pub const V3D_GIZMO_HIDE: u32 = 1<<0;
pub const V3D_GIZMO_HIDE_CONTEXT: u32 = 1<<1;
/// RNA props: radius (float 0..1000, defaults above); free group also
/// backdrop_fill_alpha (float 0..1, default 0.125).
#[derive(Clone,Copy,Debug)] pub struct ToolGenericProps { pub radius:f32, pub backdrop_fill_alpha:f32 }
impl ToolGenericProps { pub fn normal()->Self{Self{radius:HANDLE_NORMAL_RADIUS_DEFAULT,backdrop_fill_alpha:BACKDROP_FILL_ALPHA_DEFAULT}}
 pub fn free()->Self{Self{radius:HANDLE_FREE_RADIUS_DEFAULT,backdrop_fill_alpha:BACKDROP_FILL_ALPHA_DEFAULT}} }
pub fn poll(tool_matches:bool, gizmo_flag:u32, transform_edit_moving:bool)->bool{
    tool_matches && gizmo_flag&(V3D_GIZMO_HIDE|V3D_GIZMO_HIDE_CONTEXT)==0 && !transform_edit_moving }
#[derive(Clone,Debug,Default)] pub struct ToolGenericGroup { pub gizmo: Option<Gizmo>, pub is_normal: bool }
impl ToolGenericGroup {
    pub fn setup(&mut self, is_normal:bool){ self.is_normal=is_normal; self.gizmo=Some(Gizmo::new("GIZMO_GT_dial_3d")); }
    pub fn refresh(&mut self, props:ToolGenericProps, gizmo_size:f32, center:Vec3, axis:Vec3){
        if let Some(gz)=&mut self.gizmo {
            let radius=clamp(props.radius,0.0,1000.0);
            // Normal handle radius is halved in upstream refresh.
            let r=if self.is_normal {radius*0.5} else {radius};
            gz.scale_basis=r/gizmo_size.max(1.0);
            gz.location=center.add(axis.normalized().scale(0.0));
            gz.color[3]=clamp(props.backdrop_fill_alpha,0.0,1.0);
        } }
}
pub fn message_subscribe_props()->&'static [&'static str]{ &["use_snap","snap_elements","use_snap_self"] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn poll_rules(){ assert!(poll(true,0,false)); assert!(!poll(true,V3D_GIZMO_HIDE,false)); assert!(!poll(true,0,true)); }
 #[test] fn radius_scale(){ let mut g=ToolGenericGroup::default(); g.setup(true); g.refresh(ToolGenericProps::normal(),50.0,Vec3::ZERO,Vec3::ZERO); assert_eq!(g.gizmo.unwrap().scale_basis,1.0); }
}
