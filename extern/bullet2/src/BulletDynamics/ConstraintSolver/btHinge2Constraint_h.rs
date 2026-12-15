//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btHinge2Constraint.h";
pub const ORIGINAL_LINES: u32 = 55;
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

#[cfg(test)]mod tests{use super::*;
 #[test]fn hinge_limits(){let c=Hinge2Constraint::new(1,2,Vec3::ZERO,
   Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,0.0,0.0));
  assert_eq!(c.lower_limit[0],c.upper_limit[0]); // linear locked
  assert!(c.lower_limit[3]>c.upper_limit[3]); // spin free
  assert!(c.lower_limit[5]>c.upper_limit[5]);}} // steering free
