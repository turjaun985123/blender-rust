//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTetrahedronShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTetrahedronShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 203;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTetrahedronShape / btBU_Simplex1to4 impl: simplex of 1-4 points, support, inside, inertia.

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
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.vertices.get(i).map(|v|mul_comp(*v,self.local_scaling))}
 pub fn scaled(&self)->Vec<Vec3>{self.vertices.iter().map(|v|mul_comp(*v,self.local_scaling)).collect()}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.scaled(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_edges(&self)->usize{match self.vertices.len(){2=>1,3=>3,4=>6,_=>0}}
 pub fn edge(&self,i:usize)->Option<(Vec3,Vec3)>{
  let pairs=[(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)];
  let (a,b)=*pairs.get(i)?;Some((self.vertex(a)?,self.vertex(b)?))}
 pub fn num_planes(&self)->usize{if self.vertices.len()==4{4}else if self.vertices.len()==3{1}else{0}}
 pub fn plane(&self,i:usize)->Option<(Vec3,Vec3)>{
  let faces=[[0,2,1],[0,1,3],[1,2,3],[2,0,3]];
  let f=faces.get(i)?;let a=self.vertex(f[0])?;let b=self.vertex(f[1])?;let c=self.vertex(f[2])?;
  let centroid=self.centroid();let mut n=normalized(cross(sub(b,a),sub(c,a)));
  if dot(n,sub(a,centroid))<0.0{n=scale(n,-1.0);}Some((n,a))}
 pub fn centroid(&self)->Vec3{
  if self.vertices.is_empty(){return [0.0;3];}
  scale(self.scaled().iter().fold([0.0;3],|a,p|add(a,*p)),1.0/self.vertices.len() as f32)}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{
  if self.vertices.len()<4{let (lo,hi)=aabb_of(&self.scaled());return (0..3).all(|i|pt[i]>=lo[i]-tol&&pt[i]<=hi[i]+tol);}
  (0..4).all(|i|match self.plane(i){Some((n,a))=>dot(n,sub(pt,a))<=tol,None=>true})}
 pub fn volume(&self)->f32{
  if self.vertices.len()<4{return 0.0;}
  let v=self.scaled();dot(sub(v[1],v[0]),cross(sub(v[2],v[0]),sub(v[3],v[0]))).abs()/6.0}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  // Solid tetrahedron inertia approx via vertex distribution.
  if self.vertices.is_empty(){return [0.0;3];}
  let c=self.centroid();let m=mass/self.vertices.len() as f32;let mut out=[0.0;3];
  for v in self.scaled(){let d=sub(v,c);out[0]+=m*(d[1]*d[1]+d[2]*d[2]);out[1]+=m*(d[0]*d[0]+d[2]*d[2]);out[2]+=m*(d[0]*d[0]+d[1]*d[1]);}
  scale(out,0.5)}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"btBU_Simplex1to4"}
}
pub type BtTetrahedronShape=BtBuSimplex1to4;
#[cfg(test)] mod tests{use super::*;#[test] fn tet_vol(){let mut s=BtBuSimplex1to4::new();for v in [[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]{s.add_vertex(v);}assert!((s.volume()-1.0/6.0).abs()<1e-6);assert!(s.is_inside([0.1,0.1,0.1],1e-4));}}
