//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMultiSphereShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMultiSphereShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMultiSphereShape declaration + serialization data.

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

#[derive(Clone,Copy,Debug)] pub struct BtPositionAndRadius{pub pos:Vec3,pub radius:f32}
#[derive(Clone,Debug)] pub struct BtMultiSphereShape{pub local_positions:Vec<Vec3>,pub radii:Vec<f32>,pub local_scaling:Vec3,pub margin:f32}
impl BtMultiSphereShape{
 pub fn new(positions:&[Vec3],radii:&[f32])->Self{Self{local_positions:positions.to_vec(),radii:radii.to_vec(),local_scaling:[1.0;3],margin:0.04}}
 pub fn num_spheres(&self)->usize{self.local_positions.len()}
 pub fn sphere_pos(&self,i:usize)->Option<Vec3>{self.local_positions.get(i).copied()}
 pub fn sphere_radius(&self,i:usize)->Option<f32>{self.radii.get(i).copied()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  let n=normalized(dir);let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;
  for (p,r) in self.local_positions.iter().zip(&self.radii){let cand=add(*p,scale(n,*r));let d=dot(cand,dir);if d>bd{bd=d;best=cand;}}best}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
  for (p,r) in self.local_positions.iter().zip(&self.radii){for a in 0..3{lo[a]=lo[a].min(p[a]-r);hi[a]=hi[a].max(p[a]+r);}}
  if self.local_positions.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"MultiSphere"}
}
#[derive(Clone,Debug)] pub struct BtMultiSphereShapeData{pub local_positions:Vec<BtPositionAndRadius>}
impl BtMultiSphereShape{pub fn serialize_data(&self)->BtMultiSphereShapeData{
 BtMultiSphereShapeData{local_positions:self.local_positions.iter().zip(&self.radii).map(|(p,r)|BtPositionAndRadius{pos:*p,radius:*r}).collect()}}}
#[cfg(test)] mod tests{use super::*;#[test] fn ser(){let s=BtMultiSphereShape::new(&[[0.0;3]],&[1.0]);assert_eq!(s.serialize_data().local_positions.len(),1);}}
