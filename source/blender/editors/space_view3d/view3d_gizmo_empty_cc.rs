//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_empty.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_empty.cc";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: theme colors and RNA matrix binding omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_empty_image",name:"Area Light Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_DEPTH_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const CAGE_SCALE: i32 = 1; // ED_GIZMO_CAGE_XFORM_FLAG_SCALE
#[derive(Clone,Debug)]
pub struct EmptyImage { pub location: Vec3, pub size: f32, pub image_offset: [f32;2], pub display_size: [f32;2], pub selected: bool, pub is_image: bool }
#[derive(Clone,Debug,Default)] pub struct EmptyGizmoGroup { pub gizmo: Option<Gizmo> }
impl EmptyGizmoGroup {
    pub fn setup(&mut self){ let mut gz=Gizmo::new("GIZMO_GT_cage_3d"); gz.transform_flags=CAGE_SCALE; gz.needs_undo=true; self.gizmo=Some(gz); }
    pub fn refresh(&mut self, e:&EmptyImage){
        if let Some(gz)=&mut self.gizmo { gz.hidden=!(e.selected&&e.is_image); gz.location=e.location; gz.scale_basis=e.size.max(0.001); } }
}
pub fn poll(active_is_empty_image:bool)->bool{ active_is_empty_image }
/// Matrix property: cage scale maps to empty size, cage translation to the
/// image offset in empty-local units.
pub fn prop_matrix_get(e:&EmptyImage)->([f32;2],f32){ (e.image_offset, e.size) }
pub fn prop_matrix_set(e:&mut EmptyImage, offset:[f32;2], size:f32){ e.image_offset=offset; e.size=size.max(0.001); }
pub fn image_corners(e:&EmptyImage)->[Vec3;4]{
    let (w,h)=(e.display_size[0]*e.size, e.display_size[1]*e.size);
    let (ox,oy)=(e.image_offset[0]*w, e.image_offset[1]*h);
    [e.location.add(Vec3([ox,oy,0.0])),e.location.add(Vec3([ox+w,oy,0.0])),e.location.add(Vec3([ox+w,oy+h,0.0])),e.location.add(Vec3([ox,oy+h,0.0]))] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn corners(){ let e=EmptyImage{location:Vec3::ZERO,size:2.0,image_offset:[-0.5,-0.5],display_size:[1.0,0.5],selected:true,is_image:true}; let c=image_corners(&e); assert_eq!(c[2].0,[1.0,0.5,0.0]); }
}
