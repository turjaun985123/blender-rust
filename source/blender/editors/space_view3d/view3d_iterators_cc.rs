// Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_iterators.cc` (write-only conversion).
// Self-contained: local stand-in types model the operator/gizmo logic;
// live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_iterators.cc";
pub const ORIGINAL_LINES: u32 = 898;
pub const STATUS: &str = "written-partial: depsgraph-evaluated mesh/bmesh traversal and object matrix handling omitted";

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

#[derive(Clone,Copy,Debug)]
pub struct Projector { pub view_rot:[[f32;3];3], pub ofs:Vec3, pub dist:f32, pub region:[f32;2], pub persp:bool }
impl Projector {
    pub fn project(&self, co:Vec3)->[f32;3]{
        let p=co.sub(self.ofs);
        let x=self.view_rot[0][0]*p.0[0]+self.view_rot[0][1]*p.0[1]+self.view_rot[0][2]*p.0[2];
        let y=self.view_rot[1][0]*p.0[0]+self.view_rot[1][1]*p.0[1]+self.view_rot[1][2]*p.0[2];
        let z=self.view_rot[2][0]*p.0[0]+self.view_rot[2][1]*p.0[1]+self.view_rot[2][2]*p.0[2];
        let depth=(self.dist-z).max(0.001);
        let s=if self.persp { self.region[1]*0.5/depth } else { self.region[1]*0.5/self.dist.max(0.001) };
        [self.region[0]*0.5+x*s, self.region[1]*0.5+y*s, depth] }
}
pub const CLIP_PLANE_COUNT: usize = 6;
/// Content clip planes from the view clip flag: returns plane count used.
pub fn content_planes_from_clip_flag(clip_flag:u32, planes:&mut [[f32;4];6])->i32{
    let mut n=0;
    for i in 0..6 { if clip_flag&(1<<i)!=0 { planes[n as usize]=[0.0,0.0,0.0,0.0]; planes[n as usize][i%3]=if i<3 {1.0} else {-1.0}; n+=1; } }
    n }
pub fn point_clipped(co:Vec3, planes:&[[f32;4]])->bool{
    planes.iter().any(|p| p[0]*co.0[0]+p[1]*co.0[1]+p[2]*co.0[2]+p[3] < 0.0) }
/// Project a segment, clipping against content planes (Liang-Barsky style
/// parameter clipping). Returns screen endpoints when any part is visible.
pub fn project_segment_to_screen(proj:&Projector, a:Vec3, b:Vec3, planes:&[[f32;4]])->Option<([f32;2],[f32;2])>{
    let (mut t0, mut t1)=(0.0f32,1.0f32);
    let d=b.sub(a);
    for p in planes {
        let da=p[0]*a.0[0]+p[1]*a.0[1]+p[2]*a.0[2]+p[3];
        let dd=p[0]*d.0[0]+p[1]*d.0[1]+p[2]*d.0[2];
        if dd.abs()<1e-8 { if da<0.0 { return None; } }
        else { let t=-da/dd; if dd>0.0 { t0=t0.max(t); } else { t1=t1.min(t); } if t0>t1 { return None; } }
    }
    let pa=a.add(d.scale(t0)); let pb=a.add(d.scale(t1));
    let sa=proj.project(pa); let sb=proj.project(pb);
    Some(([sa[0],sa[1]],[sb[0],sb[1]])) }
#[derive(Clone,Debug,Default)] pub struct MeshData { pub verts:Vec<Vec3>, pub edges:Vec<[usize;2]>, pub faces:Vec<Vec<usize>>, pub vert_select:Vec<bool>, pub edge_select:Vec<bool>, pub face_select:Vec<bool> }
pub fn foreach_screen_vert<F:FnMut(usize,[f32;2])>(proj:&Projector, mesh:&MeshData, only_selected:bool, mut f:F){
    for (i,v) in mesh.verts.iter().enumerate() {
        if only_selected && !mesh.vert_select.get(i).cloned().unwrap_or(false) { continue; }
        let s=proj.project(*v); f(i,[s[0],s[1]]); } }
pub fn meshobject_foreach_screen_vert<F:FnMut(usize,[f32;2])>(proj:&Projector, object_verts:&[Vec3], mut f:F){
    for (i,v) in object_verts.iter().enumerate() { let s=proj.project(*v); f(i,[s[0],s[1]]); } }
pub fn foreach_screen_edge<F:FnMut(usize,[f32;2],[f32;2])>(proj:&Projector, mesh:&MeshData, mut f:F){
    for (i,e) in mesh.edges.iter().enumerate() {
        if let (Some(a),Some(b))=(mesh.verts.get(e[0]),mesh.verts.get(e[1])) {
            let sa=proj.project(*a); let sb=proj.project(*b); f(i,[sa[0],sa[1]],[sb[0],sb[1]]); } } }
pub fn foreach_screen_edge_clip_bb<F:FnMut(usize,[f32;2],[f32;2])>(proj:&Projector, mesh:&MeshData, planes:&[[f32;4]], mut f:F){
    for (i,e) in mesh.edges.iter().enumerate() {
        if let (Some(a),Some(b))=(mesh.verts.get(e[0]),mesh.verts.get(e[1])) {
            if let Some((sa,sb))=project_segment_to_screen(proj,*a,*b,planes) { f(i,sa,sb); } } } }
pub fn foreach_screen_face<F:FnMut(usize,[f32;2])>(proj:&Projector, mesh:&MeshData, mut f:F){
    for (i,face) in mesh.faces.iter().enumerate() {
        if face.is_empty(){continue;}
        let mut c=Vec3::ZERO; for idx in face { if let Some(v)=mesh.verts.get(*idx){ c=c.add(*v); } }
        let s=proj.project(c.scale(1.0/face.len() as f32)); f(i,[s[0],s[1]]); } }
pub fn nurbs_foreach_screen_vert<F:FnMut(usize,[f32;2])>(proj:&Projector, control_points:&[Vec3], f:F){ meshobject_foreach_screen_vert(proj,control_points,f) }
pub fn lattice_foreach_screen_vert<F:FnMut(usize,[f32;2])>(proj:&Projector, points:&[Vec3], f:F){ meshobject_foreach_screen_vert(proj,points,f) }
#[derive(Clone,Debug)] pub struct MetaBallElem { pub co:Vec3, pub radius:f32 }
pub fn mball_foreach_screen_elem<F:FnMut(usize,[f32;2],f32)>(proj:&Projector, elems:&[MetaBallElem], mut f:F){
    for (i,e) in elems.iter().enumerate() { let s=proj.project(e.co); f(i,[s[0],s[1]],e.radius); } }
#[derive(Clone,Debug)] pub struct Bone { pub name:String, pub head:Vec3, pub tail:Vec3, pub selected:bool }
pub fn armature_foreach_screen_bone<F:FnMut(usize,[f32;2],[f32;2])>(proj:&Projector, bones:&[Bone], mut f:F){
    for (i,b) in bones.iter().enumerate() { let a=proj.project(b.head); let t=proj.project(b.tail); f(i,[a[0],a[1]],[t[0],t[1]]); } }
pub fn pose_foreach_screen_bone<F:FnMut(usize,[f32;2],[f32;2])>(proj:&Projector, bones:&[Bone], only_selected:bool, mut f:F){
    for (i,b) in bones.iter().enumerate() { if only_selected&&!b.selected{continue;} let a=proj.project(b.head); let t=proj.project(b.tail); f(i,[a[0],a[1]],[t[0],t[1]]); } }
#[cfg(test)] mod tests { use super::*;
 fn proj()->Projector{ Projector{view_rot:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],ofs:Vec3::ZERO,dist:10.0,region:[800.0,600.0],persp:false} }
 #[test] fn iterators(){ let mesh=MeshData{verts:vec![Vec3::ZERO,Vec3([1.0,0.0,0.0])],edges:vec![[0,1]],faces:vec![vec![0,1]],..Default::default()};
   let mut n=0; foreach_screen_vert(&proj(),&mesh,false,|_,_|n+=1); assert_eq!(n,2);
   let mut e=0; foreach_screen_edge(&proj(),&mesh,|_,_,_|e+=1); assert_eq!(e,1); }
 #[test] fn segment_clip(){ let planes=[[1.0,0.0,0.0,0.0]]; assert!(project_segment_to_screen(&proj(),Vec3([-1.0,0.0,0.0]),Vec3([1.0,0.0,0.0]),&planes).is_some());
   assert!(project_segment_to_screen(&proj(),Vec3([-2.0,0.0,0.0]),Vec3([-1.0,0.0,0.0]),&planes).is_none()); }
}
