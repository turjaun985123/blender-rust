//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.cpp";
pub const ORIGINAL_LINES: u32 = 61;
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

/// btHinge2Constraint: a 6-dof spring2 constraint configured as a
/// two-axis hinge (steering axis + wheel spin axis), as used for
/// vehicle wheels. Axis 2 = hinge angle 1, axis 0 = angle 2.
#[derive(Clone,Debug,PartialEq)]
pub struct Hinge2Constraint{pub body_a:u64,pub body_b:u64,
 pub anchor:Vec3,pub axis1:Vec3,pub axis2:Vec3,
 pub lower_limit:[Scalar;6],pub upper_limit:[Scalar;6],
 pub current_angle:[Scalar;6],pub motor_enabled:[bool;6],
 pub target_velocity:[Scalar;6],pub max_motor_force:[Scalar;6]}
impl Hinge2Constraint{
 pub fn new(body_a:u64,body_b:u64,anchor:Vec3,axis1:Vec3,axis2:Vec3)
  ->Self{let mut c=Self{body_a,body_b,anchor,
    axis1:axis1.normalized(),axis2:axis2.normalized(),
    lower_limit:[0.0;6],upper_limit:[-1.0;6],current_angle:[0.0;6],
    motor_enabled:[false;6],target_velocity:[0.0;6],
    max_motor_force:[0.0;6]};
   c.configure_limits();c}
 /// Constructor limit setup: linear axes locked, angular axis 1
 /// locked, axes 0 and 2 free (steering/spin).
 pub fn configure_limits(&mut self){
  for i in 0..3{self.lower_limit[i]=0.0;self.upper_limit[i]=0.0;}
  self.lower_limit[4]=0.0;self.upper_limit[4]=0.0;
  self.lower_limit[3]=0.0;self.upper_limit[3]=-1.0;
  self.lower_limit[5]=0.0;self.upper_limit[5]=-1.0;}
 pub fn angle1(&self)->Scalar{self.current_angle[5]}
 pub fn angle2(&self)->Scalar{self.current_angle[3]}
 pub fn set_upper_limit(&mut self,ang1_max:Scalar){
  self.upper_limit[5]=ang1_max;}
 pub fn set_lower_limit(&mut self,ang1_min:Scalar){
  self.lower_limit[5]=ang1_min;}
 pub fn enable_motor(&mut self,axis:usize,on:bool){
  if axis<6{self.motor_enabled[axis]=on;}}
 pub fn set_target_velocity(&mut self,axis:usize,v:Scalar){
  if axis<6{self.target_velocity[axis]=v;}}
 pub fn set_max_motor_force(&mut self,axis:usize,f:Scalar){
  if axis<6{self.max_motor_force[axis]=f.abs();}}}

/// Frame construction from anchor + two axes (constructor core):
/// frame A axes are (axis2, axis1 x axis2, axis1) orthonormalised;
/// frame B is the same orientation at the anchor in B's space.
pub fn hinge_frames(anchor:Vec3,axis1:Vec3,axis2:Vec3)
 ->(Transform,Transform){
 let z=axis1.normalized();
 let x=axis2.normalized();
 let y=z.cross(x).normalized();
 let x=y.cross(z).normalized();
 // quaternion from basis columns x,y,z
 let (m00,m01,m02)=(x.x,y.x,z.x);
 let (m10,m11,m12)=(x.y,y.y,z.y);
 let (m20,m21,m22)=(x.z,y.z,z.z);
 let trace=m00+m11+m22;
 let q=if trace>0.0{let s=(trace+1.0).sqrt()*2.0;
   Quat::new((m21-m12)/s,(m02-m20)/s,(m10-m01)/s,0.25*s)}
  else if m00>m11&&m00>m22{let s=(1.0+m00-m11-m22).sqrt()*2.0;
   Quat::new(0.25*s,(m01+m10)/s,(m02+m20)/s,(m21-m12)/s)}
  else if m11>m22{let s=(1.0+m11-m00-m22).sqrt()*2.0;
   Quat::new((m01+m10)/s,0.25*s,(m12+m21)/s,(m02-m20)/s)}
  else{let s=(1.0+m22-m00-m11).sqrt()*2.0;
   Quat::new((m02+m20)/s,(m12+m21)/s,0.25*s,(m10-m01)/s)};
 let frame=Transform::new(anchor,q.normalized());
 (frame,frame)}
impl Hinge2Constraint{
 pub fn frames(&self)->(Transform,Transform){
  hinge_frames(self.anchor,self.axis1,self.axis2)}
 /// Steering limit error for angle1 (0 when free or inside).
 pub fn steering_limit_error(&self)->Scalar{
  let a=self.angle1();
  if self.lower_limit[5]>self.upper_limit[5]{0.0}
  else if a<self.lower_limit[5]{a-self.lower_limit[5]}
  else if a>self.upper_limit[5]{a-self.upper_limit[5]}
  else{0.0}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn frames_orthonormal(){let (fa,_)=hinge_frames(Vec3::ZERO,
   Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,0.0,0.0));
  let x=fa.rotation.rotate(Vec3::new(1.0,0.0,0.0));
  assert!((x.length()-1.0).abs()<1e-9);
  assert!(x.dot(fa.rotation.rotate(Vec3::new(0.0,0.0,1.0))).abs()<1e-9);}
 #[test]fn steering_error(){let mut c=Hinge2Constraint::new(1,2,
   Vec3::ZERO,Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,0.0,0.0));
  c.set_lower_limit(-0.3);c.set_upper_limit(0.3);
  c.current_angle[5]=0.5;
  assert!((c.steering_limit_error()-0.2).abs()<1e-9);}}
