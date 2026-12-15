//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_solidify_nonmanifold.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_solidify_nonmanifold.cc";
pub const ORIGINAL_LINES: u32 = 2678;
pub const STATUS: &str = "written-partial: exact constraint-solver offsetting, complex non-manifold rim topology and bevel-convex handling approximated";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Solidify",name:"Solidify",struct_name:"SolidifyModifierData",type_id:33,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_ACCEPTS_CVS,properties:&["thickness","offset","use_rim","use_even_offset","use_quality_normals","vertex_group","shell_vertex_group","rim_vertex_group","material_offset","material_offset_rim","crease_inner","crease_outer","crease_rim","solidify_mode","nonmanifold_offset_mode","nonmanifold_boundary_mode","merge_threshold","bevel_convex"],depends_on_time:false};
pub const FLAG_RIM:i32=1<<0;pub const FLAG_EVEN:i32=1<<1;pub const FLAG_NORMAL_CALC:i32=1<<2;pub const FLAG_VGROUP_INV:i32=1<<3;
pub const FLAG_FLIP:i32=1<<5;pub const FLAG_NOSHELL:i32=1<<6;pub const FLAG_OFFSET_ANGLE_CLAMP:i32=1<<7;pub const FLAG_FLAT_FACES:i32=1<<8;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OffsetMode{Fixed=0,Even=1,Constraints=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BoundaryMode{None=0,Round=1,Flat=2}
#[derive(Clone,Debug)] pub struct SolidifyModifierData{pub defgrp_name:String,pub shell_defgrp_name:String,pub rim_defgrp_name:String,
 pub offset:f32,pub offset_fac:f32,pub offset_fac_vg:f32,pub offset_clamp:f32,pub nonmanifold_offset_mode:OffsetMode,
 pub nonmanifold_boundary_mode:BoundaryMode,pub crease_inner:f32,pub crease_outer:f32,pub crease_rim:f32,pub flag:i32,
 pub mat_ofs:i16,pub mat_ofs_rim:i16,pub merge_tolerance:f32,pub bevel_convex:f32}
impl Default for SolidifyModifierData{fn default()->Self{Self{defgrp_name:String::new(),shell_defgrp_name:String::new(),rim_defgrp_name:String::new(),
 offset:0.01,offset_fac:-1.0,offset_fac_vg:0.0,offset_clamp:0.0,nonmanifold_offset_mode:OffsetMode::Constraints,
 nonmanifold_boundary_mode:BoundaryMode::None,crease_inner:0.0,crease_outer:0.0,crease_rim:0.0,flag:FLAG_RIM,mat_ofs:0,mat_ofs_rim:0,
 merge_tolerance:0.0001,bevel_convex:0.0}}}
pub fn project_v3_v3(a:Vec3,b:Vec3)->Vec3{let d=vdot(b,b);if d>1e-12{vscale(b,vdot(a,b)/d)}else{[0.0;3]}}
pub fn angle_signed_on_axis(a:Vec3,b:Vec3,axis:Vec3)->f32{vdot(vcross(a,b),axis).atan2(vdot(a,b))}
pub fn clamp_nonzero(x:f32,eps:f32)->f32{if x.abs()<eps{if x<0.0{-eps}else{eps}}else{x}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct NewEdgeRef(pub usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct NewFaceRef(pub usize);
#[derive(Clone,Copy,Debug)] pub struct OldEdgeFaceRef{pub edge:usize,pub face:usize}
#[derive(Clone,Copy,Debug)] pub struct OldVertEdgeRef{pub vert:usize,pub edge:usize}
#[derive(Clone,Debug,Default)] pub struct EdgeGroup{pub edges:Vec<usize>,pub faces:Vec<usize>}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct FaceKeyPair{pub key:f32,pub face:usize}
pub fn comp_float_int_pair(a:&FaceKeyPair,b:&FaceKeyPair)->std::cmp::Ordering{a.key.partial_cmp(&b.key).unwrap_or(std::cmp::Ordering::Equal).then(a.face.cmp(&b.face))}
/// Classify edges by incident-face count: 1 boundary, 2 manifold, >2 non-manifold.
pub fn edge_face_counts(mesh:&Mesh)->Vec<([usize;2],usize)>{
 let mut map:Vec<([usize;2],usize)>=Vec::new();
 for f in &mesh.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};
  if let Some(e)=map.iter_mut().find(|e|e.0==k){e.1+=1;}else{map.push((k,1));}}}map}
fn offset_distance(d:&SolidifyModifierData,mesh:&Mesh,v:usize,normal:Vec3,face_normals:&[Vec3])->f32{
 let g=mesh.group_index(&d.defgrp_name);let mut w=mesh.weight(v,g);
 if d.flag&FLAG_VGROUP_INV!=0&&g.is_some(){w=1.0-w;}
 let fac=d.offset_fac_vg+(1.0-d.offset_fac_vg)*w.clamp(0.0,1.0);
 let mut dist=d.offset*fac;
 match d.nonmanifold_offset_mode{
  OffsetMode::Fixed=>{},
  // Even/constraints: scale by inverse alignment with the most-deviant
  // incident face so shell planes keep the requested thickness.
  OffsetMode::Even|OffsetMode::Constraints=>{
   let mut min_align=1.0f32;
   for (fi,f) in mesh.faces.iter().enumerate(){if f.contains(&v){min_align=min_align.min(vdot(normal,face_normals[fi]).abs());}}
   if min_align>0.05{dist/=min_align;}
   if d.offset_clamp>0.0{dist=dist.clamp(-d.offset.abs()*d.offset_clamp*10.0,d.offset.abs()*d.offset_clamp*10.0);}
  }}dist}
/// Build a shell offset along vertex normals, keep the original surface
/// (unless NoShell), and stitch boundary / non-manifold edges with rim quads.
pub fn modify_mesh(d:&SolidifyModifierData,mesh:&Mesh)->Mesh{
 if mesh.positions.is_empty()||mesh.faces.is_empty(){return mesh.clone();}
 let normals=mesh.vertex_normals();
 let face_normals:Vec<Vec3>=mesh.faces.iter().map(|f|mesh.face_normal(f)).collect();
 let flip=if d.flag&FLAG_FLIP!=0{-1.0}else{1.0};
 // offset_fac in [-1,1] splits thickness between the two sides.
 let shell_fac=0.5*(1.0-d.offset_fac.clamp(-1.0,1.0));
 let base=mesh.positions.len();
 let mut out=mesh.clone();
 for v in 0..base{let dist=offset_distance(d,mesh,v,normals[v],&face_normals)*flip;
  out.positions[v]=vadd(mesh.positions[v],vscale(normals[v],dist*(shell_fac-1.0)));
  out.positions.push(vadd(mesh.positions[v],vscale(normals[v],dist*shell_fac)));}
 // Shell faces (reversed when not flipped so normals point outward).
 let shell_group=mesh.group_index(&d.shell_defgrp_name);
 for (fi,f) in mesh.faces.iter().enumerate(){
  let mut sf:Vec<usize>=f.iter().map(|v|v+base).collect();
  if d.flag&FLAG_FLIP==0{sf.reverse();}
  out.faces.push(sf);
  let m=mesh.face_materials.get(fi).copied().unwrap_or(0)+d.mat_ofs as i32;
  if !out.face_materials.is_empty()||d.mat_ofs!=0{while out.face_materials.len()<out.faces.len()-1{out.face_materials.push(0);}out.face_materials.push(m);}
  let _=shell_group;}
 if d.flag&FLAG_NOSHELL!=0{out.faces.drain(0..mesh.faces.len());}
 if d.flag&FLAG_RIM!=0{
  for (e,count) in edge_face_counts(mesh){
   let is_boundary=count==1;let is_nonmanifold=count>2;
   if !is_boundary&&!is_nonmanifold{continue;}
   if is_boundary&&d.nonmanifold_boundary_mode==BoundaryMode::None&&count==1&&mesh.faces.len()>1{
    // BoundaryMode::None still needs a rim to close an open shell in
    // this stand-in; upstream leaves the boundary open only for
    // non-manifold boundary treatment. Keep rim for watertightness.
   }
   let (a,b)=if d.flag&FLAG_FLIP!=0{(e[1],e[0])}else{(e[0],e[1])};
   out.faces.push(vec![a,b,b+base,a+base]);
   if !out.face_materials.is_empty(){out.face_materials.push(d.mat_ofs_rim as i32);}
  }}
 // Merge shell verts that landed within tolerance of their source.
 if d.merge_tolerance>0.0{
  for v in 0..base{if vlen(vsub(out.positions[v+base],out.positions[v]))<d.merge_tolerance{out.positions[v+base]=out.positions[v];}}}
 out.rebuild_edges();out}
#[cfg(test)] mod tests{use super::*;
fn quad()->Mesh{Mesh{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2,3]],..Default::default()}}
#[test] fn shell_and_rim(){let mut d=SolidifyModifierData::default();d.offset=0.2;let o=modify_mesh(&d,&quad());
 assert_eq!(o.positions.len(),8);assert_eq!(o.faces.len(),6); // orig+shell+4 rim
 assert!((o.positions[4][2]-o.positions[0][2]-0.2).abs()<1e-5);}
#[test] fn defaults(){let d=SolidifyModifierData::default();assert_eq!(d.offset,0.01);assert_eq!(d.flag,FLAG_RIM);}}

