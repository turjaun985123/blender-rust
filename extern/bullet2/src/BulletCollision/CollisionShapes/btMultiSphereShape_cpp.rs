//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMultiSphereShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMultiSphereShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMultiSphereShape impl: union of spheres (capsule = 2 spheres), support/AABB/inertia.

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

#[derive(Clone,Debug,Default)] pub struct BtMultiSphereShape{pub positions:Vec<Vec3>,pub radii:Vec<f32>,pub local_scaling:Vec3,pub margin:f32}
impl BtMultiSphereShape{
 pub fn new(positions:&[Vec3],radii:&[f32])->Self{
  assert_eq!(positions.len(),radii.len());
  Self{positions:positions.to_vec(),radii:radii.to_vec(),local_scaling:[1.0;3],margin:0.04}}
 pub fn capsule(radius:f32,height:f32)->Self{
  // btCapsuleShape is a multi-sphere with two centers along Y in Bullet's construction.
  Self::new(&[[0.0,-height*0.5,0.0],[0.0,height*0.5,0.0]],&[radius,radius])}
 pub fn num_spheres(&self)->usize{self.positions.len()}
 pub fn sphere_pos(&self,i:usize)->Option<Vec3>{self.positions.get(i).map(|p|mul_comp(*p,self.local_scaling))}
 pub fn sphere_radius(&self,i:usize)->Option<f32>{self.radii.get(i).copied()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  let n=normalized(dir);let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;
  for i in 0..self.positions.len(){
   let c=self.sphere_pos(i).unwrap();let p=add(c,scale(n,self.radii[i]));let d=dot(p,dir);
   if d>bd{bd=d;best=p;}}best}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
  for i in 0..self.positions.len(){let c=self.sphere_pos(i).unwrap();let r=self.radii[i]+self.margin;
   for a in 0..3{lo[a]=lo[a].min(c[a]-r);hi[a]=hi[a].max(c[a]+r);}}
  if self.positions.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  if self.positions.is_empty(){return [0.0;3];}
  let m=mass/self.positions.len() as f32;let mut out=[0.0;3];
  for i in 0..self.positions.len(){let c=self.sphere_pos(i).unwrap();let r=self.radii[i];
   let s=0.4*m*r*r;
   out[0]+=s+m*(c[1]*c[1]+c[2]*c[2]);out[1]+=s+m*(c[0]*c[0]+c[2]*c[2]);out[2]+=s+m*(c[0]*c[0]+c[1]*c[1]);}out}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"MultiSphere"}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{
  (0..self.positions.len()).any(|i|length(sub(pt,self.sphere_pos(i).unwrap()))<=self.radii[i]+tol)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn capsule_support(){let s=BtMultiSphereShape::capsule(1.0,2.0);assert_eq!(s.support_without_margin([0.0,1.0,0.0]),[0.0,2.0,0.0]);}}
