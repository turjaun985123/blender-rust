//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleIndexVertexMaterialArray.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleIndexVertexMaterialArray.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleIndexVertexMaterialArray impl: materials per triangle over indexed meshes.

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
#[derive(Clone,Debug)] pub struct MaterialProperties{pub num_materials:usize,pub materials:Vec<BtMaterial>,pub triangle_materials:Vec<i32>}
impl MaterialProperties{
 pub fn new()->Self{Self{num_materials:0,materials:Vec::new(),triangle_materials:Vec::new()}}
 pub fn add_material(&mut self,m:BtMaterial)->usize{self.materials.push(m);self.num_materials=self.materials.len();self.materials.len()-1}
 pub fn material_for_triangle(&self,tri:usize)->Option<BtMaterial>{
  let idx=*self.triangle_materials.get(tri)?;if idx<0{None}else{self.materials.get(idx as usize).copied()}}}
impl Default for MaterialProperties{fn default()->Self{Self::new()}}
#[derive(Clone,Debug)] pub struct IndexedMesh{pub vertices:Vec<Vec3>,pub indices:Vec<[i32;3]>}
#[derive(Clone,Debug,Default)] pub struct BtTriangleIndexVertexMaterialArray{
 pub indexed_meshes:Vec<IndexedMesh>,pub material_properties:Vec<MaterialProperties>,pub scaling:Vec3}
impl BtTriangleIndexVertexMaterialArray{
 pub fn new()->Self{Self{indexed_meshes:Vec::new(),material_properties:Vec::new(),scaling:[1.0;3]}}
 pub fn add_indexed_mesh(&mut self,mesh:IndexedMesh,props:MaterialProperties){
  self.indexed_meshes.push(mesh);self.material_properties.push(props);}
 pub fn add_material_properties(&mut self,props:MaterialProperties){self.material_properties.push(props);}
 pub fn material_properties_array(&self)->&[MaterialProperties]{&self.material_properties}
 pub fn material_for_triangle(&self,part:usize,tri:usize)->Option<BtMaterial>{
  self.material_properties.get(part)?.material_for_triangle(tri)}
 pub fn set_scaling(&mut self,s:Vec3){self.scaling=s;}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let mut pts=Vec::new();
  for m in &self.indexed_meshes{for v in &m.vertices{pts.push(mul_comp(*v,self.scaling));}}
  aabb_of(&pts)}
 pub fn process_all_triangles<F:FnMut([Vec3;3],usize,usize,Option<BtMaterial>)>(&self,mut f:F){
  for (part,m) in self.indexed_meshes.iter().enumerate(){
   for (i,t) in m.indices.iter().enumerate(){
    let tri=[mul_comp(m.vertices[t[0] as usize],self.scaling),
             mul_comp(m.vertices[t[1] as usize],self.scaling),
             mul_comp(m.vertices[t[2] as usize],self.scaling)];
    f(tri,part,i,self.material_for_triangle(part,i));}}}
}
#[cfg(test)] mod tests{use super::*;#[test] fn mat_array(){let mut a=BtTriangleIndexVertexMaterialArray::new();let mut p=MaterialProperties::new();p.add_material(BtMaterial{friction:0.8,restitution:0.0});p.triangle_materials=vec![0];a.add_indexed_mesh(IndexedMesh{vertices:vec![[0.0;3];3],indices:vec![[0,1,2]]},p);assert_eq!(a.material_for_triangle(0,0).unwrap().friction,0.8);}}
