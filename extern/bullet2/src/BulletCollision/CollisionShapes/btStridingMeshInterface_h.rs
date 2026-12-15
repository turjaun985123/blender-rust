//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btStridingMeshInterface.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btStridingMeshInterface.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 153;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btStridingMeshInterface declaration: IndexedMesh, scalar types, lock access.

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

#[derive(Clone,Copy,Debug,PartialEq)] pub enum PhyScalarType{Float,Double,Integer,Short,UChar}
impl PhyScalarType{pub fn size(&self)->usize{match self{Self::Float|Self::Integer=>4,Self::Double=>8,Self::Short=>2,Self::UChar=>1}}}
#[derive(Clone,Debug)] pub struct IndexedMesh{
 pub num_triangles:usize,pub triangle_index_stride:usize,pub num_vertices:usize,
 pub vertex_stride:usize,pub index_type:PhyScalarType,pub vertex_type:PhyScalarType,
 pub vertices:Vec<Vec3>,pub indices:Vec<[i32;3]>}
impl IndexedMesh{
 pub fn new(vertices:Vec<Vec3>,indices:Vec<[i32;3]>)->Self{
  Self{num_triangles:indices.len(),triangle_index_stride:12,num_vertices:vertices.len(),
   vertex_stride:12,index_type:PhyScalarType::Integer,vertex_type:PhyScalarType::Float,vertices,indices}}
 pub fn triangle(&self,i:usize)->Option<[Vec3;3]>{
  let t=self.indices.get(i)?;
  Some([*self.vertices.get(t[0] as usize)?,*self.vertices.get(t[1] as usize)?,*self.vertices.get(t[2] as usize)?])}}
#[derive(Clone,Copy,Debug)] pub struct BtIntIndexData{pub value:i32}
#[derive(Clone,Copy,Debug)] pub struct BtShortIntIndexData{pub value:i16}
#[derive(Clone,Copy,Debug)] pub struct BtShortIntIndexTripletData{pub values:[i16;3]}
#[derive(Clone,Copy,Debug)] pub struct BtCharIndexTripletData{pub values:[i8;3],pub pad:i8}
#[derive(Clone,Debug)] pub struct BtStridingMeshInterface{pub indexed_meshes:Vec<IndexedMesh>,pub scaling:Vec3}
impl BtStridingMeshInterface{
 pub fn new()->Self{Self{indexed_meshes:Vec::new(),scaling:[1.0;3]}}
 pub fn add_indexed_mesh(&mut self,m:IndexedMesh){self.indexed_meshes.push(m);}
 pub fn num_sub_parts(&self)->usize{self.indexed_meshes.len()}
 pub fn get_locked_read_only_vertex_index_base(&self,sub_part:usize)->Option<&IndexedMesh>{self.indexed_meshes.get(sub_part)}
 pub fn get_locked_vertex_index_base(&mut self,sub_part:usize)->Option<&mut IndexedMesh>{self.indexed_meshes.get_mut(sub_part)}
 pub fn set_scaling(&mut self,s:Vec3){self.scaling=s;}
 pub fn scaling(&self)->Vec3{self.scaling}
 pub fn calculate_aabb_brute_force(&self)->(Vec3,Vec3){
  let mut pts=Vec::new();
  for m in &self.indexed_meshes{for v in &m.vertices{pts.push(mul_comp(*v,self.scaling));}}
  aabb_of(&pts)}
 pub fn internal_process_all_triangles<F:FnMut([Vec3;3],usize,usize)>(&self,mut f:F){
  for (part,m) in self.indexed_meshes.iter().enumerate(){
   for i in 0..m.num_triangles{if let Some(t)=m.triangle(i){
    f([mul_comp(t[0],self.scaling),mul_comp(t[1],self.scaling),mul_comp(t[2],self.scaling)],part,i);}}}}
}
impl Default for BtStridingMeshInterface{fn default()->Self{Self::new()}}
#[cfg(test)] mod tests{use super::*;#[test] fn scalar_size(){assert_eq!(PhyScalarType::Double.size(),8);}}
