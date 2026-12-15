//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPolyhedron.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPolyhedron.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexPolyhedron / btFace declarations.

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

#[derive(Clone,Debug)] pub struct BtFace{pub indices:Vec<usize>,pub plane:[f32;4]}
impl BtFace{
 pub fn from_points(indices:Vec<usize>,pts:&[Vec3],center:Vec3)->Self{
  let mut plane=[0.0;4];
  if indices.len()>=3{let a=pts[indices[0]];let n0=cross(sub(pts[indices[1]],a),sub(pts[indices[2]],a));let mut n=normalized(n0);
   if dot(n,sub(a,center))<0.0{n=scale(n,-1.0);}plane=[n[0],n[1],n[2],-dot(n,a)];}
  Self{indices,plane}}
 pub fn distance(&self,p:Vec3)->f32{self.plane[0]*p[0]+self.plane[1]*p[1]+self.plane[2]*p[2]+self.plane[3]}
 pub fn normal(&self)->Vec3{[self.plane[0],self.plane[1],self.plane[2]]}}
#[derive(Clone,Debug,Default)] pub struct BtConvexPolyhedron{pub vertices:Vec<Vec3>,pub faces:Vec<BtFace>,pub radius:f32,pub center:Vec3,pub extents:Vec3}
impl BtConvexPolyhedron{
 pub fn initialize(&mut self){let (lo,hi)=aabb_of(&self.vertices);self.center=scale(add(lo,hi),0.5);self.extents=scale(sub(hi,lo),0.5);self.radius=self.vertices.iter().map(|v|length(sub(*v,self.center))).fold(0.0,f32::max);}
 pub fn test_containment(&self)->bool{self.vertices.iter().all(|v|self.faces.iter().all(|f|f.distance(*v)<=1e-4))}
 pub fn project(&self,dir:Vec3)->(f32,f32,Vec3,Vec3){let lo=support_of(&self.vertices,scale(dir,-1.0));let hi=support_of(&self.vertices,dir);(dot(lo,dir),dot(hi,dir),lo,hi)}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn num_faces(&self)->usize{self.faces.len()}
}
#[cfg(test)] mod tests{use super::*;#[test] fn face_dist(){let pts=vec![[1.0,-1.0,-1.0],[1.0,1.0,-1.0],[1.0,1.0,1.0]];let f=BtFace::from_points(vec![0,1,2],&pts,[0.0;3]);assert!(f.distance([0.0;3])<0.0);}}
