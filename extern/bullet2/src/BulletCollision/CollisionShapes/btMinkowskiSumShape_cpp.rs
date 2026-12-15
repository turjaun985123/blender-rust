//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMinkowskiSumShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMinkowskiSumShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMinkowskiSumShape impl: support = supportA(rotated dir) + supportB(dir), transforms applied.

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

pub type Basis=[Vec3;3];
pub fn basis_apply(b:Basis,v:Vec3)->Vec3{[dot(b[0],v),dot(b[1],v),dot(b[2],v)]}
pub fn basis_transpose_apply(b:Basis,v:Vec3)->Vec3{[b[0][0]*v[0]+b[1][0]*v[1]+b[2][0]*v[2],b[0][1]*v[0]+b[1][1]*v[1]+b[2][1]*v[2],b[0][2]*v[0]+b[1][2]*v[1]+b[2][2]*v[2]]}
#[derive(Clone,Debug)] pub struct BtTransform{pub basis:Basis,pub origin:Vec3}
impl BtTransform{
 pub fn identity()->Self{Self{basis:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],origin:[0.0;3]}}
 pub fn apply(&self,v:Vec3)->Vec3{add(basis_apply(self.basis,v),self.origin)}}
#[derive(Clone,Debug)] pub struct PointShape{pub points:Vec<Vec3>,pub margin:f32}
impl PointShape{pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.points,dir)}}
#[derive(Clone,Debug)] pub struct BtMinkowskiSumShape{pub shape_a:PointShape,pub shape_b:PointShape,pub trans_a:BtTransform,pub trans_b:BtTransform,pub margin:f32}
impl BtMinkowskiSumShape{
 pub fn new(a:PointShape,b:PointShape)->Self{Self{shape_a:a,shape_b:b,trans_a:BtTransform::identity(),trans_b:BtTransform::identity(),margin:0.04}}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  // Upstream: transform dir into each shape frame, support, transform back, sum.
  let da=basis_transpose_apply(self.trans_a.basis,dir);
  let db=basis_transpose_apply(self.trans_b.basis,dir);
  add(self.trans_a.apply(self.shape_a.support_without_margin(da)),
      self.trans_b.apply(self.shape_b.support_without_margin(db)))}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let mut lo=[0.0;3];let mut hi=[0.0;3];
  for i in 0..3{let mut e=[0.0;3];e[i]=1.0;hi[i]=self.support(e)[i];lo[i]=self.support(scale(e,-1.0))[i];}(lo,hi)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn name(&self)->&'static str{"MinkowskiSum"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sum(){let a=PointShape{points:vec![[1.0,0.0,0.0]],margin:0.0};let b=PointShape{points:vec![[0.0,2.0,0.0]],margin:0.0};let s=BtMinkowskiSumShape::new(a,b);assert_eq!(s.support_without_margin([1.0,1.0,0.0]),[1.0,2.0,0.0]);}}
