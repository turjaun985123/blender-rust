//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_navigate_type.cc";
pub const ORIGINAL_LINES: u32 = 375;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing and theme axis colors omitted";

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

pub const TYPE_IDNAME: &str = "VIEW3D_GT_navigate_rotate";
#[derive(Clone,Copy,Debug)]
pub struct AxisPart { pub axis: usize, pub sign: f32, pub screen_pos: [f32;2], pub depth: f32, pub radius: f32 }
/// Project the six axis ends through a view rotation (rows = view axes).
pub fn axis_parts(view_rot:[[f32;3];3], center:[f32;2], scale:f32)->Vec<AxisPart>{
    let mut parts=Vec::new();
    for axis in 0..3 { for sign in [1.0f32,-1.0] {
        let mut v=[0.0f32;3]; v[axis]=sign;
        let x=view_rot[0][0]*v[0]+view_rot[0][1]*v[1]+view_rot[0][2]*v[2];
        let y=view_rot[1][0]*v[0]+view_rot[1][1]*v[1]+view_rot[1][2]*v[2];
        let z=view_rot[2][0]*v[0]+view_rot[2][1]*v[1]+view_rot[2][2]*v[2];
        parts.push(AxisPart{axis,sign,screen_pos:[center[0]+x*scale,center[1]+y*scale],depth:z,radius:scale*0.22});
    } }
    parts.sort_by(|a,b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
    parts }
pub fn fading_color(view:[f32;4], axis:[f32;4], depth:f32)->[f32;4]{
    let t=((depth+1.0)*0.25)+0.5; interp(view,axis,clamp(t,0.0,1.0)) }
pub fn middle_color(view:[f32;4], axis:[f32;4])->[f32;4]{ interp(view,axis,0.75) }
pub fn negative_color(axis:[f32;4])->[f32;4]{ interp([1.0,1.0,1.0,1.0],axis,0.5) }
pub fn interp(a:[f32;4],b:[f32;4],t:f32)->[f32;4]{ [a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t,a[3]+(b[3]-a[3])*t] }
/// Hit test: nearest axis end within its radius wins; returns part index
/// in the sorted draw order or -1.
pub fn test_select(parts:&[AxisPart], mval:[f32;2])->i32{
    let mut best=-1; let mut best_d=f32::MAX;
    for (i,p) in parts.iter().enumerate() {
        let d=((p.screen_pos[0]-mval[0]).powi(2)+(p.screen_pos[1]-mval[1]).powi(2)).sqrt();
        if d<=p.radius && d<best_d { best_d=d; best=i as i32; }
    } best }
pub fn cursor_get()->&'static str{ "CURSOR_DEFAULT" }
pub fn screen_bounds(center:[f32;2], scale:f32)->[f32;4]{ [center[0]-scale,center[1]-scale,center[0]+scale,center[1]+scale] }
#[derive(Clone,Debug)] pub struct NavigateRotateType { pub idname:&'static str, pub draw:&'static str, pub test_select:&'static str, pub cursor:&'static str, pub setup:&'static str }
pub fn gizmo_type()->NavigateRotateType{ NavigateRotateType{idname:TYPE_IDNAME,draw:"gizmo_axis_draw",test_select:"gizmo_axis_test_select",cursor:"gizmo_axis_cursor_get",setup:"gizmo_axis_setup"} }
pub fn setup(gz:&mut Gizmo){ gz.scale_basis=GIZMO_SCALE_DEFAULT; }
pub const GIZMO_SCALE_DEFAULT: f32 = 40.0;
#[cfg(test)] mod tests { use super::*;
 #[test] fn parts_sorted(){ let p=axis_parts([[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],[100.0,100.0],40.0); assert_eq!(p.len(),6); assert!(p[0].depth<=p[5].depth); assert_eq!(test_select(&p,[140.0,100.0]),5.min(5)); }
}
