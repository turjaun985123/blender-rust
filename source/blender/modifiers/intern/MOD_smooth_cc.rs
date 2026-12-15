//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_smooth.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_smooth.cc";
pub const ORIGINAL_LINES: u32 = 242;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Smooth",name:"Smooth",struct_name:"SmoothModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_SMOOTH",properties:&["factor","repeat","vertex_group","use_x","use_y","use_z","invert_vertex_group"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
// DNA SmoothModifierFlag: X=1<<1,Y=1<<2,Z=1<<3 (verified), invert follows.
pub const FLAG_X:i32=1<<1; pub const FLAG_Y:i32=1<<2; pub const FLAG_Z:i32=1<<3; pub const FLAG_INVERT_VGROUP:i32=1<<4;
#[derive(Clone,Debug)] pub struct SmoothModifierData{pub fac:f32,pub defgrp_name:String,pub flag:i32,pub repeat:i16}
impl Default for SmoothModifierData{fn default()->Self{Self{fac:0.5,defgrp_name:String::new(),flag:FLAG_X|FLAG_Y|FLAG_Z,repeat:1}}}
pub fn is_disabled(d:&SmoothModifierData)->bool{d.fac==0.0||d.repeat<=0}
/// Laplacian smoothing: each vert moves toward the mean of its edge
/// neighbours by fac*weight, per enabled axis, `repeat` times. Neighbour
/// means use the positions at the start of each repeat (Jacobi), matching
/// upstream's double-buffered sweep.
pub fn deform_verts(d:&SmoothModifierData,mesh:&Mesh,positions:&mut[Vec3]){
 if is_disabled(d){return;}
 let group=mesh.group_index(&d.defgrp_name);
 let mut neighbours:Vec<Vec<usize>>=vec![Vec::new();positions.len()];
 for e in &mesh.edges{if e[0]<positions.len()&&e[1]<positions.len(){neighbours[e[0]].push(e[1]);neighbours[e[1]].push(e[0]);}}
 for _ in 0..d.repeat{
  let src:Vec<Vec3>=positions.to_vec();
  for i in 0..positions.len(){
   if neighbours[i].is_empty(){continue;}
   let mut mean=[0.0f32;3];
   for &n in &neighbours[i]{mean=vadd(mean,src[n]);}
   mean=vscale(mean,1.0/neighbours[i].len() as f32);
   let mut w=mesh.weight(i,group); if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
   let f=(d.fac*w).clamp(-1.0,1.0);
   for axis in 0..3{
    let enabled=match axis{0=>d.flag&FLAG_X!=0,1=>d.flag&FLAG_Y!=0,_=>d.flag&FLAG_Z!=0};
    if enabled{positions[i][axis]=src[i][axis]+(mean[axis]-src[i][axis])*f;}
   }
  }
 }
}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("smooth","Smooth",&["factor","repeat","vertex_group","invert_vertex_group","use_x","use_y","use_z"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=SmoothModifierData::default();assert_eq!(d.fac,0.5);assert_eq!(d.repeat,1);}
 #[test] fn pulls_to_neighbours(){let m=Mesh{positions:vec![[0.0;3],[2.0,0.0,0.0]],edges:vec![[0,1]],..Default::default()};
  let mut p=m.positions.clone();deform_verts(&SmoothModifierData::default(),&m,&mut p);
  assert_eq!(p[0][0],1.0);assert_eq!(p[1][0],1.0);}}
