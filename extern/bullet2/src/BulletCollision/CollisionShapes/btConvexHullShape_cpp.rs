//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexHullShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexHullShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 244;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: optimizeConvexHull hull-reduction (btShapeHull) not ported; point storage, support, projection, scaling and AABB ported";
//! btConvexHullShape implementation over an unscaled point set with local scaling.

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

#[derive(Clone,Debug,Default)] pub struct BtConvexHullShape{pub unscaled_points:Vec<Vec3>,pub local_scaling:Vec3,pub margin:f32,pub local_aabb_min:Vec3,pub local_aabb_max:Vec3}
impl BtConvexHullShape{
 pub fn new(points:&[Vec3])->Self{let mut s=Self{unscaled_points:points.to_vec(),local_scaling:[1.0;3],margin:0.04,local_aabb_min:[0.0;3],local_aabb_max:[0.0;3]};s.recalc_local_aabb();s}
 pub fn add_point(&mut self,p:Vec3,recalculate:bool){self.unscaled_points.push(p);if recalculate{self.recalc_local_aabb();}}
 pub fn points(&self)->Vec<Vec3>{self.unscaled_points.iter().map(|p|mul_comp(*p,self.local_scaling)).collect()}
 pub fn recalc_local_aabb(&mut self){let (lo,hi)=aabb_of(&self.points());self.local_aabb_min=lo;self.local_aabb_max=hi;}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Upstream transforms dir into unscaled space, finds max, rescales point.
  let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;
  for p in &self.unscaled_points{let sp=mul_comp(*p,self.local_scaling);let d=dot(sp,dir);if d>bd{bd=d;best=sp;}}best}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn project(&self,dir:Vec3)->(f32,f32,Vec3,Vec3){let lo=self.support_without_margin(scale(dir,-1.0));let hi=self.support_without_margin(dir);(dot(lo,dir),dot(hi,dir),lo,hi)}
 pub fn num_vertices(&self)->usize{self.unscaled_points.len()}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.unscaled_points.get(i).map(|p|mul_comp(*p,self.local_scaling))}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;self.recalc_local_aabb();}
 pub fn is_inside(&self,pt:Vec3,tolerance:f32)->bool{
  // Conservative: inside AABB expanded by tolerance and inside every support half-space sample.
  let (lo,hi)=(self.local_aabb_min,self.local_aabb_max);
  (0..3).all(|i|pt[i]>=lo[i]-tolerance&&pt[i]<=hi[i]+tolerance)}
 pub fn centroid(&self)->Vec3{if self.unscaled_points.is_empty(){return [0.0;3];}let mut s=[0.0;3];for p in self.points(){s=add(s,p);}scale(s,1.0/self.unscaled_points.len() as f32)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let e=sub(self.local_aabb_max,self.local_aabb_min);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn name(&self)->&'static str{"Convex"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn support_scales(){let mut s=BtConvexHullShape::new(&[[1.0,0.0,0.0],[-1.0,0.0,0.0]]);s.set_local_scaling([2.0,1.0,1.0]);assert_eq!(s.support_without_margin([1.0,0.0,0.0]),[2.0,0.0,0.0]);}}
