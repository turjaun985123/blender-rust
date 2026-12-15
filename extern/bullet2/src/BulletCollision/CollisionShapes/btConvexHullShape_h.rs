//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexHullShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexHullShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 116;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexHullShape declaration: points, scaling, margin, polyhedral queries.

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

#[derive(Clone,Debug)] pub struct BtConvexHullShape{pub unscaled_points:Vec<Vec3>,pub local_scaling:Vec3,pub margin:f32}
impl Default for BtConvexHullShape{fn default()->Self{Self{unscaled_points:Vec::new(),local_scaling:[1.0;3],margin:0.04}}}
impl BtConvexHullShape{
 pub fn new(points:&[Vec3])->Self{Self{unscaled_points:points.to_vec(),..Self::default()}}
 pub fn add_point(&mut self,p:Vec3){self.unscaled_points.push(p);}
 pub fn unscaled_points(&self)->&[Vec3]{&self.unscaled_points}
 pub fn points(&self)->Vec<Vec3>{self.unscaled_points.iter().map(|p|mul_comp(*p,self.local_scaling)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.points(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn project(&self,dir:Vec3)->(f32,f32){(dot(self.support_without_margin(scale(dir,-1.0)),dir),dot(self.support_without_margin(dir),dir))}
 pub fn num_vertices(&self)->usize{self.unscaled_points.len()}
 pub fn num_edges(&self)->usize{0} // hull edges require btShapeHull; upstream returns polyhedron count when built
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.points().get(i).copied()}
 pub fn edge(&self,_i:usize)->Option<(Vec3,Vec3)>{None}
 pub fn num_planes(&self)->usize{0}
 pub fn plane(&self,_i:usize)->Option<(Vec3,Vec3)>{None}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{let (lo,hi)=aabb_of(&self.points());(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"Convex"}
 pub fn serialize_buffer_size(&self)->usize{16+self.unscaled_points.len()*12}
}
#[derive(Clone,Debug)] pub struct BtConvexHullShapeData{pub collision_margin:f32,pub num_points:i32}
impl BtConvexHullShape{pub fn serialize_data(&self)->BtConvexHullShapeData{BtConvexHullShapeData{collision_margin:self.margin,num_points:self.num_vertices() as i32}}}
#[cfg(test)] mod tests{use super::*;#[test] fn pts(){let s=BtConvexHullShape::new(&[[1.0,2.0,3.0]]);assert_eq!(s.vertex(0),Some([1.0,2.0,3.0]));}}
