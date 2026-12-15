//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_surfacedeform.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_surfacedeform.cc";
pub const ORIGINAL_LINES: u32 = 1758;
pub const STATUS: &str = "written-partial: exact angular bind weights, ngon bind triangulation and BVH nearest search approximated by brute-force face binding";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"SurfaceDeform",name:"Surface Deform",struct_name:"SurfaceDeformModifierData",type_id:53,kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_EDITMODE,properties:&["target","vertex_group","invert_vertex_group","falloff","strength","bind"],depends_on_time:false};
pub const FLAG_BIND:i32=1<<0;pub const FLAG_INVERT_VGROUP:i32=1<<1;pub const FLAG_SPARSE_BIND:i32=1<<2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BindMode{CornerTris=0,Ngons=1,Centroid=2}
#[derive(Clone,Debug,Default)] pub struct SDefBind{pub vert_inds:Vec<u32>,pub mode:BindMode,pub vert_weights:Vec<f32>,pub normal_dist:f32,pub influence:f32}
impl Default for BindMode{fn default()->Self{BindMode::CornerTris}}
#[derive(Clone,Debug,Default)] pub struct SDefVert{pub binds:Vec<SDefBind>,pub vertex_idx:u32}
#[derive(Clone,Debug)] pub struct SurfaceDeformModifierData{pub target:Option<String>,pub verts:Vec<SDefVert>,pub falloff:f32,
 pub mesh_verts_num:u32,pub bind_verts_num:u32,pub target_verts_num:u32,pub target_polys_num:u32,pub flags:i32,
 pub mat:Mat4,pub strength:f32,pub defgrp_name:String}
impl Default for SurfaceDeformModifierData{fn default()->Self{Self{target:None,verts:Vec::new(),falloff:4.0,mesh_verts_num:0,
 bind_verts_num:0,target_verts_num:0,target_polys_num:0,flags:0,mat:IDENTITY,strength:1.0,defgrp_name:String::new()}}}
#[derive(Clone,Debug,Default)] pub struct SDefAdjacency{pub vert:usize,pub faces:Vec<usize>}
pub fn build_adjacency_map(target:&Mesh)->Vec<SDefAdjacency>{
 let mut out:Vec<SDefAdjacency>=(0..target.positions.len()).map(|v|SDefAdjacency{vert:v,faces:Vec::new()}).collect();
 for (fi,f) in target.faces.iter().enumerate(){for &v in f{if v<out.len(){out[v].faces.push(fi);}}}out}
fn closest_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->(Vec3,[f32;3]){
 // Barycentric clamp (Ericson-style region tests, simplified).
 let ab=vsub(b,a);let ac=vsub(c,a);let ap=vsub(p,a);
 let d1=vdot(ab,ap);let d2=vdot(ac,ap);
 if d1<=0.0&&d2<=0.0{return(a,[1.0,0.0,0.0]);}
 let bp=vsub(p,b);let d3=vdot(ab,bp);let d4=vdot(ac,bp);
 if d3>=0.0&&d4<=d3{return(b,[0.0,1.0,0.0]);}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{let t=d1/(d1-d3);return(vlerp(a,b,t),[1.0-t,t,0.0]);}
 let cp=vsub(p,c);let d5=vdot(ab,cp);let d6=vdot(ac,cp);
 if d6>=0.0&&d5<=d6{return(c,[0.0,0.0,1.0]);}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{let t=d2/(d2-d6);return(vlerp(a,c,t),[1.0-t,0.0,t]);}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{let t=(d4-d3)/((d4-d3)+(d5-d6));return(vlerp(b,c,t),[0.0,1.0-t,t]);}
 let denom=1.0/(va+vb+vc);let v=vb*denom;let w=vc*denom;
 (vadd(a,vadd(vscale(ab,v),vscale(ac,w))),[1.0-v-w,v,w])}
pub fn compute_angular_weight(angle:f32,falloff:f32)->f32{
 // Sharper falloff concentrates weight near the bind direction.
 (1.0-(angle/std::f32::consts::PI).clamp(0.0,1.0)).powf(falloff.max(0.01))}
/// Bind each source vertex to the closest target face (fan-triangulated),
/// storing barycentric weights and signed normal distance.
pub fn bind(d:&mut SurfaceDeformModifierData,source:&Mesh,target:&Mesh){
 d.mesh_verts_num=source.positions.len() as u32;
 d.target_verts_num=target.positions.len() as u32;
 d.target_polys_num=target.faces.len() as u32;
 let group=source.group_index(&d.defgrp_name);
 d.verts.clear();
 for (vi,&p) in source.positions.iter().enumerate(){
  let mut w=source.weight(vi,group);
  if d.flags&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
  if d.flags&FLAG_SPARSE_BIND!=0&&w<=0.0{continue;}
  let mut best:Option<(f32,SDefBind)>=None;
  for f in &target.faces{
   if f.len()<3{continue;}
   for t in 1..f.len()-1{
    let tri=[f[0],f[t],f[t+1]];
    let (closest,bary)=closest_on_triangle(p,target.positions[tri[0]],target.positions[tri[1]],target.positions[tri[2]]);
    let dist=vlen(vsub(p,closest));
    if best.as_ref().map(|(bd,_)|dist<*bd).unwrap_or(true){
     let n=target.face_normal(f);
     best=Some((dist,SDefBind{vert_inds:tri.iter().map(|x|*x as u32).collect(),mode:BindMode::CornerTris,
      vert_weights:bary.to_vec(),normal_dist:vdot(vsub(p,closest),n),influence:w}));}}}
  if let Some((_,bind))=best{d.verts.push(SDefVert{binds:vec![bind],vertex_idx:vi as u32});}}
 d.bind_verts_num=d.verts.len() as u32;d.flags|=FLAG_BIND;}
pub fn free_bind_data(d:&mut SurfaceDeformModifierData){d.verts.clear();d.bind_verts_num=0;d.flags&=!FLAG_BIND;}
/// Deform bound verts: barycentric point on the (moved) target plus the
/// stored normal offset, blended by influence and strength.
pub fn deform(d:&SurfaceDeformModifierData,positions:&mut[Vec3],target:&Mesh){
 for sv in &d.verts{
  let vi=sv.vertex_idx as usize;if vi>=positions.len(){continue;}
  let mut acc=[0.0f32;3];let mut total=0.0f32;
  for bind in &sv.binds{
   let mut point=[0.0f32;3];
   for (k,&ti) in bind.vert_inds.iter().enumerate(){
    if let Some(tp)=target.positions.get(ti as usize){point=vadd(point,vscale(*tp,bind.vert_weights.get(k).copied().unwrap_or(0.0)));}}
   // Normal from bind triangle.
   let n=if bind.vert_inds.len()>=3{
    let a=target.positions[bind.vert_inds[0] as usize];let b=target.positions[bind.vert_inds[1] as usize];let c=target.positions[bind.vert_inds[2] as usize];
    vnorm(vcross(vsub(b,a),vsub(c,a)))}else{[0.0,0.0,1.0]};
   point=vadd(point,vscale(n,bind.normal_dist));
   acc=vadd(acc,vscale(point,bind.influence));total+=bind.influence;}
  if total>1e-9{let target_pos=vscale(acc,1.0/total);
   positions[vi]=vlerp(positions[vi],target_pos,(d.strength).clamp(0.0,1.0));}}}
#[cfg(test)] mod tests{use super::*;
fn plane(z:f32)->Mesh{Mesh{positions:vec![[-1.,-1.,z],[1.,-1.,z],[1.,1.,z],[-1.,1.,z]],faces:vec![vec![0,1,2,3]],..Default::default()}}
#[test] fn bind_and_follow(){let src=Mesh{positions:vec![[0.,0.,0.5]],..Default::default()};
 let mut d=SurfaceDeformModifierData::default();bind(&mut d,&src,&plane(0.0));
 let mut pos=vec![[0.,0.,0.5]];deform(&d,&mut pos,&plane(2.0));
 assert!((pos[0][2]-2.5).abs()<1e-4);}}

