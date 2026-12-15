//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btStaticPlaneShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btStaticPlaneShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btStaticPlaneShape impl: infinite plane n.x = constant, AABB huge, support clamped.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

pub const LARGE_FLOAT:f32=1e30;
#[derive(Clone,Debug)] pub struct BtStaticPlaneShape{pub plane_normal:Vec3,pub plane_constant:f32,pub local_scaling:Vec3}
impl BtStaticPlaneShape{
 pub fn new(normal:Vec3,constant:f32)->Self{Self{plane_normal:normalized(normal),plane_constant:constant,local_scaling:[1.0;3]}}
 pub fn signed_distance(&self,pt:Vec3)->f32{dot(self.plane_normal,pt)-self.plane_constant}
 pub fn project_point(&self,pt:Vec3)->Vec3{sub(pt,scale(self.plane_normal,self.signed_distance(pt)))}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Upstream returns a far point on the plane in direction dir projected onto plane.
  let tangent=sub(dir,scale(self.plane_normal,dot(dir,self.plane_normal)));
  let base=scale(self.plane_normal,self.plane_constant);
  if length(tangent)<1e-9{base}else{add(base,scale(normalized(tangent),LARGE_FLOAT))}}
 pub fn support(&self,dir:Vec3)->Vec3{self.support_without_margin(dir)}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  // Infinite in tangent directions, degenerate along normal (upstream: +/- LARGE_FLOAT with normal zeroed extent).
  let mut lo=[-LARGE_FLOAT;3];let mut hi=[LARGE_FLOAT;3];
  for i in 0..3{if self.plane_normal[i].abs()>0.999{
   let c=self.plane_constant*self.plane_normal[i];lo[i]=c;hi[i]=c;}}
  (lo,hi)}
 pub fn calculate_local_inertia(&self,_mass:f32)->Vec3{[0.0;3]}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn margin(&self)->f32{0.0}
 pub fn name(&self)->&'static str{"STATICPLANE"}
 pub fn is_concave(&self)->bool{true}
}
#[derive(Clone,Debug)] pub struct BtStaticPlaneShapeData{pub local_scaling:Vec3,pub plane_normal:Vec3,pub plane_constant:f32}
impl BtStaticPlaneShape{pub fn serialize_data(&self)->BtStaticPlaneShapeData{BtStaticPlaneShapeData{local_scaling:self.local_scaling,plane_normal:self.plane_normal,plane_constant:self.plane_constant}}}
#[cfg(test)] mod tests{use super::*;#[test] fn plane(){let p=BtStaticPlaneShape::new([0.0,1.0,0.0],2.0);assert_eq!(p.signed_distance([0.0,5.0,0.0]),3.0);assert_eq!(p.project_point([1.0,5.0,1.0]),[1.0,2.0,1.0]);}}
