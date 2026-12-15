//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMinkowskiSumShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMinkowskiSumShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMinkowskiSumShape declaration.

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

#[derive(Clone,Debug)] pub struct BtTransform{pub basis:[Vec3;3],pub origin:Vec3}
impl BtTransform{pub fn identity()->Self{Self{basis:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],origin:[0.0;3]}}}
#[derive(Clone,Debug)] pub struct BtMinkowskiSumShape{
 pub shape_a_points:Vec<Vec3>,pub shape_b_points:Vec<Vec3>,
 pub trans_a:BtTransform,pub trans_b:BtTransform,pub margin:f32,pub local_scaling:Vec3}
impl BtMinkowskiSumShape{
 pub fn new(a:Vec<Vec3>,b:Vec<Vec3>)->Self{Self{shape_a_points:a,shape_b_points:b,trans_a:BtTransform::identity(),trans_b:BtTransform::identity(),margin:0.04,local_scaling:[1.0;3]}}
 pub fn transform_a(&self)->&BtTransform{&self.trans_a}
 pub fn transform_b(&self)->&BtTransform{&self.trans_b}
 pub fn set_transform_a(&mut self,t:BtTransform){self.trans_a=t;}
 pub fn set_transform_b(&mut self,t:BtTransform){self.trans_b=t;}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  add(add(support_of(&self.shape_a_points,dir),self.trans_a.origin),
      add(support_of(&self.shape_b_points,dir),self.trans_b.origin))}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){let (alo,ahi)=aabb_of(&self.shape_a_points);let (blo,bhi)=aabb_of(&self.shape_b_points);(add(add(alo,blo),add(self.trans_a.origin,self.trans_b.origin)),add(add(ahi,bhi),add(self.trans_a.origin,self.trans_b.origin)))}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"MinkowskiSum"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn aabb(){let s=BtMinkowskiSumShape::new(vec![[1.0;3]],vec![[2.0;3]]);assert_eq!(s.local_aabb().1,[3.0;3]);}}
