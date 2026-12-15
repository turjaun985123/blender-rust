//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 458;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: getAabbNonVirtual transform math simplified to rotation-matrix form; margin/support/project/preferred-direction logic ported";
//! btConvexShape impl: default support-with-margin, AABB, projection, penetration directions.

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
 fn margin(&self)->f32;
 fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin()))}
 fn batched_support_without_margin(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 fn local_aabb(&self)->(Vec3,Vec3){
  let mut lo=[0.0;3];let mut hi=[0.0;3];
  for i in 0..3{let mut e=[0.0;3];e[i]=1.0;hi[i]=self.support(e)[i];lo[i]=self.support(scale(e,-1.0))[i];}(lo,hi)}
 fn aabb_slow(&self)->(Vec3,Vec3){self.local_aabb()}
 /// World AABB under rotation rows `basis` + origin: transform local AABB corners.
 fn world_aabb(&self,basis:[Vec3;3],origin:Vec3)->(Vec3,Vec3){
  let (lo,hi)=self.local_aabb();let mut pts=Vec::new();
  for mask in 0..8{let c=[if mask&1>0{hi[0]}else{lo[0]},if mask&2>0{hi[1]}else{lo[1]},if mask&4>0{hi[2]}else{lo[2]}];
   pts.push(add(origin,[dot(basis[0],c),dot(basis[1],c),dot(basis[2],c)]));}
  aabb_of(&pts)}
 fn project(&self,dir:Vec3)->(f32,f32,Vec3,Vec3){
  let lo=self.support(scale(dir,-1.0));let hi=self.support(dir);
  (dot(lo,dir),dot(hi,dir),lo,hi)}
 fn num_preferred_penetration_directions(&self)->usize{0}
 fn preferred_penetration_direction(&self,_i:usize)->Option<Vec3>{None}
 fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
}
/// Concrete point-set convex shape exercising the defaults.
#[derive(Clone,Debug)] pub struct PointConvexShape{pub points:Vec<Vec3>,pub margin:f32}
impl BtConvexShape for PointConvexShape{
 fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.points,dir)}
 fn margin(&self)->f32{self.margin}}
/// Margin non-virtual helper mirroring getMarginNonVirtual dispatch table spirit.
pub fn margin_non_virtual(shape:&dyn BtConvexShape)->f32{shape.margin()}
pub fn aabb_non_virtual(shape:&dyn BtConvexShape)->(Vec3,Vec3){shape.local_aabb()}
/// Separating-axis overlap test on supplied axes via projection.
pub fn overlaps_on_axes(a:&dyn BtConvexShape,b:&dyn BtConvexShape,axes:&[Vec3],offset_b:Vec3)->bool{
 for axis in axes{let n=normalized(*axis);if length(n)==0.0{continue;}
  let (amin,amax,_,_)=a.project(n);let (bmin,bmax,_,_)=b.project(n);let shift=dot(offset_b,n);
  if amax<bmin+shift||bmax+shift<amin{return false;}}true}
#[cfg(test)] mod tests{use super::*;#[test] fn proj(){let s=PointConvexShape{points:vec![[1.0,0.0,0.0],[-2.0,0.0,0.0]],margin:0.0};assert_eq!(s.project([1.0,0.0,0.0]).1,1.0);}}
