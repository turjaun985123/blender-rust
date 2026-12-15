//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyLinkCollider.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyLinkCollider.h";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: collision-object base reduced to transform/AABB state; serialization structs reduced to capture/apply";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn from_axis_angle(axis:Vec3,angle:Scalar)->Self{let h=angle*0.5;let a=axis.normalized();
  Self::new(a.x*h.sin(),a.y*h.sin(),a.z*h.sin(),h.cos())}
 pub fn length2(self)->Scalar{self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w}
 pub fn normalized(self)->Self{let l=self.length2().sqrt();if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn mul(self,o:Self)->Self{Self::new(
  self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z)}
 pub fn rotate(self,v:Vec3)->Vec3{let qv=Vec3::new(self.x,self.y,self.z);
  v+qv.cross(qv.cross(v)+v*self.w)*2.0}
 /// Integrate angular velocity (world frame) over dt, as btTransformUtil does.
 pub fn integrate(self,ang_vel:Vec3,dt:Scalar)->Self{
  let dq=Self::new(ang_vel.x,ang_vel.y,ang_vel.z,0.0).mul(self);
  Self::new(self.x+dq.x*0.5*dt,self.y+dq.y*0.5*dt,self.z+dq.z*0.5*dt,self.w+dq.w*0.5*dt).normalized()}
 pub fn angle_to(self,o:Self)->Scalar{let d=(self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w).abs().min(1.0);2.0*d.acos()}
}

/// Collision proxy attached to a multi-body link (btMultiBodyLinkCollider).
/// Link -1 denotes the base.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MultiBodyLinkCollider{
 pub multi_body_id:u64,pub link:i32,pub pos:Vec3,pub quat:Quat,
 pub aabb_min:Vec3,pub aabb_max:Vec3,pub friction:Scalar,pub restitution:Scalar,
 pub contact_stiffness:Scalar,pub contact_damping:Scalar,
 pub island_tag:i32,pub companion_id:i32,pub shape_id:Option<u64>,
 pub collision_flags:i32,pub activation_state:i32}
impl MultiBodyLinkCollider{
 pub fn new(multi_body_id:u64,link:i32)->Self{Self{multi_body_id,link,
  pos:Vec3::ZERO,quat:Quat::IDENTITY,aabb_min:Vec3::ZERO,aabb_max:Vec3::ZERO,
  friction:0.5,restitution:0.0,contact_stiffness:1.0e18,contact_damping:0.1,
  island_tag:-1,companion_id:-1,shape_id:None,collision_flags:0,activation_state:1}}
 pub fn is_base(&self)->bool{self.link<0}
 pub fn set_world_transform(&mut self,pos:Vec3,quat:Quat){self.pos=pos;self.quat=quat;}
 /// Recompute AABB from local half extents (8 corners).
 pub fn update_aabb(&mut self,half_extents:Vec3,margin:Scalar){
  let mut lo=Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY);let mut hi=-lo;
  for sx in[-1.0,1.0]{for sy in[-1.0,1.0]{for sz in[-1.0,1.0]{
   let p=self.quat.rotate(Vec3::new(sx*half_extents.x,sy*half_extents.y,sz*half_extents.z))+self.pos;
   lo=Vec3::new(lo.x.min(p.x),lo.y.min(p.y),lo.z.min(p.z));
   hi=Vec3::new(hi.x.max(p.x),hi.y.max(p.y),hi.z.max(p.z));}}}
  let m=Vec3::new(margin,margin,margin);self.aabb_min=lo-m;self.aabb_max=hi+m;}
 pub fn aabb_overlaps(&self,o:&Self)->bool{
  self.aabb_min.x<=o.aabb_max.x&&o.aabb_min.x<=self.aabb_max.x
  &&self.aabb_min.y<=o.aabb_max.y&&o.aabb_min.y<=self.aabb_max.y
  &&self.aabb_min.z<=o.aabb_max.z&&o.aabb_min.z<=self.aabb_max.z}
 /// checkCollideWithOverride: links of the same multi-body do not collide
 /// when parent-collision disabling applies.
 pub fn check_collide_with(&self,o:&Self,disable_parent:bool)->bool{
  if self.multi_body_id==o.multi_body_id&&disable_parent{return false;}
  true}
}
/// btMultiBodyLinkColliderFloatData/DoubleData (shared layout).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MultiBodyLinkColliderData{pub link:i32,pub pos:Vec3,pub quat:Quat,
 pub friction:Scalar,pub restitution:Scalar}
impl MultiBodyLinkColliderData{
 pub fn capture(c:&MultiBodyLinkCollider)->Self{Self{link:c.link,pos:c.pos,quat:c.quat,
  friction:c.friction,restitution:c.restitution}}
 pub fn apply(&self,c:&mut MultiBodyLinkCollider){c.link=self.link;
  c.set_world_transform(self.pos,self.quat);c.friction=self.friction;
  c.restitution=self.restitution;}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn aabb_and_collide(){let mut a=MultiBodyLinkCollider::new(1,-1);
  a.update_aabb(Vec3::new(1.0,1.0,1.0),0.0);
  let mut b=MultiBodyLinkCollider::new(1,0);b.pos=Vec3::new(1.5,0.0,0.0);
  b.update_aabb(Vec3::new(1.0,1.0,1.0),0.0);
  assert!(a.aabb_overlaps(&b));assert!(a.is_base());
  assert!(!a.check_collide_with(&b,true));assert!(a.check_collide_with(&b,false));}}
