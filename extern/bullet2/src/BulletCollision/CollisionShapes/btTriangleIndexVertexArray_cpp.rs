//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleIndexVertexArray.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleIndexVertexArray.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 90;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleIndexVertexArray impl: indexed meshes with cached AABB.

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

#[derive(Clone,Debug)] pub struct IndexedMesh{pub vertices:Vec<Vec3>,pub indices:Vec<[i32;3]>}
impl IndexedMesh{
 pub fn num_triangles(&self)->usize{self.indices.len()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn triangle(&self,i:usize,scaling:Vec3)->Option<[Vec3;3]>{
  let t=self.indices.get(i)?;
  Some([mul_comp(*self.vertices.get(t[0] as usize)?,scaling),
        mul_comp(*self.vertices.get(t[1] as usize)?,scaling),
        mul_comp(*self.vertices.get(t[2] as usize)?,scaling)])}}
#[derive(Clone,Debug)] pub struct BtTriangleIndexVertexArray{
 pub indexed_meshes:Vec<IndexedMesh>,pub scaling:Vec3,pub has_aabb:bool,pub aabb_min:Vec3,pub aabb_max:Vec3}
impl BtTriangleIndexVertexArray{
 pub fn new()->Self{Self{indexed_meshes:Vec::new(),scaling:[1.0;3],has_aabb:false,aabb_min:[0.0;3],aabb_max:[0.0;3]}}
 pub fn add_indexed_mesh(&mut self,mesh:IndexedMesh){self.indexed_meshes.push(mesh);self.has_aabb=false;}
 pub fn indexed_mesh_array(&self)->&[IndexedMesh]{&self.indexed_meshes}
 pub fn num_sub_parts(&self)->usize{self.indexed_meshes.len()}
 pub fn set_scaling(&mut self,s:Vec3){self.scaling=s;self.has_aabb=false;}
 pub fn calculate_aabb_brute_force(&mut self)->(Vec3,Vec3){
  let mut pts=Vec::new();
  for m in &self.indexed_meshes{for v in &m.vertices{pts.push(mul_comp(*v,self.scaling));}}
  let (lo,hi)=aabb_of(&pts);self.aabb_min=lo;self.aabb_max=hi;self.has_aabb=true;(lo,hi)}
 pub fn aabb(&mut self)->(Vec3,Vec3){if self.has_aabb{(self.aabb_min,self.aabb_max)}else{self.calculate_aabb_brute_force()}}
 pub fn process_all_triangles<F:FnMut([Vec3;3],usize,usize)>(&self,mut f:F){
  for (part,m) in self.indexed_meshes.iter().enumerate(){
   for i in 0..m.num_triangles(){if let Some(t)=m.triangle(i,self.scaling){f(t,part,i);}}}}
 pub fn preallocate_vertices(&mut self,n:usize){if let Some(m)=self.indexed_meshes.last_mut(){m.vertices.reserve(n);}}
 pub fn preallocate_indices(&mut self,n:usize){if let Some(m)=self.indexed_meshes.last_mut(){m.indices.reserve(n/3);}}
}
impl Default for BtTriangleIndexVertexArray{fn default()->Self{Self::new()}}
#[cfg(test)] mod tests{use super::*;#[test] fn arr(){let mut a=BtTriangleIndexVertexArray::new();a.add_indexed_mesh(IndexedMesh{vertices:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],indices:vec![[0,1,2]]});assert_eq!(a.aabb().1,[1.0,1.0,0.0]);}}
