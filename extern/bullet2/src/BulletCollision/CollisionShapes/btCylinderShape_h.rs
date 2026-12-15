//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btCylinderShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btCylinderShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 206;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btCylinderShape / X / Z declarations; implicit dimensions include margin upstream.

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

#[derive(Clone,Debug)] pub struct BtCylinderShape{pub implicit_dimensions:Vec3,pub up_axis:usize,pub margin:f32,pub local_scaling:Vec3}
impl BtCylinderShape{
 pub fn new(half_extents:Vec3)->Self{Self{implicit_dimensions:half_extents,up_axis:1,margin:0.04,local_scaling:[1.0;3]}}
 pub fn new_x(h:Vec3)->Self{let mut s=Self::new(h);s.up_axis=0;s}
 pub fn new_z(h:Vec3)->Self{let mut s=Self::new(h);s.up_axis=2;s}
 pub fn half_extents_with_margin(&self)->Vec3{self.implicit_dimensions}
 pub fn half_extents_without_margin(&self)->Vec3{sub(self.implicit_dimensions,[self.margin;3])}
 pub fn unscaled_half_extents(&self)->Vec3{[self.implicit_dimensions[0]/self.local_scaling[0].max(1e-9),self.implicit_dimensions[1]/self.local_scaling[1].max(1e-9),self.implicit_dimensions[2]/self.local_scaling[2].max(1e-9)]}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  let d=self.half_extents_without_margin();let u=self.up_axis;let a=(u+1)%3;let b=(u+2)%3;
  let radial=(dir[a]*dir[a]+dir[b]*dir[b]).sqrt();let mut p=[0.0;3];
  p[u]=d[u]*dir[u].signum();
  if radial>1e-9{p[a]=d[a]*dir[a]/radial;p[b]=d[b]*dir[b]/radial;}p}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){(scale(self.implicit_dimensions,-1.0),self.implicit_dimensions)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let d=self.half_extents_without_margin();let r=d[(self.up_axis+1)%3];let h=2.0*d[self.up_axis];
  let mut out=[mass*(3.0*r*r+h*h)/12.0;3];out[self.up_axis]=0.5*mass*r*r;out}
 pub fn set_local_scaling(&mut self,s:Vec3){
  for i in 0..3{if self.local_scaling[i]!=0.0{self.implicit_dimensions[i]*=s[i]/self.local_scaling[i];}}self.local_scaling=s;}
 pub fn name(&self)->&'static str{match self.up_axis{0=>"CylinderX",2=>"CylinderZ",_=>"Cylinder"}}
 pub fn anisotropic_rolling_friction_direction(&self)->Vec3{let mut v=[0.0;3];v[self.up_axis]=1.0;v}
}
#[derive(Clone,Debug)] pub struct BtCylinderShapeData{pub implicit_dimensions:Vec3,pub up_axis:i32}
#[cfg(test)] mod tests{use super::*;#[test] fn axes(){assert_eq!(BtCylinderShape::new_z([1.0,1.0,3.0]).name(),"CylinderZ");}}
