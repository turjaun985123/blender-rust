//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpring2Constraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpring2Constraint.h";
pub const ORIGINAL_LINES: u32 = 667;
pub const STATUS: &str = "written-partial: btTypedConstraint base members, accessor boilerplate and exact serialization byte layout not ported";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RotationOrder{Xyz=0,Xzy=1,Yxz=2,Yzx=3,Zxy=4,Zyx=5}
/// Per-axis spring + limit + motor state (btGeneric6DofSpring2Constraint
/// keeps these in parallel arrays indexed 0..6).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct AxisSpring{pub lower_limit:Scalar,pub upper_limit:Scalar,
 pub spring_enabled:bool,pub equilibrium_point:Scalar,
 pub stiffness:Scalar,pub damping:Scalar,pub bounce:Scalar,
 pub stop_erp:Scalar,pub stop_cfm:Scalar,pub normal_cfm:Scalar,
 pub enable_motor:bool,pub target_velocity:Scalar,
 pub max_motor_force:Scalar,pub servo_enabled:bool,
 pub servo_target:Scalar,pub current_position:Scalar,
 pub current_limit_error:Scalar,pub accumulated_impulse:Scalar}
impl Default for AxisSpring{fn default()->Self{Self{
 lower_limit:0.0,upper_limit:-1.0,spring_enabled:false,
 equilibrium_point:0.0,stiffness:0.0,damping:1.0,bounce:0.0,
 stop_erp:0.2,stop_cfm:0.0,normal_cfm:0.0,enable_motor:false,
 target_velocity:0.0,max_motor_force:0.0,servo_enabled:false,
 servo_target:0.0,current_position:0.0,current_limit_error:0.0,
 accumulated_impulse:0.0}}}
impl AxisSpring{
 pub fn is_limited(&self)->bool{self.lower_limit<=self.upper_limit}
 pub fn test_limit_value(&mut self,value:Scalar){
  self.current_position=value;
  self.current_limit_error=if !self.is_limited(){0.0}
   else if value<self.lower_limit{value-self.lower_limit}
   else if value>self.upper_limit{value-self.upper_limit}
   else{0.0};}
 /// Spring force toward equilibrium: -k*(x-eq) - c*v.
 pub fn spring_force(&self,velocity:Scalar)->Scalar{
  if self.spring_enabled{
   -self.stiffness*(self.current_position-self.equilibrium_point)
   -self.damping*velocity}else{0.0}}}
/// btGeneric6DofSpring2Constraint state.
#[derive(Clone,Debug,PartialEq)]
pub struct Generic6DofSpring2Constraint{pub body_a:u64,pub body_b:u64,
 pub frame_a:Transform,pub frame_b:Transform,pub axes:[AxisSpring;6],
 pub rotation_order:RotationOrder,pub use_frame_offset:bool,
 pub calculated_linear_diff:Vec3,pub calculated_angular_diff:Vec3}
impl Generic6DofSpring2Constraint{
 pub fn new(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform,
  order:RotationOrder)->Self{Self{body_a,body_b,frame_a,frame_b,
   axes:[AxisSpring::default();6],rotation_order:order,
   use_frame_offset:false,calculated_linear_diff:Vec3::ZERO,
   calculated_angular_diff:Vec3::ZERO}}
 pub fn set_linear_lower_limit(&mut self,v:Vec3){
  for i in 0..3{self.axes[i].lower_limit=v.axis(i);}}
 pub fn set_linear_upper_limit(&mut self,v:Vec3){
  for i in 0..3{self.axes[i].upper_limit=v.axis(i);}}
 pub fn set_angular_lower_limit(&mut self,v:Vec3){
  for i in 0..3{self.axes[i+3].lower_limit=v.axis(i);}}
 pub fn set_angular_upper_limit(&mut self,v:Vec3){
  for i in 0..3{self.axes[i+3].upper_limit=v.axis(i);}}
 pub fn set_limit(&mut self,axis:usize,lo:Scalar,hi:Scalar){
  if axis<6{self.axes[axis].lower_limit=lo;self.axes[axis].upper_limit=hi;}}
 pub fn enable_spring(&mut self,axis:usize,on:bool){
  if axis<6{self.axes[axis].spring_enabled=on;}}
 pub fn set_stiffness(&mut self,axis:usize,k:Scalar){
  if axis<6{self.axes[axis].stiffness=k;}}
 pub fn set_damping(&mut self,axis:usize,d:Scalar){
  if axis<6{self.axes[axis].damping=d;}}
 pub fn set_equilibrium_point(&mut self,axis:usize,value:Scalar){
  if axis<6{self.axes[axis].equilibrium_point=value;}}
 pub fn set_bounce(&mut self,axis:usize,b:Scalar){
  if axis<6{self.axes[axis].bounce=b;}}
 pub fn enable_motor(&mut self,axis:usize,on:bool){
  if axis<6{self.axes[axis].enable_motor=on;}}
 pub fn set_target_velocity(&mut self,axis:usize,v:Scalar){
  if axis<6{self.axes[axis].target_velocity=v;}}
 pub fn set_max_motor_force(&mut self,axis:usize,f:Scalar){
  if axis<6{self.axes[axis].max_motor_force=f.abs();}}
 pub fn set_servo(&mut self,axis:usize,on:bool){
  if axis<6{self.axes[axis].servo_enabled=on;}}
 pub fn set_servo_target(&mut self,axis:usize,t:Scalar){
  if axis<6{self.axes[axis].servo_target=t;}}
 pub fn is_limited(&self,axis:usize)->bool{
  axis<6&&self.axes[axis].is_limited()}
 pub fn serialize_size(&self)->usize{640}}

#[cfg(test)]mod tests{use super::*;
 #[test]fn spring_force_sign(){let mut a=AxisSpring::default();
  a.spring_enabled=true;a.stiffness=10.0;a.damping=0.0;
  a.current_position=1.0;assert_eq!(a.spring_force(0.0),-10.0);}
 #[test]fn limits(){let mut c=Generic6DofSpring2Constraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY,RotationOrder::Xyz);
  c.set_limit(3,-0.5,0.5);assert!(c.is_limited(3));
  assert!(!c.is_limited(0));}}
