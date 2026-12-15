//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPolyhedralContactClipping.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPolyhedralContactClipping.cpp";
pub const ORIGINAL_LINES: u32 = 548;
pub const STATUS: &str = "written-partial: TestInternalObjects internal-object heuristic and debug test counters not ported";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self::new(a.x*s,a.y*s,a.z*s,(angle*0.5).cos())}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn angle(self)->Scalar{2.0*clamp(self.normalized().w.abs(),-1.0,1.0).acos()}
 pub fn axis(self)->Vec3{let q=self.normalized();let s=(1.0-q.w*q.w).max(0.0).sqrt();
  if s<1e-9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(q.x/s,q.y/s,q.z/s)}}}
impl std::ops::Mul for Quat{type Output=Self;fn mul(self,o:Self)->Self{Self::new(
 self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
 self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
 self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
 self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z).normalized()}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();
  Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn inverse_apply(self,p:Vec3)->Vec3{self.rotation.conjugate().rotate(p-self.origin)}}

/// One hull face: plane (normal xyz, constant w: n.p + w = 0 locally),
/// vertex indices, and the face across each edge (connected_faces).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct HullFace{pub plane:[Scalar;4],pub indices:Vec<usize>,pub connected_faces:Vec<i32>}
impl HullFace{pub fn normal(&self)->Vec3{Vec3::new(self.plane[0],self.plane[1],self.plane[2])}}
/// Convex polyhedron (btConvexPolyhedron subset used by clipping).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ConvexPolyhedron{pub vertices:Vec<Vec3>,pub faces:Vec<HullFace>,pub edges:Vec<(usize,usize)>}
impl ConvexPolyhedron{
 pub fn support(&self,dir_local:Vec3)->Vec3{let mut best=Vec3::ZERO;let mut bd=Scalar::NEG_INFINITY;
  for v in &self.vertices{let d=v.dot(dir_local);if d>bd{bd=d;best=*v;}}best}
 pub fn project(&self,tr:&Transform,axis:Vec3)->(Scalar,Scalar){
  let mut lo=Scalar::INFINITY;let mut hi=Scalar::NEG_INFINITY;
  for v in &self.vertices{let d=tr.apply(*v).dot(axis);lo=lo.min(d);hi=hi.max(d);}(lo,hi)}
 pub fn centroid(&self,tr:&Transform)->Vec3{if self.vertices.is_empty(){return tr.origin;}
  let mut s=Vec3::ZERO;for v in &self.vertices{s+=tr.apply(*v);}s*(1.0/self.vertices.len() as Scalar)}}
/// Sutherland-Hodgman clip of a polygon against plane n.p+eq<=0 (clipFace).
pub fn clip_face(input:&[Vec3],plane_normal:Vec3,plane_eq:Scalar)->Vec<Vec3>{
 let mut out=Vec::new();if input.is_empty(){return out;}
 let mut prev=input[input.len()-1];let mut d_prev=plane_normal.dot(prev)+plane_eq;
 for &cur in input{let d_cur=plane_normal.dot(cur)+plane_eq;
  if d_cur<=0.0{if d_prev>0.0{let t=d_prev/(d_prev-d_cur);out.push(prev+(cur-prev)*t);}out.push(cur);}
  else if d_prev<=0.0{let t=d_prev/(d_prev-d_cur);out.push(prev+(cur-prev)*t);}
  prev=cur;d_prev=d_cur;}
 out}
/// SAT test on one axis; on overlap returns penetration depth along it.
pub fn test_sep_axis(a:&ConvexPolyhedron,b:&ConvexPolyhedron,ta:&Transform,tb:&Transform,
 axis:Vec3)->Option<Scalar>{let axis=axis.normalized();if axis.length2()<0.5{return None;}
 let (min0,max0)=a.project(ta,axis);let (min1,max1)=b.project(tb,axis);
 let d0=max0-min1;let d1=max1-min0;
 if d0<0.0||d1<0.0{None}else{Some(d0.min(d1))}}
pub fn inverse_transform_point3x3(p:Vec3,tr:&Transform)->Vec3{
 tr.rotation.conjugate().rotate(p)}
/// Closest points parameters between segments a0-a1 and b0-b1
/// (btSegmentsClosestPoints); returns (t_a,t_b,closest_a,closest_b).
pub fn segments_closest_points(a0:Vec3,a1:Vec3,b0:Vec3,b1:Vec3)
 ->(Scalar,Scalar,Vec3,Vec3){
 let dir_a=a1-a0;let dir_b=b1-b0;let trans=b0-a0;
 let la=dir_a.length2();let lb=dir_b.length2();
 if la<1e-12&&lb<1e-12{return (0.0,0.0,a0,b0);}
 if la<1e-12{let tb=clamp(trans.dot(dir_b)/lb,0.0,1.0);return (0.0,tb,a0,b0+dir_b*tb);}
 if lb<1e-12{let ta=clamp(-trans.dot(dir_a)/la,0.0,1.0);return (ta,0.0,a0+dir_a*ta,b0);}
 let dab=dir_a.dot(dir_b);let dat=dir_a.dot(trans);let dbt=dir_b.dot(trans);
 let denom=la*lb-dab*dab;
 let mut ta=if denom>1e-12{(dab*dbt-lb*dat)/denom}else{0.0};
 ta=clamp(ta,0.0,1.0);
 let mut tb=(dab*ta+dbt)/lb;
 if tb<0.0{tb=0.0;ta=clamp(-dat/la,0.0,1.0);}
 else if tb>1.0{tb=1.0;ta=clamp((dab-dat)/la,0.0,1.0);}
 (ta,tb,a0+dir_a*ta,b0+dir_b*tb)}
/// Result of find_separating_axis: normal points from A toward B.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SeparatingAxis{pub normal:Vec3,pub depth:Scalar,pub face_a:Option<usize>,
 pub face_b:Option<usize>,pub edge_a:Option<usize>,pub edge_b:Option<usize>}
/// SAT over face normals of both hulls plus edge-edge cross axes
/// (findSeparatingAxis). None means a separating axis exists.
pub fn find_separating_axis(a:&ConvexPolyhedron,b:&ConvexPolyhedron,
 ta:&Transform,tb:&Transform)->Option<SeparatingAxis>{
 let delta=b.centroid(tb)-a.centroid(ta);
 let mut best:Option<SeparatingAxis>=None;
 let mut consider=|axis:Vec3,fa:Option<usize>,fb:Option<usize>,
   ea:Option<usize>,eb:Option<usize>,best:&mut Option<SeparatingAxis>|->bool{
  let axis=if axis.dot(delta)<0.0{-axis}else{axis};
  match test_sep_axis(a,b,ta,tb,axis){None=>false,
   Some(depth)=>{if best.map_or(true,|x|depth<x.depth){
     *best=Some(SeparatingAxis{normal:axis.normalized(),depth,face_a:fa,face_b:fb,
      edge_a:ea,edge_b:eb});}true}}};
 for (i,f) in a.faces.iter().enumerate(){
  if !consider(ta.apply_dir(f.normal()),Some(i),None,None,None,&mut best){return None;}}
 for (i,f) in b.faces.iter().enumerate(){
  if !consider(tb.apply_dir(f.normal()),None,Some(i),None,None,&mut best){return None;}}
 for (i,&(a0,a1)) in a.edges.iter().enumerate(){
  let ea=ta.apply_dir(a.vertices[a1]-a.vertices[a0]);
  for (j,&(b0,b1)) in b.edges.iter().enumerate(){
   let eb=tb.apply_dir(b.vertices[b1]-b.vertices[b0]);
   let axis=ea.cross(eb);if axis.length2()<1e-10{continue;}
   if !consider(axis,None,None,Some(i),Some(j),&mut best){return None;}}}
 best}
/// Clip world-space polygon `verts_b` against the side planes of the hull-A
/// face most aligned with `separating_normal`, then keep points behind that
/// face plane, returning (point, depth) contacts (clipFaceAgainstHull).
pub fn clip_face_against_hull(separating_normal:Vec3,hull_a:&ConvexPolyhedron,
 ta:&Transform,verts_b:&[Vec3])->Vec<(Vec3,Scalar)>{
 let mut closest:Option<usize>=None;let mut dmin=Scalar::INFINITY;
 for (i,f) in hull_a.faces.iter().enumerate(){
  let d=ta.apply_dir(f.normal()).dot(separating_normal);
  if d<dmin{dmin=d;closest=Some(i);}}
 let Some(fi)=closest else{return Vec::new()};
 let face=&hull_a.faces[fi];
 let mut poly:Vec<Vec3>=verts_b.to_vec();
 for (e,&vi) in face.indices.iter().enumerate(){
  let other=face.connected_faces.get(e).copied().unwrap_or(-1);
  let (n,eq)=if other>=0&&(other as usize)<hull_a.faces.len(){
    let of=&hull_a.faces[other as usize];let n=ta.apply_dir(of.normal());
    (n,of.plane[3]-n.dot(ta.origin))}
   else{ // fall back to plane through edge, perpendicular to face
    let v0=ta.apply(hull_a.vertices[vi]);
    let v1=ta.apply(hull_a.vertices[face.indices[(e+1)%face.indices.len()]]);
    let n=(v1-v0).cross(ta.apply_dir(face.normal())).normalized();
    (n,-n.dot(v0))};
  poly=clip_face(&poly,n,eq);if poly.is_empty(){break;}}
 let n=ta.apply_dir(face.normal());let eq=face.plane[3]-n.dot(ta.origin);
 poly.into_iter().filter_map(|p|{let depth=-(n.dot(p)+eq);
  if depth>=-1e-9{Some((p,depth.max(0.0)))}else{None}}).collect()}
/// Full hull-vs-hull clipping (clipHullAgainstHull): pick B's reference
/// face opposing the normal, clip it against A, return contact points.
pub fn clip_hull_against_hull(separating_normal:Vec3,a:&ConvexPolyhedron,
 b:&ConvexPolyhedron,ta:&Transform,tb:&Transform)->Vec<(Vec3,Scalar)>{
 let mut closest:Option<usize>=None;let mut dmax=Scalar::NEG_INFINITY;
 for (i,f) in b.faces.iter().enumerate(){
  let d=tb.apply_dir(f.normal()).dot(separating_normal);
  if d>dmax{dmax=d;closest=Some(i);}}
 let Some(fi)=closest else{return Vec::new()};
 let verts:Vec<Vec3>=b.faces[fi].indices.iter()
  .map(|&i|tb.apply(b.vertices[i])).collect();
 clip_face_against_hull(separating_normal,a,ta,&verts)}
#[cfg(test)]mod tests{use super::*;
 fn cube()->ConvexPolyhedron{let mut v=Vec::new();
  for x in[-1.0,1.0]{for y in[-1.0,1.0]{for z in[-1.0,1.0]{v.push(Vec3::new(x,y,z));}}}
  let mk=|n:Vec3,idx:Vec<usize>|HullFace{plane:[n.x,n.y,n.z,-1.0],indices:idx,
   connected_faces:vec![-1;4]};
  ConvexPolyhedron{vertices:v,edges:vec![(0,1),(0,2),(0,4)],
   faces:vec![mk(Vec3::new(1.0,0.0,0.0),vec![4,5,7,6]),
    mk(Vec3::new(-1.0,0.0,0.0),vec![0,2,3,1]),
    mk(Vec3::new(0.0,1.0,0.0),vec![2,6,7,3]),
    mk(Vec3::new(0.0,-1.0,0.0),vec![0,1,5,4]),
    mk(Vec3::new(0.0,0.0,1.0),vec![1,3,7,5]),
    mk(Vec3::new(0.0,0.0,-1.0),vec![0,4,6,2])]}}
 #[test]fn clip_keeps_inside(){let p=vec![Vec3::new(-1.0,-1.0,0.0),Vec3::new(1.0,-1.0,0.0),
   Vec3::new(1.0,1.0,0.0),Vec3::new(-1.0,1.0,0.0)];
  assert_eq!(clip_face(&p,Vec3::new(1.0,0.0,0.0),0.0).len(),4);}
 #[test]fn separated_cubes(){let c=cube();let t=Transform::new(Vec3::new(5.0,0.0,0.0),Quat::IDENTITY);
  assert!(find_separating_axis(&c,&c,&Transform::IDENTITY,&t).is_none());}
 #[test]fn overlapping_cubes_have_contacts(){let c=cube();
  let t=Transform::new(Vec3::new(1.5,0.0,0.0),Quat::IDENTITY);
  let axis=find_separating_axis(&c,&c,&Transform::IDENTITY,&t).unwrap();
  assert!((axis.depth-0.5).abs()<1e-9);
  assert!(!clip_hull_against_hull(axis.normal,&c,&c,&Transform::IDENTITY,&t).is_empty());}}
