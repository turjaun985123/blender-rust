//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_weighted_normal.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_weighted_normal.cc";
pub const ORIGINAL_LINES: u32 = 632;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a); if l>1e-12{vscale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];let q=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];if w.abs()>1e-12{vscale(q,1.0/w)}else{q}}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn set_weight(&mut self,vert:usize,group:u32,w:f32){if self.deform.len()<=vert{self.deform.resize(vert+1,Vec::new());}let d=&mut self.deform[vert];if let Some(e)=d.iter_mut().find(|(i,_)|*i==group){e.1=w;}else{d.push((group,w));}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0,0.0,0.0];}let mut n=[0.0f32;3];for i in 0..f.len(){let a=self.positions[f[i]];let b=self.positions[f[(i+1)%f.len()]];n=vadd(n,vcross(a,b));}vnorm(n)}
 pub fn face_area(&self,f:&[usize])->f32{if f.len()<3{return 0.0;}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}0.5*vlen(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=vscale(self.face_normal(f),self.face_area(f));for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{OnlyDeform,Constructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_NO_USER_ADD:u32=1<<8;
pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub type_id:i32,pub kind:ModifierKind,pub flags:u32,pub properties:&'static[&'static str],pub depends_on_time:bool}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"WeightedNormal",name:"Weighted Normal",struct_name:"WeightedNormalModifierData",type_id:54,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,properties:&["mode","weight","thresh","keep_sharp","use_face_influence","vertex_group","invert_vertex_group"],depends_on_time:false};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Face=0,Angle=1,FaceAngle=2}
pub const FLAG_KEEP_SHARP:i8=1<<0;pub const FLAG_INVERT_VGROUP:i8=1<<1;pub const FLAG_FACE_INFLUENCE:i8=1<<2;
pub const FACEWEIGHT_LAYER_ID:&str="__mod_weightednormals_faceweight";
#[derive(Clone,Debug)] pub struct WeightedNormalModifierData{pub defgrp_name:String,pub mode:Mode,pub flag:i8,pub weight:i16,pub thresh:f32}
impl Default for WeightedNormalModifierData{fn default()->Self{Self{defgrp_name:String::new(),mode:Mode::Face,flag:0,weight:50,thresh:0.01}}}
#[derive(Clone,Copy,Debug)] pub struct ModePair{pub value:f32,pub index:usize}
pub fn modepair_cmp_by_val_inverse(a:&ModePair,b:&ModePair)->std::cmp::Ordering{
 b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal)}
pub fn corner_angle(mesh:&Mesh,f:&[usize],corner:usize)->f32{
 let v=f[corner];let prev=f[(corner+f.len()-1)%f.len()];let next=f[(corner+1)%f.len()];
 let a=vnorm(vsub(mesh.positions[prev],mesh.positions[v]));
 let b=vnorm(vsub(mesh.positions[next],mesh.positions[v]));
 vdot(a,b).clamp(-1.0,1.0).acos()}
pub fn face_weight(mesh:&Mesh,f:&[usize],corner:usize,d:&WeightedNormalModifierData,face_strength:i32)->f32{
 let area=mesh.face_area(f);
 let w=match d.mode{Mode::Face=>area,Mode::Angle=>corner_angle(mesh,f,corner),
  Mode::FaceAngle=>area*corner_angle(mesh,f,corner)};
 let influence=if d.flag&FLAG_FACE_INFLUENCE!=0{(face_strength.max(0)+1) as f32}else{1.0};
 w*influence}
/// Weighted corner normals. Faces below the area threshold (relative to
/// the largest face) are ignored unless keep-sharp splits by smoothing
/// groups, represented here by `face_strength` discontinuities.
pub fn modify_mesh(d:&WeightedNormalModifierData,mesh:&Mesh,face_strengths:&[i32])->Mesh{
 let mut out=mesh.clone();
 let max_area=mesh.faces.iter().map(|f|mesh.face_area(f)).fold(0.0f32,f32::max);
 let group=mesh.group_index(&d.defgrp_name);
 // Accumulate per-vertex, split by strength when keep_sharp.
 let mut acc:Vec<Vec<(i32,Vec3)>>=vec![Vec::new();mesh.positions.len()];
 for (fi,f) in mesh.faces.iter().enumerate(){
  let area=mesh.face_area(f);
  if max_area>0.0&&area<max_area*d.thresh{continue;}
  let strength=face_strengths.get(fi).copied().unwrap_or(0);
  let n=mesh.face_normal(f);
  for (ci,&v) in f.iter().enumerate(){
   let w=face_weight(mesh,f,ci,d,strength);
   let key=if d.flag&FLAG_KEEP_SHARP!=0{strength}else{0};
   let entry=&mut acc[v];
   if let Some(e)=entry.iter_mut().find(|e|e.0==key){e.1=vadd(e.1,vscale(n,w));}
   else{entry.push((key,vscale(n,w)));}}}
 let blend=(d.weight as f32/100.0).clamp(0.0,1.0);
 out.corner_normals.clear();
 for (fi,f) in mesh.faces.iter().enumerate(){
  let strength=face_strengths.get(fi).copied().unwrap_or(0);
  let key=if d.flag&FLAG_KEEP_SHARP!=0{strength}else{0};
  for &v in f{
   let weighted=acc[v].iter().find(|e|e.0==key).map(|e|vnorm(e.1)).unwrap_or_else(||mesh.face_normal(f));
   let mut w=mesh.weight(v,group);
   if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
   let base=mesh.corner_normals.get(out.corner_normals.len()).copied().unwrap_or(weighted);
   let mixed=vnorm(vlerp(base,weighted,blend*w));
   out.corner_normals.push(if vlen(mixed)>0.0{mixed}else{weighted});}}
 out}
#[cfg(test)] mod tests{use super::*;
#[test] fn flat_quad_normal(){let m=Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],faces:vec![vec![0,1,2,3]],..Default::default()};
 let o=modify_mesh(&WeightedNormalModifierData::default(),&m,&[]);
 assert!((o.corner_normals[0][2]-1.0).abs()<1e-5);}
#[test] fn defaults(){let d=WeightedNormalModifierData::default();assert_eq!(d.weight,50);assert_eq!(d.thresh,0.01);}}

