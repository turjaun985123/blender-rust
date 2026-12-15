//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexInternalShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexInternalShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 208;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btConvexInternalShape + AABB-caching variant declarations.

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

#[derive(Clone,Debug)] pub struct BtConvexInternalShape{pub implicit_dimensions:Vec3,pub local_scaling:Vec3,pub collision_margin:f32}
impl BtConvexInternalShape{
 pub fn new(dims:Vec3)->Self{Self{implicit_dimensions:dims,local_scaling:[1.0;3],collision_margin:0.04}}
 pub fn implicit_shape_dimensions(&self)->Vec3{self.implicit_dimensions}
 pub fn set_implicit_shape_dimensions(&mut self,d:Vec3){self.implicit_dimensions=d;}
 pub fn set_safe_margin_dims(&mut self,half:Vec3,mult:f32){let min=half.iter().cloned().fold(f32::INFINITY,f32::min);self.collision_margin=(mult*min).max(0.0);}
 pub fn set_safe_margin(&mut self,min_dim:f32,mult:f32){self.collision_margin=(mult*min_dim).max(0.0);}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{let d=mul_comp(self.implicit_dimensions,self.local_scaling);[d[0]*dir[0].signum(),d[1]*dir[1].signum(),d[2]*dir[2].signum()]}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.collision_margin))}
 pub fn local_aabb(&self)->(Vec3,Vec3){let d=add(mul_comp(self.implicit_dimensions,self.local_scaling),[self.collision_margin;3]);(scale(d,-1.0),d)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn local_scaling_nv(&self)->Vec3{self.local_scaling}
 pub fn margin_nv(&self)->f32{self.collision_margin}
 pub fn preferred_penetration_direction(&self,i:usize)->Option<Vec3>{if i<3{let mut v=[0.0;3];v[i]=1.0;Some(v)}else{None}}
 pub fn serialize_buffer_size(&self)->usize{64}
}
#[derive(Clone,Debug)] pub struct BtConvexInternalShapeData{pub local_scaling:Vec3,pub implicit_dimensions:Vec3,pub collision_margin:f32,pub padding:i32}
#[derive(Clone,Debug)] pub struct BtConvexInternalAabbCachingShape{pub base:BtConvexInternalShape,pub local_aabb_min:Vec3,pub local_aabb_max:Vec3,pub is_local_aabb_valid:bool}
impl BtConvexInternalAabbCachingShape{
 pub fn new(dims:Vec3)->Self{let mut s=Self{base:BtConvexInternalShape::new(dims),local_aabb_min:[0.0;3],local_aabb_max:[0.0;3],is_local_aabb_valid:false};s.recalc_local_aabb();s}
 pub fn set_cached_local_aabb(&mut self,lo:Vec3,hi:Vec3){self.local_aabb_min=lo;self.local_aabb_max=hi;self.is_local_aabb_valid=true;}
 pub fn recalc_local_aabb(&mut self){let (lo,hi)=self.base.local_aabb();self.set_cached_local_aabb(lo,hi);}
 pub fn set_local_scaling(&mut self,s:Vec3){self.base.set_local_scaling(s);self.is_local_aabb_valid=false;self.recalc_local_aabb();}
 pub fn local_aabb(&self)->(Vec3,Vec3){(self.local_aabb_min,self.local_aabb_max)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn cache(){let s=BtConvexInternalAabbCachingShape::new([1.0;3]);assert!(s.is_local_aabb_valid);}}
