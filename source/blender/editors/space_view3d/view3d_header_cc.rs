//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_header.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_header.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: UI layout rendering and notifier dispatch omitted";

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

pub const OPERATOR: OperatorDef = OperatorDef{idname:"VIEW3D_OT_toggle_matcap_flip",name:"Flip MatCap",description:"Flip MatCap",flags:0,poll:""};
pub const V3D_SHADING_MATCAP_FLIP_X: u32 = 1<<9;
pub const SCE_SELECT_VERTEX: u32 = 1<<0;
pub const SCE_SELECT_EDGE: u32 = 1<<1;
pub const SCE_SELECT_FACE: u32 = 1<<2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ObjectMode { Object, Edit, Sculpt, VertexPaint, WeightPaint, TexturePaint, ParticleEdit }
#[derive(Clone,Debug,Default)] pub struct Shading { pub flag:u32 }
#[derive(Clone,Debug,Default)] pub struct HeaderContext { pub has_view3d:bool, pub view_shading:Shading, pub scene_shading:Shading, pub active_mode:Option<ObjectMode>, pub edit_is_mesh:bool, pub selectmode:u32, pub use_paint_mask:bool, pub use_paint_mask_vertex:bool, pub has_pose_armature:bool, pub notifier:Option<&'static str> }
pub fn toggle_matcap_flip_exec(ctx:&mut HeaderContext)->OpStatus{
    if ctx.has_view3d { ctx.view_shading.flag^=V3D_SHADING_MATCAP_FLIP_X; ctx.notifier=Some("NC_SPACE|ND_SPACE_VIEW3D"); }
    else { ctx.scene_shading.flag^=V3D_SHADING_MATCAP_FLIP_X; ctx.notifier=Some("NC_SCENE|ND_RENDER_OPTIONS"); }
    OpStatus::Finished }
#[derive(Clone,Debug,PartialEq)] pub struct HeaderItem { pub operator:&'static str, pub icon:&'static str, pub depressed:bool, pub enum_value:u32 }
pub fn ui_template_edit_mode_selection(ctx:&HeaderContext)->Vec<HeaderItem>{
    if !ctx.edit_is_mesh { return Vec::new(); }
    vec![
        HeaderItem{operator:"MESH_OT_select_mode",icon:"ICON_VERTEXSEL",depressed:ctx.selectmode&SCE_SELECT_VERTEX!=0,enum_value:SCE_SELECT_VERTEX},
        HeaderItem{operator:"MESH_OT_select_mode",icon:"ICON_EDGESEL",depressed:ctx.selectmode&SCE_SELECT_EDGE!=0,enum_value:SCE_SELECT_EDGE},
        HeaderItem{operator:"MESH_OT_select_mode",icon:"ICON_FACESEL",depressed:ctx.selectmode&SCE_SELECT_FACE!=0,enum_value:SCE_SELECT_FACE},
    ] }
pub fn ui_template_paint_mode_selection(ctx:&HeaderContext)->Vec<&'static str>{
    match ctx.active_mode {
        Some(ObjectMode::Sculpt)|Some(ObjectMode::ParticleEdit)|None=>Vec::new(),
        Some(ObjectMode::TexturePaint)=>vec!["use_paint_mask"],
        _=>{ let mut v=vec!["use_paint_mask","use_paint_mask_vertex"]; if ctx.has_pose_armature {v.push("use_paint_bone_selection");} v }
    } }
pub fn is_paint_mode(m:Option<ObjectMode>)->bool{ matches!(m,Some(ObjectMode::Sculpt|ObjectMode::VertexPaint|ObjectMode::WeightPaint|ObjectMode::TexturePaint)) }
pub fn template_header3d_mode(ctx:&HeaderContext)->(Vec<HeaderItem>,Vec<&'static str>){
    let edit=ui_template_edit_mode_selection(ctx);
    let paint=if !ctx.edit_is_mesh && is_paint_mode(ctx.active_mode) { ui_template_paint_mode_selection(ctx) } else { Vec::new() };
    (edit,paint) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn flip_targets(){ let mut c=HeaderContext{has_view3d:true,..Default::default()}; toggle_matcap_flip_exec(&mut c); assert_ne!(c.view_shading.flag,0); assert_eq!(c.scene_shading.flag,0); }
 #[test] fn paint_items(){ let c=HeaderContext{active_mode:Some(ObjectMode::WeightPaint),has_pose_armature:true,..Default::default()}; assert_eq!(ui_template_paint_mode_selection(&c).len(),3); }
}
