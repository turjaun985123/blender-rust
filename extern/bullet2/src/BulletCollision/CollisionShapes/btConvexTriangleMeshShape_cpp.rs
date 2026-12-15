//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexTriangleMeshShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexTriangleMeshShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 283;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: principal-axis transform eigen-decomposition approximated via covariance power iteration; support/vertex/inertia ported";
//! btConvexTriangleMeshShape impl: convex hull of mesh vertices.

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
 pub fn scaled_vertices(&self)->Vec<Vec3>{self.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.scaled_vertices(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.scaled_vertices().get(i).copied()}
 pub fn num_edges(&self)->usize{let mut e:Vec<(usize,usize)>=Vec::new();for t in &self.indices{for w in 0..3{let a=t[w];let b=t[(w+1)%3];let k=(a.min(b),a.max(b));if !e.contains(&k){e.push(k);}}}e.len()}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.scaled_vertices())}
 pub fn centroid(&self)->Vec3{if self.vertices.is_empty(){return [0.0;3];}let mut s=[0.0;3];for v in self.scaled_vertices(){s=add(s,v);}scale(s,1.0/self.vertices.len() as f32)}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{let (lo,hi)=self.local_aabb();(0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol)}
 /// Principal axes via covariance power iteration + deflation; returns (axes, inertia diag, volume approx).
 pub fn calculate_principal_axis_transform(&self)->([Vec3;3],Vec3,f32){
  let c=self.centroid();let mut cov=[[0.0f32;3];3];
  for v in self.scaled_vertices(){let d=sub(v,c);for i in 0..3{for j in 0..3{cov[i][j]+=d[i]*d[j];}}}
  let n=self.vertices.len().max(1) as f32;for i in 0..3{for j in 0..3{cov[i][j]/=n;}}
  let mut axes=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];let mut vals=[0.0;3];
  let mut m=cov;
  for k in 0..3{let mut v=axes[k];
   for _ in 0..32{let nv=[dot(m[0],v),dot(m[1],v),dot(m[2],v)];if length(nv)<1e-12{break;}v=normalized(nv);}
   vals[k]=dot(v,[dot(m[0],v),dot(m[1],v),dot(m[2],v)]);axes[k]=v;
   for i in 0..3{for j in 0..3{m[i][j]-=vals[k]*v[i]*v[j];}}}
  let inertia=[vals[1]+vals[2],vals[0]+vals[2],vals[0]+vals[1]];
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);
  (axes,inertia,e[0]*e[1]*e[2]*0.5)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"ConvexTrimesh"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn tri(){let s=BtConvexTriangleMeshShape::new(vec![[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],vec![[0,1,2]]);assert_eq!(s.num_edges(),3);}}
