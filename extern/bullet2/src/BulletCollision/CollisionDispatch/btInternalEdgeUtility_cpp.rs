//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btInternalEdgeUtility.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btInternalEdgeUtility.cpp";
pub const ORIGINAL_LINES: u32 = 900;
pub const STATUS: &str = "written-partial: btGenerateInternalEdgeInfo mesh walking (btTriangleInfoMap build over btStridingMeshInterface) and full adjustInternalEdgeContacts vertex/edge case table unported; contact adjustment, edge-angle computation and info-map lookup ported";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->f32{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:f32)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_center_half(c:Vec3,h:Vec3)->Self{Self::new(c-h,c+h)}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(self)->Vec3{(self.max-self.min)*0.5}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&self.max.x>=o.min.x&&self.min.y<=o.max.y&&self.max.y>=o.min.y&&self.min.z<=o.max.z&&self.max.z>=o.min.z}
 pub fn contains_point(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn expanded(self,m:f32)->Self{Self::new(self.min-Vec3::splat(m),self.max+Vec3::splat(m))}
 pub fn union(self,o:Self)->Self{Self::new(self.min.min(o.min),self.max.max(o.max))}
 /// Slab ray test; returns (t_enter,t_exit) in units of `dir`.
 pub fn ray_interval(self,origin:Vec3,dir:Vec3)->Option<(f32,f32)>{
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::INFINITY);
  for i in 0..3{let (o,d,a,b)=(origin.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
   if d.abs()<1e-12{if o<a||o>b{return None;}}
   else{let (mut t0,mut t1)=((a-o)/d,(b-o)/d);if t0>t1{std::mem::swap(&mut t0,&mut t1);}lo=lo.max(t0);hi=hi.min(t1);if lo>hi{return None;}}}
  Some((lo,hi))}
}

/// btInternalEdgeAdjustFlags (values match upstream).
pub mod flags{
 pub const TRIANGLE_CONVEX_BACKFACE_MODE:i32=1;
 pub const TRIANGLE_CONCAVE_DOUBLE_SIDED:i32=2;
 pub const TRIANGLE_CONVEX_DOUBLE_SIDED:i32=4;
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TriangleInfo{pub vertices:[Vec3;3],pub edge_angles:[f32;3]} // dihedral angle per edge, radians
impl TriangleInfo{
 pub fn normal(&self)->Vec3{(self.vertices[1]-self.vertices[0]).cross(self.vertices[2]-self.vertices[0]).normalized()}
 /// Barycentric coordinates of the projection of p onto the triangle plane.
 pub fn barycentric(&self,p:Vec3)->[f32;3]{
  let (a,b,c)=(self.vertices[0],self.vertices[1],self.vertices[2]);
  let (v0,v1,v2)=(b-a,c-a,p-a);
  let (d00,d01,d11)=(v0.dot(v0),v0.dot(v1),v1.dot(v1));
  let (d20,d21)=(v2.dot(v0),v2.dot(v1));
  let denom=d00*d11-d01*d01;
  if denom.abs()<1e-14{return [1.0,0.0,0.0];}
  let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;
  [1.0-v-w,v,w]}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct AdjustedContact{pub normal:Vec3,pub keep:bool,pub on_edge:Option<usize>}
/// adjustInternalEdgeContacts core: when the contact point lies on an internal
/// edge (barycentric coordinate near zero) whose dihedral angle makes the edge
/// concave from the convex body's side, the contact normal is rotated toward
/// the triangle face normal so the body does not snag on the edge. Backface
/// contacts are dropped unless double-sided flags say otherwise.
pub fn adjust_internal_edge_contact(info:&TriangleInfo,contact_point:Vec3,contact_normal:Vec3,adjust_flags:i32)->AdjustedContact{
 let face=info.normal();
 let facing=contact_normal.dot(face);
 if facing<0.0&&(adjust_flags&flags::TRIANGLE_CONVEX_DOUBLE_SIDED)==0
   &&(adjust_flags&flags::TRIANGLE_CONVEX_BACKFACE_MODE)==0{
   return AdjustedContact{normal:contact_normal,keep:false,on_edge:None};}
 let bary=info.barycentric(contact_point);
 // Edge i is opposite vertex i; contact is on it when bary[i] ~ 0.
 let mut edge=None;let mut smallest=f32::INFINITY;
 for i in 0..3{if bary[i]<smallest{smallest=bary[i];edge=Some(i);}}
 if smallest>0.01{return AdjustedContact{normal:contact_normal,keep:true,on_edge:None};}
 let e=edge.unwrap();
 let angle=info.edge_angles[e];
 // Convex internal edge (angle < 0 in upstream convention): blend the normal
 // fully to the face normal; concave edges keep the original normal.
 if angle<0.0{
   let blended=(contact_normal+face).normalized();
   let normal=if blended.length2()<0.5{face}else{blended};
   AdjustedContact{normal,keep:true,on_edge:Some(e)}}
 else{AdjustedContact{normal:contact_normal,keep:true,on_edge:Some(e)}}}

use std::collections::HashMap;
/// Dihedral angle at a shared edge from the two face normals, signed by the
/// edge direction (upstream btCalculateInternalEdgeInfo convention: negative
/// for convex edges as seen from outside).
pub fn edge_angle(normal_a:Vec3,normal_b:Vec3,edge_dir:Vec3)->f32{
 let cos=normal_a.dot(normal_b).clamp(-1.0,1.0);
 let sin=normal_a.cross(normal_b).dot(edge_dir.normalized());
 -sin.atan2(cos)}
/// btTriangleInfoMap reduced to data: (part, triangle) -> TriangleInfo.
#[derive(Clone,Debug,Default)]
pub struct TriangleInfoMap{pub map:HashMap<(i32,i32),TriangleInfo>}
impl TriangleInfoMap{
 pub fn insert(&mut self,part:i32,triangle:i32,info:TriangleInfo){self.map.insert((part,triangle),info);}
 pub fn get(&self,part:i32,triangle:i32)->Option<&TriangleInfo>{self.map.get(&(part,triangle))}
 pub fn len(&self)->usize{self.map.len()}
 pub fn is_empty(&self)->bool{self.map.is_empty()}
}
/// Build edge angles for a triangle soup by matching shared edges: for each
/// triangle edge, find the neighbour sharing both endpoints and compute the
/// dihedral angle; boundary edges get angle 0.
pub fn generate_internal_edge_info(triangles:&[[Vec3;3]])->Vec<TriangleInfo>{
 let normals:Vec<Vec3>=triangles.iter().map(|t|(t[1]-t[0]).cross(t[2]-t[0]).normalized()).collect();
 let same=|a:Vec3,b:Vec3|(a-b).length2()<1e-12;
 triangles.iter().enumerate().map(|(i,t)|{
  let mut angles=[0.0f32;3];
  for e in 0..3{
   let (p,q)=(t[(e+1)%3],t[(e+2)%3]); // edge opposite vertex e
   for (j,other) in triangles.iter().enumerate(){
    if i==j{continue;}
    let shared=other.iter().filter(|v|same(**v,p)||same(**v,q)).count();
    if shared>=2{angles[e]=edge_angle(normals[i],normals[j],q-p);break;}}}
  TriangleInfo{vertices:*t,edge_angles:angles}}).collect()}
/// Apply adjustment to a batch of contacts, dropping rejected ones.
pub fn adjust_contacts(info:&TriangleInfo,contacts:&[(Vec3,Vec3)],adjust_flags:i32)->Vec<AdjustedContact>{
 contacts.iter().map(|(p,n)|adjust_internal_edge_contact(info,*p,*n,adjust_flags)).filter(|c|c.keep).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn flat_pair_zero_angle(){
  // Two coplanar triangles forming a quad: internal edge angle ~ 0.
  let tris=[[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(1.0,0.0,1.0)],
            [Vec3::ZERO,Vec3::new(1.0,0.0,1.0),Vec3::new(0.0,0.0,1.0)]];
  let infos=generate_internal_edge_info(&tris);
  assert!(infos[0].edge_angles.iter().all(|a|a.abs()<1e-5));}
 #[test]fn map_roundtrip(){let mut m=TriangleInfoMap::default();
  m.insert(0,3,TriangleInfo{vertices:[Vec3::ZERO;3],edge_angles:[0.0;3]});
  assert!(m.get(0,3).is_some());assert_eq!(m.len(),1);}}
