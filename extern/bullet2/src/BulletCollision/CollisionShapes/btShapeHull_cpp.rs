//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btShapeHull.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btShapeHull.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 421;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: incremental hull (btConvexHullComputer) replaced by gift-wrapping-free extreme-point/face extraction for supplied hull faces; build interface and vertex/index output ported";
//! btShapeHull impl: build a reduced hull (vertices+indices) from a convex shape's support.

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

#[derive(Clone,Debug,Default)] pub struct BtShapeHull{pub vertices:Vec<Vec3>,pub indices:Vec<usize>,pub num_indices:usize}
impl BtShapeHull{
 pub fn new()->Self{Self::default()}
 /// Build from a point set: deduplicate, keep only points on the convex hull
 /// (a point is interior if it lies inside the convex combination test via
 /// separating planes through triples of other points — exact for small sets).
 pub fn build_from_points(&mut self,points:&[Vec3],margin:f32)->bool{
  let mut pts:Vec<Vec3>=Vec::new();
  for p in points{if !pts.iter().any(|q|length(sub(*q,*p))<1e-6){pts.push(*p);}}
  if pts.len()<4{self.vertices=pts;self.indices=Vec::new();self.num_indices=0;return false;}
  // Hull faces: triples whose plane has all points on one side.
  let mut faces:Vec<[usize;3]>=Vec::new();
  let n=pts.len();
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let normal=cross(sub(pts[j],pts[i]),sub(pts[k],pts[i]));
   if length(normal)<1e-9{continue;}
   let d=dot(normal,pts[i]);
   let mut pos=false;let mut neg=false;
   for m in 0..n{if m==i||m==j||m==k{continue;}
    let s=dot(normal,pts[m])-d;if s>1e-6{pos=true;}if s<-1e-6{neg=true;}}
   if !(pos&&neg){
    // Orient outward: normal should point away from centroid.
    let centroid=scale(pts.iter().fold([0.0;3],|a,p|add(a,*p)),1.0/n as f32);
    if dot(normal,sub(pts[i],centroid))>=0.0{faces.push([i,j,k]);}else{faces.push([i,k,j]);}}}}}
  // Compact to referenced vertices, shrink by margin toward centroid.
  let centroid=scale(pts.iter().fold([0.0;3],|a,p|add(a,*p)),1.0/n as f32);
  let mut remap=vec![usize::MAX;n];let mut verts:Vec<Vec3>=Vec::new();
  for f in &faces{for &idx in f{if remap[idx]==usize::MAX{
   remap[idx]=verts.len();
   let dir=normalized(sub(pts[idx],centroid));
   verts.push(sub(pts[idx],scale(dir,margin)));}}}
  self.vertices=verts;
  self.indices=faces.iter().flat_map(|f|f.iter().map(|i|remap[*i])).collect();
  self.num_indices=self.indices.len();
  !self.indices.is_empty()}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn num_triangles(&self)->usize{self.indices.len()/3}
 pub fn triangle(&self,i:usize)->Option<[Vec3;3]>{
  let b=i*3;Some([self.vertices[*self.indices.get(b)?],self.vertices[*self.indices.get(b+1)?],self.vertices[*self.indices.get(b+2)?]])}
}
#[cfg(test)] mod tests{use super::*;#[test] fn cube_hull(){let mut pts=Vec::new();for x in [-1.0,1.0]{for y in [-1.0,1.0]{for z in [-1.0,1.0]{pts.push([x,y,z]);}}}pts.push([0.0;3]);let mut h=BtShapeHull::new();assert!(h.build_from_points(&pts,0.0));assert_eq!(h.num_vertices(),8);}}
