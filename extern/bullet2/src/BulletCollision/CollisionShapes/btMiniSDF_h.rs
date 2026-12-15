//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMiniSDF.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMiniSDF.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 127;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMiniSDF declarations: domain box, shape matrix/gradients, cell, SDF.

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

#[derive(Clone,Copy,Debug)] pub struct BtMultiIndex{pub x:i32,pub y:i32,pub z:i32}
#[derive(Clone,Debug)] pub struct BtAlignedBox3d{pub min:Vec3,pub max:Vec3}
impl BtAlignedBox3d{
 pub fn min(&self)->Vec3{self.min} pub fn max(&self)->Vec3{self.max}
 pub fn extents(&self)->Vec3{sub(self.max,self.min)}
 pub fn volume(&self)->f32{let e=self.extents();e[0]*e[1]*e[2]}
 pub fn contains(&self,p:Vec3)->bool{(0..3).all(|i|p[i]>=self.min[i]&&p[i]<=self.max[i])}}
#[derive(Clone,Debug)] pub struct BtShapeMatrix{pub rows:[Vec3;3]}
impl BtShapeMatrix{
 pub fn identity()->Self{Self{rows:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}
 pub fn apply(&self,v:Vec3)->Vec3{[dot(self.rows[0],v),dot(self.rows[1],v),dot(self.rows[2],v)]}
 pub fn transpose_apply(&self,v:Vec3)->Vec3{[self.rows[0][0]*v[0]+self.rows[1][0]*v[1]+self.rows[2][0]*v[2],self.rows[0][1]*v[0]+self.rows[1][1]*v[1]+self.rows[2][1]*v[2],self.rows[0][2]*v[0]+self.rows[1][2]*v[1]+self.rows[2][2]*v[2]]}}
#[derive(Clone,Debug,Default)] pub struct BtShapeGradients{pub grad_x:Vec3,pub grad_y:Vec3,pub grad_z:Vec3}
#[derive(Clone,Copy,Debug,Default)] pub struct BtCell32{pub child_index:u32,pub sign:bool}
#[derive(Clone,Debug)] pub struct BtMiniSdf{pub domain:BtAlignedBox3d,pub is_valid:bool,pub nodes:Vec<Vec<f64>>,pub cells:Vec<Vec<BtCell32>>}
impl BtMiniSdf{
 pub fn new(domain:BtAlignedBox3d)->Self{Self{domain,is_valid:false,nodes:Vec::new(),cells:Vec::new()}}
 pub fn is_valid(&self)->bool{self.is_valid}
 pub fn num_levels(&self)->usize{self.nodes.len()}
 pub fn invalidate(&mut self){self.is_valid=false;self.nodes.clear();self.cells.clear();}
}
#[cfg(test)] mod tests{use super::*;#[test] fn box_vol(){let b=BtAlignedBox3d{min:[0.0;3],max:[2.0,3.0,4.0]};assert_eq!(b.volume(),24.0);}}
