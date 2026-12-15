//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btRaycastCallback.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btRaycastCallback.cpp";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written";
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

pub const FLAG_FILTER_BACKFACES:u32=1;
pub const FLAG_KEEP_UNFLIPPED_NORMAL:u32=2;
pub const FLAG_USE_SUBSIMPLEX_CONVEX_CAST_RAYTEST:u32=4;
pub const FLAG_USE_GJK_CONVEX_CAST_RAYTEST:u32=8;
pub const FLAG_USE_SUBSIMPLEX_CONVEX_CAST_PENETRATION:u32=16;
/// A ray hit reported to callbacks (LocalRayResult).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LocalRayResult{pub collision_object:u64,pub part_id:i32,
 pub triangle_index:i32,pub hit_fraction:Scalar,pub hit_normal:Vec3}
/// btTriangleRaycastCallback: intersects a ray with streamed triangles,
/// keeping the closest hit fraction.
#[derive(Clone,Debug,PartialEq)]
pub struct TriangleRaycastCallback{pub from:Vec3,pub to:Vec3,pub flags:u32,
 pub hit_fraction:Scalar,pub hit_normal:Vec3,pub part_id:i32,pub triangle_index:i32}
impl TriangleRaycastCallback{
 pub fn new(from:Vec3,to:Vec3,flags:u32)->Self{Self{from,to,flags,
  hit_fraction:1.0,hit_normal:Vec3::ZERO,part_id:-1,triangle_index:-1}}
 /// Process one triangle; returns the new closest fraction if hit.
 /// Backface filtering and unflipped-normal behaviour follow the flags.
 pub fn process_triangle(&mut self,tri:[Vec3;3],part_id:i32,triangle_index:i32)
  ->Option<Scalar>{
  let e1=tri[1]-tri[0];let e2=tri[2]-tri[0];
  let mut normal=e1.cross(e2);
  let dir=self.to-self.from;
  let dist_a=normal.dot(self.from-tri[0]);
  let dist_b=normal.dot(self.to-tri[0]);
  if self.flags&FLAG_FILTER_BACKFACES!=0&&dist_a>0.0{return None;}
  if dist_a*dist_b>0.0{return None;} // same side: no crossing
  let denom=dist_a-dist_b;if denom.abs()<1e-12{return None;}
  let fraction=dist_a/denom;
  if fraction<0.0||fraction>self.hit_fraction{return None;}
  let point=self.from+dir*fraction;
  // Barycentric inside test via sub-triangle areas along the normal.
  let c0=(tri[1]-tri[0]).cross(point-tri[0]).dot(normal);
  let c1=(tri[2]-tri[1]).cross(point-tri[1]).dot(normal);
  let c2=(tri[0]-tri[2]).cross(point-tri[2]).dot(normal);
  if c0<0.0||c1<0.0||c2<0.0{return None;}
  if normal.dot(dir)>0.0&&self.flags&FLAG_KEEP_UNFLIPPED_NORMAL==0{normal=-normal;}
  self.hit_fraction=fraction;self.hit_normal=normal.normalized();
  self.part_id=part_id;self.triangle_index=triangle_index;
  Some(fraction)}
 pub fn hit_point(&self)->Vec3{self.from+(self.to-self.from)*self.hit_fraction}}
/// btConvexCast::CastResult / ray result callback base behaviour:
/// add_single_result keeps the closest hit and reports its fraction so
/// the caller can prune the search.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ClosestRayResultCallback{pub from:Vec3,pub to:Vec3,
 pub closest_hit_fraction:Scalar,pub collision_object:Option<u64>,
 pub hit_point:Vec3,pub hit_normal:Vec3,pub flags:u32}
impl ClosestRayResultCallback{
 pub fn new(from:Vec3,to:Vec3)->Self{Self{from,to,closest_hit_fraction:1.0,
  collision_object:None,hit_point:Vec3::ZERO,hit_normal:Vec3::ZERO,flags:0}}
 pub fn has_hit(&self)->bool{self.collision_object.is_some()}
 pub fn add_single_result(&mut self,r:LocalRayResult)->Scalar{
  if r.hit_fraction<self.closest_hit_fraction{
   self.closest_hit_fraction=r.hit_fraction;
   self.collision_object=Some(r.collision_object);
   self.hit_normal=r.hit_normal;
   self.hit_point=self.from+(self.to-self.from)*r.hit_fraction;}
  self.closest_hit_fraction}}
/// AllHitsRayResultCallback: collects every hit, unsorted as upstream.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct AllHitsRayResultCallback{pub from:Vec3,pub to:Vec3,
 pub results:Vec<LocalRayResult>,pub hit_points:Vec<Vec3>,pub flags:u32}
impl AllHitsRayResultCallback{
 pub fn new(from:Vec3,to:Vec3)->Self{Self{from,to,results:Vec::new(),
  hit_points:Vec::new(),flags:0}}
 pub fn has_hit(&self)->bool{!self.results.is_empty()}
 pub fn add_single_result(&mut self,r:LocalRayResult)->Scalar{
  self.hit_points.push(self.from+(self.to-self.from)*r.hit_fraction);
  self.results.push(r);1.0} // never prunes
 pub fn closest(&self)->Option<&LocalRayResult>{
  self.results.iter().min_by(|a,b|a.hit_fraction.total_cmp(&b.hit_fraction))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn triangle_hit(){let mut cb=TriangleRaycastCallback::new(
   Vec3::new(0.25,0.25,1.0),Vec3::new(0.25,0.25,-1.0),0);
  let f=cb.process_triangle([Vec3::ZERO,Vec3::new(1.0,0.0,0.0),
   Vec3::new(0.0,1.0,0.0)],0,7).unwrap();
  assert!((f-0.5).abs()<1e-9);assert_eq!(cb.triangle_index,7);}
 #[test]fn backface_filtered(){let mut cb=TriangleRaycastCallback::new(
   Vec3::new(0.25,0.25,1.0),Vec3::new(0.25,0.25,-1.0),FLAG_FILTER_BACKFACES);
  // normal +z, ray starts on positive side: kept; flipped winding: culled
  assert!(cb.process_triangle([Vec3::ZERO,Vec3::new(0.0,1.0,0.0),
   Vec3::new(1.0,0.0,0.0)],0,0).is_none());}
 #[test]fn closest_wins(){let mut cb=ClosestRayResultCallback::new(Vec3::ZERO,Vec3::new(0.0,0.0,10.0));
  let mk=|id,f|LocalRayResult{collision_object:id,part_id:0,triangle_index:0,
   hit_fraction:f,hit_normal:Vec3::new(0.0,0.0,-1.0)};
  cb.add_single_result(mk(1,0.8));cb.add_single_result(mk(2,0.3));
  cb.add_single_result(mk(3,0.9));
  assert_eq!(cb.collision_object,Some(2));}}
