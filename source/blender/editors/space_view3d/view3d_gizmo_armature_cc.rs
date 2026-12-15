//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_armature.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_armature.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: theme colors, RNA property binding and pose evaluation omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_armature_spline",name:"Armature Spline Widgets",flags:GGT_PERSISTENT|GGT_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const MOVE_RING_2D: i32 = 3; // ED_GIZMO_MOVE_STYLE_RING_2D
pub const BBONE_SCALE_BASIS: f32 = 0.06;
#[derive(Clone,Debug)]
pub struct BoneSpline { pub name: String, pub head: Vec3, pub tail: Vec3, pub bbone_segments: i32, pub offset_in: Vec3, pub offset_out: Vec3, pub selected: bool }
#[derive(Clone,Debug,Default)]
pub struct ArmatureGizmoGroup { pub gizmos: Vec<Gizmo>, pub bone_names: Vec<String> }
pub fn poll(has_active_armature_pose:bool, show_bbone:bool)->bool{ has_active_armature_pose && show_bbone }
impl ArmatureGizmoGroup {
    pub fn setup(&mut self){ self.gizmos.clear(); self.bone_names.clear(); }
    /// One ring gizmo per selected B-bone with segments > 1; offset property
    /// is bound through get/set callbacks onto the bone spline offsets.
    pub fn refresh(&mut self, bones:&[BoneSpline]){
        self.gizmos.clear(); self.bone_names.clear();
        for b in bones.iter().filter(|b| b.selected && b.bbone_segments>1) {
            let mut gz=Gizmo::new("GIZMO_GT_move_3d");
            gz.draw_style=MOVE_RING_2D; gz.scale_basis=BBONE_SCALE_BASIS; gz.needs_undo=true;
            gz.location=b.head.add(b.tail).scale(0.5);
            self.gizmos.push(gz); self.bone_names.push(b.name.clone());
        }
    }
}
pub fn bbone_offset_get(bone:&BoneSpline, is_out:bool)->Vec3{ if is_out {bone.offset_out} else {bone.offset_in} }
pub fn bbone_offset_set(bone:&mut BoneSpline, is_out:bool, value:Vec3){
    if is_out { bone.offset_out=value; } else { bone.offset_in=value; } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn refresh_filters(){ let bones=vec![BoneSpline{name:"a".into(),head:Vec3::ZERO,tail:Vec3([0.0,1.0,0.0]),bbone_segments:4,offset_in:Vec3::ZERO,offset_out:Vec3::ZERO,selected:true},BoneSpline{name:"b".into(),head:Vec3::ZERO,tail:Vec3::ZERO,bbone_segments:1,offset_in:Vec3::ZERO,offset_out:Vec3::ZERO,selected:true}];
  let mut g=ArmatureGizmoGroup::default(); g.refresh(&bones); assert_eq!(g.gizmos.len(),1); assert_eq!(g.bone_names[0],"a"); }
}
