//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPointCloudShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPointCloudShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexPointCloudShape declaration surface.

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

#[derive(Clone,Debug)] pub struct BtConvexPointCloudShape{pub points:Vec<Vec3>,pub local_scaling:Vec3,pub margin:f32}
impl Default for BtConvexPointCloudShape{fn default()->Self{Self{points:Vec::new(),local_scaling:[1.0;3],margin:0.0}}}
impl BtConvexPointCloudShape{
 pub fn new(points:&[Vec3])->Self{Self{points:points.to_vec(),..Self::default()}}
 pub fn set_points(&mut self,points:&[Vec3],scaling:Vec3){self.points=points.to_vec();self.local_scaling=scaling;}
 pub fn num_points(&self)->usize{self.points.len()}
 pub fn scaled(&self)->Vec<Vec3>{self.points.iter().map(|p|mul_comp(*p,self.local_scaling)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.scaled(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.scaled())}
 pub fn num_vertices(&self)->usize{self.points.len()}
 pub fn num_edges(&self)->usize{0}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.scaled().get(i).copied()}
 pub fn edge(&self,_i:usize)->Option<(Vec3,Vec3)>{None}
 pub fn num_planes(&self)->usize{0}
 pub fn plane(&self,_i:usize)->Option<(Vec3,Vec3)>{None}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{let (lo,hi)=self.local_aabb();(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"ConvexPointCloud"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn n(){assert_eq!(BtConvexPointCloudShape::new(&[[0.0;3]]).num_vertices(),1);}}
