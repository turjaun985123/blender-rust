//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 75;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexShape abstract interface.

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

pub trait BtConvexShape{
 fn support_without_margin(&self,dir:Vec3)->Vec3;
 fn support(&self,dir:Vec3)->Vec3;
 fn batched_support_without_margin(&self,dirs:&[Vec3])->Vec<Vec3>;
 fn local_aabb(&self)->(Vec3,Vec3);
 fn aabb_slow(&self)->(Vec3,Vec3);
 fn set_local_scaling(&mut self,s:Vec3);
 fn local_scaling(&self)->Vec3;
 fn set_margin(&mut self,m:f32);
 fn margin(&self)->f32;
 fn num_preferred_penetration_directions(&self)->usize;
 fn preferred_penetration_direction(&self,i:usize)->Option<Vec3>;
 fn project(&self,dir:Vec3)->(f32,f32,Vec3,Vec3){
  let lo=self.support(scale(dir,-1.0));let hi=self.support(dir);(dot(lo,dir),dot(hi,dir),lo,hi)}
 fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 fn name(&self)->&'static str{"Convex"}
}
#[derive(Clone,Debug)] pub struct SphereConvex{pub radius:f32,pub margin:f32,pub scaling:Vec3}
impl BtConvexShape for SphereConvex{
 fn support_without_margin(&self,dir:Vec3)->Vec3{scale(normalized(mul_comp(dir,self.scaling)),self.radius)}
 fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 fn batched_support_without_margin(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 fn local_aabb(&self)->(Vec3,Vec3){let r=self.radius+self.margin;(scale(self.scaling,-r),scale(self.scaling,r))}
 fn aabb_slow(&self)->(Vec3,Vec3){self.local_aabb()}
 fn set_local_scaling(&mut self,s:Vec3){self.scaling=s;}
 fn local_scaling(&self)->Vec3{self.scaling}
 fn set_margin(&mut self,m:f32){self.margin=m.max(0.0);}
 fn margin(&self)->f32{self.margin}
 fn num_preferred_penetration_directions(&self)->usize{0}
 fn preferred_penetration_direction(&self,_i:usize)->Option<Vec3>{None}
 fn name(&self)->&'static str{"SPHERE"}}
#[cfg(test)] mod tests{use super::*;#[test] fn sphere(){let s=SphereConvex{radius:2.0,margin:0.0,scaling:[1.0;3]};assert_eq!(s.support([1.0,0.0,0.0]),[2.0,0.0,0.0]);}}
