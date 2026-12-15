//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btConvexPlaneCollisionAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvexPlaneCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->f32{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:f32)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_center_half(c:Vec3,h:Vec3)->Self{Self::new(c-h,c+h)}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(self)->Vec3{(self.max-self.min)*0.5}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&self.max.x>=o.min.x&&self.min.y<=o.max.y&&self.max.y>=o.min.y&&self.min.z<=o.max.z&&self.max.z>=o.min.z}
 pub fn contains_point(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn expanded(self,m:f32)->Self{Self::new(self.min-Vec3::splat(m),self.max+Vec3::splat(m))}
 pub fn union(self,o:Self)->Self{Self::new(self.min.min(o.min),self.max.max(o.max))}
 /// Slab ray test; returns (t_enter,t_exit) in units of `dir`.
 pub fn ray_interval(self,origin:Vec3,dir:Vec3)->Option<(f32,f32)>{
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::INFINITY);
  for i in 0..3{let (o,d,a,b)=(origin.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
   if d.abs()<1e-12{if o<a||o>b{return None;}}
   else{let (mut t0,mut t1)=((a-o)/d,(b-o)/d);if t0>t1{std::mem::swap(&mut t0,&mut t1);}lo=lo.max(t0);hi=hi.min(t1);if lo>hi{return None;}}}
  Some((lo,hi))}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Plane{pub normal:Vec3,pub constant:f32} // normal.p + constant = 0, unit normal
impl Plane{
 pub fn new(normal:Vec3,constant:f32)->Self{let l=normal.length();if l>1e-12{Self{normal:normal/l,constant:constant/l}}else{Self{normal:Vec3::new(0.0,1.0,0.0),constant}}}
 pub fn signed_distance(&self,p:Vec3)->f32{self.normal.dot(p)+self.constant}
 pub fn project(&self,p:Vec3)->Vec3{p-self.normal*self.signed_distance(p)}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactPoint{pub position_on_plane:Vec3,pub position_on_convex:Vec3,pub normal_on_plane:Vec3,pub distance:f32}
/// Convex-vs-plane contact from the convex support point deepest below the
/// plane (btConvexPlaneCollisionAlgorithm::processCollision core). `support`
/// returns the extreme point of the convex shape in a world direction.
/// Distance is negative when penetrating; reported when below `threshold`.
pub fn convex_plane_contact<F:Fn(Vec3)->Vec3>(plane:&Plane,support:F,threshold:f32,is_swapped:bool)->Option<ContactPoint>{
 let deepest=support(-plane.normal);
 let distance=plane.signed_distance(deepest);
 if distance>threshold{return None;}
 let on_plane=plane.project(deepest);
 // Upstream flips the reported normal when the plane is body A (swapped).
 let normal=if is_swapped{-plane.normal}else{plane.normal};
 Some(ContactPoint{position_on_plane:on_plane,position_on_convex:deepest,normal_on_plane:normal,distance})}

/// calculateTimeOfImpact: fraction at which the convex shape, translating
/// with `velocity`, first touches the plane. The support depth along the
/// plane normal changes linearly under pure translation, so this is exact.
pub fn calculate_time_of_impact<F:Fn(Vec3)->Vec3>(plane:&Plane,support:F,velocity:Vec3)->f32{
 let deepest=support(-plane.normal);
 let dist=plane.signed_distance(deepest);
 if dist<=0.0{return 0.0;}
 let approach=-plane.normal.dot(velocity);
 if approach<=1e-12{return 1.0;}
 let t=dist/approach;if t<=1.0{t}else{1.0}}
/// processCollision with manifold bookkeeping: returns the contact and
/// whether a manifold must be allocated (first contact) or released.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ManifoldAction{None,Allocate,Release}
pub fn process_collision<F:Fn(Vec3)->Vec3>(plane:&Plane,support:F,threshold:f32,is_swapped:bool,has_manifold:bool)->(Option<ContactPoint>,ManifoldAction){
 let c=convex_plane_contact(plane,support,threshold,is_swapped);
 let action=match(c.is_some(),has_manifold){(true,false)=>ManifoldAction::Allocate,(false,true)=>ManifoldAction::Release,_=>ManifoldAction::None};
 (c,action)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn toi_falling_sphere(){let plane=Plane::new(Vec3::new(0.0,1.0,0.0),0.0);
  let t=calculate_time_of_impact(&plane,|d|Vec3::new(0.0,2.0,0.0)+d.normalized()*0.5,Vec3::new(0.0,-3.0,0.0));
  assert!((t-0.5).abs()<1e-6);}
 #[test]fn manifold_actions(){let plane=Plane::new(Vec3::new(0.0,1.0,0.0),0.0);
  let (_,a)=process_collision(&plane,|d|Vec3::new(0.0,5.0,0.0)+d.normalized()*0.5,0.0,false,true);
  assert_eq!(a,ManifoldAction::Release);}}
