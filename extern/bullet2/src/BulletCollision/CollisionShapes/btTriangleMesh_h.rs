//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleMesh.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleMesh.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleMesh declaration.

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

#[derive(Clone,Debug)] pub struct BtTriangleMesh{
 pub vertices:Vec<Vec3>,pub indices:Vec<[i32;3]>,pub welding_threshold:f32,
 pub use_4component_vertices:bool,use_32bit_indices:bool}
impl BtTriangleMesh{
 pub fn new(use_32bit_indices:bool,use_4component_vertices:bool)->Self{
  Self{vertices:Vec::new(),indices:Vec::new(),welding_threshold:0.0,use_4component_vertices,use_32bit_indices}}
 pub fn add_triangle(&mut self,v0:Vec3,v1:Vec3,v2:Vec3,remove_duplicate_vertices:bool){
  if remove_duplicate_vertices{
   let mut idx=[0i32;3];
   for (k,v) in [v0,v1,v2].into_iter().enumerate(){
    idx[k]=match self.vertices.iter().position(|e|length(sub(*e,v))<=self.welding_threshold.max(1e-9)){
     Some(i)=>i as i32,None=>{self.vertices.push(v);(self.vertices.len()-1) as i32}};}
   self.indices.push(idx);}
  else{let base=self.vertices.len() as i32;self.vertices.extend_from_slice(&[v0,v1,v2]);self.indices.push([base,base+1,base+2]);}}
 pub fn num_triangles(&self)->usize{self.indices.len()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn set_welding_threshold(&mut self,t:f32){self.welding_threshold=t;}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.vertices)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn mesh(){let mut m=BtTriangleMesh::new(true,false);m.add_triangle([0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],false);assert_eq!(m.num_vertices(),3);}}
