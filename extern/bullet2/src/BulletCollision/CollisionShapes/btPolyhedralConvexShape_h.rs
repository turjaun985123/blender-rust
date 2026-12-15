//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btPolyhedralConvexShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btPolyhedralConvexShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btPolyhedralConvexShape + caching variant declarations.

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

#[derive(Clone,Debug)] pub struct BtConvexPolyhedron{pub vertices:Vec<Vec3>,pub faces:Vec<Vec<usize>>}
#[derive(Clone,Debug)] pub struct BtPolyhedralConvexShape{pub polyhedron:Option<BtConvexPolyhedron>,pub local_scaling:Vec3,pub margin:f32}
impl BtPolyhedralConvexShape{
 pub fn new(polyhedron:BtConvexPolyhedron)->Self{Self{polyhedron:Some(polyhedron),local_scaling:[1.0;3],margin:0.04}}
 pub fn convex_polyhedron(&self)->Option<&BtConvexPolyhedron>{self.polyhedron.as_ref()}
 pub fn initialize_polyhedral_features(&mut self,vertices:Vec<Vec3>,faces:Vec<Vec<usize>>){self.polyhedron=Some(BtConvexPolyhedron{vertices,faces});}
 fn verts(&self)->Vec<Vec3>{self.polyhedron.as_ref().map(|p|p.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect()).unwrap_or_default()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.verts(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_vertices(&self)->usize{self.polyhedron.as_ref().map(|p|p.vertices.len()).unwrap_or(0)}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.verts().get(i).copied()}
 pub fn num_planes(&self)->usize{self.polyhedron.as_ref().map(|p|p.faces.len()).unwrap_or(0)}
 pub fn plane(&self,i:usize)->Option<(Vec3,Vec3)>{
  let p=self.polyhedron.as_ref()?;let f=p.faces.get(i)?;if f.len()<3{return None;}
  let a=self.vertex(f[0])?;let b=self.vertex(f[1])?;let c=self.vertex(f[2])?;
  Some((normalized(cross(sub(b,a),sub(c,a))),a))}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{
  let (lo,hi)=aabb_of(&self.verts());(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.verts())}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
}
#[derive(Clone,Debug)] pub struct BtPolyhedralConvexAabbCachingShape{pub base:BtPolyhedralConvexShape,pub local_aabb_min:Vec3,pub local_aabb_max:Vec3,pub is_local_aabb_valid:bool}
impl BtPolyhedralConvexAabbCachingShape{
 pub fn new(base:BtPolyhedralConvexShape)->Self{let (lo,hi)=base.local_aabb();Self{base,local_aabb_min:lo,local_aabb_max:hi,is_local_aabb_valid:true}}
 pub fn recalc_local_aabb(&mut self){let (lo,hi)=self.base.local_aabb();self.local_aabb_min=lo;self.local_aabb_max=hi;self.is_local_aabb_valid=true;}
 pub fn set_local_scaling(&mut self,s:Vec3){self.base.set_local_scaling(s);self.recalc_local_aabb();}
}
#[cfg(test)] mod tests{use super::*;#[test] fn poly(){let s=BtPolyhedralConvexShape::new(BtConvexPolyhedron{vertices:vec![[1.0,0.0,0.0]],faces:vec![]});assert_eq!(s.num_vertices(),1);}}
