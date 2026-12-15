//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_preselect.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_preselect.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: theme color lookup omitted";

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

pub const ELEM_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_mesh_preselect_elem",name:"Mesh Preselect Element",flags:GGT_TOOL_FALLBACK_KEYMAP|GGT_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const EDGERING_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_mesh_preselect_edgering",name:"Mesh Preselect Edge Ring",flags:GGT_TOOL_FALLBACK_KEYMAP|GGT_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
#[derive(Clone,Debug)] pub struct GizmoGroupPreSelElem { pub gizmo: Gizmo }
#[derive(Clone,Debug)] pub struct GizmoGroupPreSelEdgeRing { pub gizmo: Gizmo }
pub fn setup_elem()->GizmoGroupPreSelElem{ GizmoGroupPreSelElem{gizmo:Gizmo::new("GIZMO_GT_mesh_preselect_elem_3d")} }
pub fn setup_edgering()->GizmoGroupPreSelEdgeRing{ GizmoGroupPreSelEdgeRing{gizmo:Gizmo::new("GIZMO_GT_mesh_preselect_edgering_3d")} }
pub fn poll(tool_uses_preselect:bool)->bool{ tool_uses_preselect }
#[cfg(test)] mod tests { use super::*;
 #[test] fn groups(){ assert_eq!(setup_elem().gizmo.type_idname,"GIZMO_GT_mesh_preselect_elem_3d"); assert_eq!(EDGERING_GROUP.flags&GGT_3D,GGT_3D); }
}
