//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btCylinderShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btCylinderShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 253;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btCylinderShape impl: support = rim point, AABB, inertia, scaling, serialization data.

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

#[derive(Clone,Debug)] pub struct BtCylinderShape{pub half_extents:Vec3,pub up_axis:usize,pub margin:f32,pub local_scaling:Vec3}
impl BtCylinderShape{
 pub fn new(half_extents:Vec3)->Self{Self{half_extents,up_axis:1,margin:0.04,local_scaling:[1.0;3]}}
 pub fn new_x(h:Vec3)->Self{let mut s=Self::new(h);s.up_axis=0;s}
 pub fn new_z(h:Vec3)->Self{let mut s=Self::new(h);s.up_axis=2;s}
 pub fn radius(&self)->f32{let u=self.up_axis;self.half_extents[(u+1)%3].max(self.half_extents[(u+2)%3])}
 pub fn half_height(&self)->f32{self.half_extents[self.up_axis]}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  let u=self.up_axis;let a=(u+1)%3;let b=(u+2)%3;
  let radial=(dir[a]*dir[a]+dir[b]*dir[b]).sqrt();let mut p=[0.0;3];
  p[u]=if dir[u]>=0.0{self.half_height()}else{-self.half_height()};
  if radial>1e-9{p[a]=self.half_extents[a]*dir[a]/radial;p[b]=self.half_extents[b]*dir[b]/radial;}
  mul_comp(p,self.local_scaling)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){let d=mul_comp(self.half_extents,self.local_scaling);(scale(d,-1.0),d)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let r=self.radius();let h=2.0*self.half_height();
  let axial=0.5*mass*r*r;let trans=mass*(3.0*r*r+h*h)/12.0;
  let mut out=[trans;3];out[self.up_axis]=axial;out}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{match self.up_axis{0=>"CylinderX",2=>"CylinderZ",_=>"Cylinder"}}
 pub fn volume(&self)->f32{std::f32::consts::PI*self.radius().powi(2)*2.0*self.half_height()}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{
  let u=self.up_axis;let a=(u+1)%3;let b=(u+2)%3;
  pt[u].abs()<=self.half_height()+tol&&(pt[a]/self.half_extents[a].max(1e-9)).powi(2)+(pt[b]/self.half_extents[b].max(1e-9)).powi(2)<=1.0+tol}
}
#[derive(Clone,Debug)] pub struct BtCylinderShapeData{pub half_extents:Vec3,pub up_axis:i32}
impl BtCylinderShape{pub fn serialize_data(&self)->BtCylinderShapeData{BtCylinderShapeData{half_extents:self.half_extents,up_axis:self.up_axis as i32}}}
#[cfg(test)] mod tests{use super::*;#[test] fn rim(){let c=BtCylinderShape::new([1.0,2.0,1.0]);assert_eq!(c.support_without_margin([1.0,1.0,0.0]),[1.0,2.0,0.0]);}}
