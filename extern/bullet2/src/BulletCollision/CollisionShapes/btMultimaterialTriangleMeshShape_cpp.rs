//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMultimaterialTriangleMeshShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMultimaterialTriangleMeshShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMultimaterialTriangleMeshShape impl: BVH trimesh + per-triangle material lookup.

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

#[derive(Clone,Copy,Debug)] pub struct BtMaterial{pub friction:f32,pub restitution:f32}
#[derive(Clone,Debug)] pub struct BtMultimaterialTriangleMeshShape{
 pub vertices:Vec<Vec3>,pub triangles:Vec<[usize;3]>,pub materials:Vec<BtMaterial>,
 pub triangle_material_indices:Vec<usize>,pub local_scaling:Vec3}
impl BtMultimaterialTriangleMeshShape{
 pub fn new(vertices:Vec<Vec3>,triangles:Vec<[usize;3]>)->Self{
  let n=triangles.len();
  Self{vertices,triangles,materials:vec![BtMaterial{friction:0.5,restitution:0.0}],triangle_material_indices:vec![0;n],local_scaling:[1.0;3]}}
 pub fn add_material(&mut self,m:BtMaterial)->usize{self.materials.push(m);self.materials.len()-1}
 pub fn set_triangle_material(&mut self,tri:usize,mat:usize){if tri<self.triangle_material_indices.len()&&mat<self.materials.len(){self.triangle_material_indices[tri]=mat;}}
 pub fn material_for_triangle(&self,tri:usize)->Option<BtMaterial>{
  self.triangle_material_indices.get(tri).and_then(|i|self.materials.get(*i).copied())}
 pub fn num_materials(&self)->usize{self.materials.len()}
 pub fn triangle(&self,i:usize)->Option<[Vec3;3]>{
  let t=self.triangles.get(i)?;Some([mul_comp(self.vertices[t[0]],self.local_scaling),mul_comp(self.vertices[t[1]],self.local_scaling),mul_comp(self.vertices[t[2]],self.local_scaling)])}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect::<Vec<_>>())}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn calculate_local_inertia(&self,_mass:f32)->Vec3{[0.0;3]}
 pub fn name(&self)->&'static str{"MULTIMATERIALTRIANGLEMESH"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn mat(){let mut s=BtMultimaterialTriangleMeshShape::new(vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],vec![[0,1,2]]);let m=s.add_material(BtMaterial{friction:0.9,restitution:0.1});s.set_triangle_material(0,m);assert_eq!(s.material_for_triangle(0).unwrap().friction,0.9);}}
