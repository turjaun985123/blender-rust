//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexTriangleMeshShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexTriangleMeshShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexTriangleMeshShape declaration.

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

#[derive(Clone,Debug)] pub struct BtConvexTriangleMeshShape{pub vertices:Vec<Vec3>,pub indices:Vec<[usize;3]>,pub local_scaling:Vec3,pub margin:f32}
impl BtConvexTriangleMeshShape{
 pub fn new(vertices:Vec<Vec3>,indices:Vec<[usize;3]>)->Self{Self{vertices,indices,local_scaling:[1.0;3],margin:0.04}}
 pub fn scaled(&self)->Vec<Vec3>{self.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.scaled(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.scaled().get(i).copied()}
 pub fn num_edges(&self)->usize{self.indices.len()*3}
 pub fn edge(&self,i:usize)->Option<(Vec3,Vec3)>{let t=self.indices.get(i/3)?;let w=i%3;Some((self.vertex(t[w])?,self.vertex(t[(w+1)%3])?))}
 pub fn num_planes(&self)->usize{self.indices.len()}
 pub fn plane(&self,i:usize)->Option<(Vec3,Vec3)>{let t=self.indices.get(i)?;let a=self.vertex(t[0])?;let b=self.vertex(t[1])?;let c=self.vertex(t[2])?;Some((normalized(cross(sub(b,a),sub(c,a))),a))}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{let (lo,hi)=aabb_of(&self.scaled());(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"ConvexTrimesh"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn plane_ok(){let s=BtConvexTriangleMeshShape::new(vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],vec![[0,1,2]]);assert_eq!(s.plane(0).unwrap().0,[0.0,0.0,1.0]);}}
