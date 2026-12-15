//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPolyhedron.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConvexPolyhedron.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 302;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: initialize/initialize2 face construction from hull planes simplified to supplied faces; containment, projection, inertia ported";
//! btConvexPolyhedron impl: vertices, faces (plane + indices), edges, containment, projection.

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

#[derive(Clone,Debug)] pub struct BtFace{pub indices:Vec<usize>,pub plane:[f32;4]} // n.x + plane[3] <= 0 inside
#[derive(Clone,Debug,Default)] pub struct BtConvexPolyhedron{pub vertices:Vec<Vec3>,pub faces:Vec<BtFace>,pub edges:Vec<(usize,usize)>,pub radius:f32,pub center:Vec3,pub extents:Vec3}
impl BtConvexPolyhedron{
 pub fn new(vertices:Vec<Vec3>,faces:Vec<BtFace>)->Self{let mut s=Self{vertices,faces,..Default::default()};s.initialize();s}
 pub fn initialize(&mut self){
  let (lo,hi)=aabb_of(&self.vertices);self.center=scale(add(lo,hi),0.5);self.extents=scale(sub(hi,lo),0.5);
  self.radius=self.vertices.iter().map(|v|length(sub(*v,self.center))).fold(0.0,f32::max);
  // Derive unique edges from face loops.
  let mut edges:Vec<(usize,usize)>=Vec::new();
  for f in &self.faces{for w in 0..f.indices.len(){let a=f.indices[w];let b=f.indices[(w+1)%f.indices.len()];let e=(a.min(b),a.max(b));if !edges.contains(&e){edges.push(e);}}}
  self.edges=edges;
  // Recompute face planes from first three vertices, oriented away from center.
  for f in &mut self.faces{if f.indices.len()>=3{
   let (a,b,c)=(self.vertices[f.indices[0]],self.vertices[f.indices[1]],self.vertices[f.indices[2]]);
   let mut n=normalized(cross(sub(b,a),sub(c,a)));
   if dot(n,sub(a,self.center))<0.0{n=scale(n,-1.0);}
   f.plane=[n[0],n[1],n[2],-dot(n,a)];}}}
 pub fn test_containment(&self)->bool{self.vertices.iter().all(|v|self.is_inside(*v,1e-4))}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{self.faces.iter().all(|f|f.plane[0]*pt[0]+f.plane[1]*pt[1]+f.plane[2]*pt[2]+f.plane[3]<=tol)}
 pub fn support(&self,dir:Vec3)->Vec3{support_of(&self.vertices,dir)}
 pub fn project(&self,dir:Vec3)->(f32,f32,Vec3,Vec3){let lo=self.support(scale(dir,-1.0));let hi=self.support(dir);(dot(lo,dir),dot(hi,dir),lo,hi)}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  // Inertia from vertex distribution (point-mass approx. scaled to solid).
  if self.vertices.is_empty(){return [0.0;3];}
  let m=mass/self.vertices.len() as f32;let mut out=[0.0;3];
  for v in &self.vertices{let d=sub(*v,self.center);out[0]+=m*(d[1]*d[1]+d[2]*d[2]);out[1]+=m*(d[0]*d[0]+d[2]*d[2]);out[2]+=m*(d[0]*d[0]+d[1]*d[1]);}
  scale(out,0.6)}
 pub fn volume_approx(&self)->f32{
  // Sum tetrahedra from center over triangulated faces.
  let mut vol=0.0;
  for f in &self.faces{for w in 1..f.indices.len().saturating_sub(1){
   let a=sub(self.vertices[f.indices[0]],self.center);let b=sub(self.vertices[f.indices[w]],self.center);let c=sub(self.vertices[f.indices[w+1]],self.center);
   vol+=dot(a,cross(b,c)).abs()/6.0;}}vol}
}
#[cfg(test)] mod tests{use super::*;#[test] fn box_poly(){let v=vec![[-1.0,-1.0,-1.0],[1.0,-1.0,-1.0],[1.0,1.0,-1.0],[-1.0,1.0,-1.0],[-1.0,-1.0,1.0],[1.0,-1.0,1.0],[1.0,1.0,1.0],[-1.0,1.0,1.0]];
 let faces=vec![BtFace{indices:vec![0,1,2,3],plane:[0.0;4]},BtFace{indices:vec![4,5,6,7],plane:[0.0;4]},BtFace{indices:vec![0,1,5,4],plane:[0.0;4]},BtFace{indices:vec![2,3,7,6],plane:[0.0;4]},BtFace{indices:vec![1,2,6,5],plane:[0.0;4]},BtFace{indices:vec![0,3,7,4],plane:[0.0;4]}];
 let p=BtConvexPolyhedron::new(v,faces);assert!(p.is_inside([0.0;3],1e-4));assert!((p.volume_approx()-8.0).abs()<0.01);}}
