//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_forcefield.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_forcefield.cc";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written-partial: theme colors and RNA strength binding omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_force_field",name:"Force Field Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_SCALE,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
#[derive(Clone,Debug)]
pub struct ForceField { pub location: Vec3, pub z_axis: Vec3, pub strength: f32, pub selected: bool, pub has_field: bool }
#[derive(Clone,Debug,Default)] pub struct ForceFieldGroup { pub gizmo: Option<Gizmo> }
impl ForceFieldGroup {
    pub fn setup(&mut self){ let mut gz=Gizmo::new("GIZMO_GT_arrow_3d"); gz.transform_flags=1; gz.needs_undo=true; self.gizmo=Some(gz); }
    pub fn refresh(&mut self, f:&ForceField){
        if let Some(gz)=&mut self.gizmo {
            gz.hidden=!(f.selected&&f.has_field);
            gz.location=f.location.add(f.z_axis.normalized().scale(f.strength));
            gz.scale_basis=1.0;
        } }
}
pub fn poll(active_has_force_field:bool)->bool{ active_has_force_field }
/// The gizmo offset property binds directly to field strength.
pub fn offset_get(f:&ForceField)->f32{ f.strength }
pub fn offset_set(f:&mut ForceField, v:f32){ f.strength=v; }
#[cfg(test)] mod tests { use super::*;
 #[test] fn refresh_pos(){ let mut g=ForceFieldGroup::default(); g.setup(); let f=ForceField{location:Vec3::ZERO,z_axis:Vec3([0.0,0.0,1.0]),strength:2.5,selected:true,has_field:true}; g.refresh(&f); assert_eq!(g.gizmo.unwrap().location.0,[0.0,0.0,2.5]); }
}
