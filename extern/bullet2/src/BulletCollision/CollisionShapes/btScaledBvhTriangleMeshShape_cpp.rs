//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btScaledBvhTriangleMeshShape impl: BVH trimesh under non-uniform local scaling.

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

#[derive(Clone,Debug)] pub struct BtBvhTriangleMeshShape{pub vertices:Vec<Vec3>,pub triangles:Vec<[usize;3]>}
impl BtBvhTriangleMeshShape{
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.vertices)}
 pub fn process_triangles_in_aabb<F:FnMut([Vec3;3],usize)>(&self,lo:Vec3,hi:Vec3,mut f:F){
  for (i,t) in self.triangles.iter().enumerate(){
   let tri=[self.vertices[t[0]],self.vertices[t[1]],self.vertices[t[2]]];
   let (tlo,thi)=aabb_of(&tri);
   if (0..3).all(|a|thi[a]>=lo[a]&&tlo[a]<=hi[a]){f(tri,i);}}}}
#[derive(Clone,Debug)] pub struct BtScaledBvhTriangleMeshShape{pub bvh_shape:BtBvhTriangleMeshShape,pub local_scaling:Vec3}
impl BtScaledBvhTriangleMeshShape{
 pub fn new(bvh_shape:BtBvhTriangleMeshShape,scaling:Vec3)->Self{Self{bvh_shape,local_scaling:scaling}}
 pub fn bvh_triangle_mesh_shape(&self)->&BtBvhTriangleMeshShape{&self.bvh_shape}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let (lo,hi)=self.bvh_shape.local_aabb();
  // Scaling may flip axes; take componentwise min/max of scaled corners.
  let a=mul_comp(lo,self.local_scaling);let b=mul_comp(hi,self.local_scaling);
  ([a[0].min(b[0]),a[1].min(b[1]),a[2].min(b[2])],[a[0].max(b[0]),a[1].max(b[1]),a[2].max(b[2])])}
 pub fn process_triangles_in_aabb<F:FnMut([Vec3;3],usize)>(&self,lo:Vec3,hi:Vec3,mut f:F){
  // Transform query into unscaled space, emit scaled triangles (upstream approach).
  let inv=[1.0/self.local_scaling[0].max(1e-9),1.0/self.local_scaling[1].max(1e-9),1.0/self.local_scaling[2].max(1e-9)];
  let ulo=mul_comp(lo,inv);let uhi=mul_comp(hi,inv);
  let (qlo,qhi)=([ulo[0].min(uhi[0]),ulo[1].min(uhi[1]),ulo[2].min(uhi[2])],[ulo[0].max(uhi[0]),ulo[1].max(uhi[1]),ulo[2].max(uhi[2])]);
  let scaling=self.local_scaling;
  self.bvh_shape.process_triangles_in_aabb(qlo,qhi,|tri,i|{
   f([mul_comp(tri[0],scaling),mul_comp(tri[1],scaling),mul_comp(tri[2],scaling)],i);});}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn calculate_local_inertia(&self,_mass:f32)->Vec3{[0.0;3]}
 pub fn name(&self)->&'static str{"SCALEDBVHTRIANGLEMESH"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn scaled_aabb(){let b=BtBvhTriangleMeshShape{vertices:vec![[1.0,1.0,1.0],[-1.0,-1.0,-1.0]],triangles:vec![]};let s=BtScaledBvhTriangleMeshShape::new(b,[2.0,1.0,1.0]);assert_eq!(s.local_aabb().1,[2.0,1.0,1.0]);}}
