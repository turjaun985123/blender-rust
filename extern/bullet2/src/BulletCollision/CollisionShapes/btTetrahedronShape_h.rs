//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTetrahedronShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTetrahedronShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btBU_Simplex1to4 / btTetrahedronShape declaration.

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

#[derive(Clone,Debug)] pub struct BtBuSimplex1to4{pub vertices:Vec<Vec3>,pub margin:f32,pub local_scaling:Vec3}
impl BtBuSimplex1to4{
 pub fn new()->Self{Self{vertices:Vec::new(),margin:0.04,local_scaling:[1.0;3]}}
 pub fn add_vertex(&mut self,v:Vec3){if self.vertices.len()<4{self.vertices.push(v);}}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.vertices.get(i).copied()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.vertices,dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_edges(&self)->usize{match self.vertices.len(){2=>1,3=>3,4=>6,_=>0}}
 pub fn num_planes(&self)->usize{if self.vertices.len()==4{4}else{0}}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{let (lo,hi)=aabb_of(&self.vertices);(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.vertices)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"btBU_Simplex1to4"}
}
pub type BtTetrahedronShape=BtBuSimplex1to4;
impl Default for BtBuSimplex1to4{fn default()->Self{Self::new()}}
#[cfg(test)] mod tests{use super::*;#[test] fn simplex(){let mut s=BtTetrahedronShape::new();s.add_vertex([1.0,0.0,0.0]);assert_eq!(s.num_vertices(),1);}}
