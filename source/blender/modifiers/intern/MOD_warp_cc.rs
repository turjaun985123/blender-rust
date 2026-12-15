//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_warp.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_warp.cc";
pub const ORIGINAL_LINES: u32 = 506;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Warp",name:"Warp",struct_name:"WarpModifierData",type_id:35,kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,properties:&["object_from","bone_from","object_to","bone_to","vertex_group","invert_vertex_group","strength","falloff_type","falloff_radius","use_volume_preserve","texture"],depends_on_time:true};
pub const FLAG_VOLUME_PRESERVE:i8=1<<0;pub const FLAG_INVERT_VGROUP:i8=1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Falloff{None=0,Curve=1,Sharp=2,Smooth=3,Root=4,Linear=5,Const=6,Sphere=7,InvSquare=8}
#[derive(Clone,Debug)] pub struct WarpModifierData{pub texture:Option<String>,pub object_from:Option<String>,pub object_to:Option<String>,
 pub bone_from:String,pub bone_to:String,pub curve:Vec<(f32,f32)>,pub defgrp_name:String,pub strength:f32,
 pub falloff_radius:f32,pub flag:i8,pub falloff_type:Falloff}
impl Default for WarpModifierData{fn default()->Self{Self{texture:None,object_from:None,object_to:None,bone_from:String::new(),
 bone_to:String::new(),curve:vec![(0.0,0.0),(1.0,1.0)],defgrp_name:String::new(),strength:1.0,falloff_radius:1.0,flag:0,falloff_type:Falloff::Smooth}}}
pub fn falloff_factor(kind:Falloff,fac:f32,curve:&[(f32,f32)])->f32{
 match kind{Falloff::None|Falloff::Const=>1.0,Falloff::Sharp=>fac*fac,
  Falloff::Smooth=>3.0*fac*fac-2.0*fac*fac*fac,Falloff::Root=>fac.max(0.0).sqrt(),
  Falloff::Linear=>fac,Falloff::Sphere=>(2.0*fac-fac*fac).max(0.0).sqrt(),
  Falloff::InvSquare=>fac*(2.0-fac),
  Falloff::Curve=>{
   if curve.is_empty(){fac}else if fac<=curve[0].0{curve[0].1}
   else{let mut r=curve[curve.len()-1].1;
    for w in curve.windows(2){if fac>=w[0].0&&fac<=w[1].0{
     let t=if (w[1].0-w[0].0).abs()>1e-9{(fac-w[0].0)/(w[1].0-w[0].0)}else{0.0};
     r=w[0].1+(w[1].1-w[0].1)*t;break;}}r}}}}
fn mat_inverse(m:&Mat4)->Option<Mat4>{
 // Gauss-Jordan on augmented matrix (column-major storage).
 let mut a=[[0.0f64;8];4];
 for r in 0..4{for c in 0..4{a[r][c]=m[c][r] as f64;}a[r][4+r]=1.0;}
 for col in 0..4{
  let pivot=(col..4).max_by(|&x,&y|a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap_or(std::cmp::Ordering::Equal))?;
  if a[pivot][col].abs()<1e-12{return None;}
  a.swap(col,pivot);let div=a[col][col];
  for j in 0..8{a[col][j]/=div;}
  for r in 0..4{if r!=col{let f=a[r][col];for j in 0..8{a[r][j]-=f*a[col][j];}}}}
 let mut out=IDENTITY;for r in 0..4{for c in 0..4{out[c][r]=a[r][4+c] as f32;}}Some(out)}
fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.0f32;4];4];
 for c in 0..4{for r in 0..4{o[c][r]=(0..4).map(|k|a[k][r]*b[c][k]).sum();}}o}
/// Warp verts by mat_to * inverse(mat_from), blended by falloff around
/// the from-origin, vertex-group weight, strength and texture factor.
pub fn deform_verts<F:Fn(usize,Vec3)->f32>(d:&WarpModifierData,mesh:&Mesh,positions:&mut[Vec3],
 mat_from:&Mat4,mat_to:&Mat4,texture_factor:F){
 let inv_from=match mat_inverse(mat_from){Some(m)=>m,None=>return};
 let mut mat_final=mat_mul(&inv_from,mat_to);
 let mut strength=d.strength;
 if strength<0.0{strength=-strength;
  if let Some(inv)=mat_inverse(&mat_final){let loc=[mat_final[3][0],mat_final[3][1],mat_final[3][2]];
   mat_final=inv;mat_final[3][0]=-loc[0];mat_final[3][1]=-loc[1];mat_final[3][2]=-loc[2];}}
 let from_origin=[mat_from[3][0],mat_from[3][1],mat_from[3][2]];
 let group=mesh.group_index(&d.defgrp_name);
 for (i,co) in positions.iter_mut().enumerate(){
  let fac=if d.falloff_type==Falloff::None{1.0}else{
   let dist=vlen(vsub(*co,from_origin));
   if dist>=d.falloff_radius||d.falloff_radius<=0.0{continue;}
   (d.falloff_radius-dist)/d.falloff_radius};
  let mut weight=strength;
  if group.is_some(){let mut w=mesh.weight(i,group);
   if d.flag&FLAG_INVERT_VGROUP!=0{w=1.0-w;}
   weight=w*strength;if weight<=0.0{continue;}}
  let mut f=falloff_factor(d.falloff_type,fac,&d.curve)*weight;
  f*=texture_factor(i,*co);
  if f!=0.0{let warped=mat_point(&mat_final,*co);
   let mut target=vlerp(*co,warped,f.clamp(-1.0,1.0));
   if d.flag&FLAG_VOLUME_PRESERVE!=0{
    // Preserve distance from the from-origin.
    let orig_len=vlen(vsub(*co,from_origin));let new_len=vlen(vsub(target,from_origin));
    if new_len>1e-9{target=vadd(from_origin,vscale(vsub(target,from_origin),orig_len/new_len));}}
   *co=target;}}}
pub fn is_disabled(d:&WarpModifierData)->bool{d.object_from.is_none()||d.object_to.is_none()}
#[cfg(test)] mod tests{use super::*;
fn translated(x:f32)->Mat4{let mut m=IDENTITY;m[3][0]=x;m}
#[test] fn translate_warp(){let m=Mesh{positions:vec![[0.,0.,0.]],..Default::default()};
 let mut d=WarpModifierData::default();d.falloff_type=Falloff::None;
 let mut pos=vec![[0.,0.,0.]];deform_verts(&d,&m,&mut pos,&IDENTITY,&translated(2.0),|_,_|1.0);
 assert!((pos[0][0]-2.0).abs()<1e-5);}
#[test] fn falloff_curves(){assert_eq!(falloff_factor(Falloff::Sharp,0.5,&[]),0.25);
 assert!((falloff_factor(Falloff::Smooth,0.5,&[])-0.5).abs()<1e-6);}}

