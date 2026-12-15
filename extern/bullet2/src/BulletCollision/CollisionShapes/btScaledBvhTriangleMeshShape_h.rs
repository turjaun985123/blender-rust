//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btScaledBvhTriangleMeshShape declaration + data.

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
#[derive(Clone,Debug)] pub struct BtScaledBvhTriangleMeshShape{pub bvh_tri_mesh_shape:BtBvhTriangleMeshShape,pub local_scaling:Vec3}
impl BtScaledBvhTriangleMeshShape{
 pub fn new(shape:BtBvhTriangleMeshShape,scaling:Vec3)->Self{Self{bvh_tri_mesh_shape:shape,local_scaling:scaling}}
 pub fn bvh_triangle_mesh_shape(&self)->&BtBvhTriangleMeshShape{&self.bvh_tri_mesh_shape}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let pts:Vec<Vec3>=self.bvh_tri_mesh_shape.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect();aabb_of(&pts)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn local_scaling(&self)->Vec3{self.local_scaling}
 pub fn calculate_local_inertia(&self,_m:f32)->Vec3{[0.0;3]}
 pub fn name(&self)->&'static str{"SCALEDBVHTRIANGLEMESH"}
 pub fn is_concave(&self)->bool{true}
}
#[derive(Clone,Debug)] pub struct BtScaledTriangleMeshShapeData{pub local_scaling:Vec3}
impl BtScaledBvhTriangleMeshShape{pub fn serialize_data(&self)->BtScaledTriangleMeshShapeData{BtScaledTriangleMeshShapeData{local_scaling:self.local_scaling}}}
#[cfg(test)] mod tests{use super::*;#[test] fn name(){let s=BtScaledBvhTriangleMeshShape::new(BtBvhTriangleMeshShape{vertices:vec![],triangles:vec![]},[1.0;3]);assert_eq!(s.name(),"SCALEDBVHTRIANGLEMESH");}}
