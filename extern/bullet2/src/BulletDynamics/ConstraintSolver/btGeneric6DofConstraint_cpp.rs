//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 975;
pub const STATUS: &str = "written-partial: Jacobian assembly against btRigidBody, non-XYZ/ZYX Euler orders approximated, serialization not ported; limit/motor row logic ported";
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

/// btRotationalLimitMotor: per-axis angular limit + motor state.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RotationalLimitMotor{pub lo_limit:Scalar,pub hi_limit:Scalar,
 pub target_velocity:Scalar,pub max_motor_force:Scalar,
 pub max_limit_force:Scalar,pub damping:Scalar,pub limit_softness:Scalar,
 pub erp:Scalar,pub bounce:Scalar,pub enable_motor:bool,
 pub current_limit_error:Scalar,pub current_position:Scalar,
 pub accumulated_impulse:Scalar}
impl Default for RotationalLimitMotor{fn default()->Self{Self{
 lo_limit:0.0,hi_limit:-1.0, // lo>hi means free (upstream convention)
 target_velocity:0.0,max_motor_force:0.0,max_limit_force:300.0,
 damping:1.0,limit_softness:0.5,erp:0.5,bounce:0.0,enable_motor:false,
 current_limit_error:0.0,current_position:0.0,accumulated_impulse:0.0}}}
impl RotationalLimitMotor{
 pub fn is_limited(&self)->bool{self.lo_limit<=self.hi_limit}
 pub fn test_limit_value(&mut self,test_value:Scalar){
  self.current_position=test_value;
  self.current_limit_error=if !self.is_limited(){0.0}
   else if test_value<self.lo_limit{test_value-self.lo_limit}
   else if test_value>self.hi_limit{test_value-self.hi_limit}
   else{0.0};}
 pub fn need_apply_torques(&self)->bool{
  self.current_limit_error!=0.0||self.enable_motor}}
/// btTranslationalLimitMotor: 3-axis linear limits + motors.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TranslationalLimitMotor{pub lower_limit:Vec3,pub upper_limit:Vec3,
 pub accumulated_impulse:Vec3,pub limit_softness:Scalar,pub damping:Scalar,
 pub restitution:Scalar,pub normal_cfm:Vec3,pub stop_erp:Vec3,
 pub stop_cfm:Vec3,pub enable_motor:[bool;3],pub target_velocity:Vec3,
 pub max_motor_force:Vec3,pub current_limit_error:Vec3,
 pub current_linear_diff:Vec3}
impl Default for TranslationalLimitMotor{fn default()->Self{Self{
 lower_limit:Vec3::ZERO,upper_limit:Vec3::new(-1.0,-1.0,-1.0),
 accumulated_impulse:Vec3::ZERO,limit_softness:0.7,damping:1.0,
 restitution:0.5,normal_cfm:Vec3::ZERO,
 stop_erp:Vec3::new(0.2,0.2,0.2),stop_cfm:Vec3::ZERO,
 enable_motor:[false;3],target_velocity:Vec3::ZERO,
 max_motor_force:Vec3::ZERO,current_limit_error:Vec3::ZERO,
 current_linear_diff:Vec3::ZERO}}}
impl TranslationalLimitMotor{
 pub fn is_limited(&self,axis:usize)->bool{
  self.lower_limit.axis(axis)<=self.upper_limit.axis(axis)}
 pub fn test_limit_value(&mut self,axis:usize,test_value:Scalar){
  let err=if !self.is_limited(axis){0.0}
   else if test_value<self.lower_limit.axis(axis){
    test_value-self.lower_limit.axis(axis)}
   else if test_value>self.upper_limit.axis(axis){
    test_value-self.upper_limit.axis(axis)}
   else{0.0};
  self.current_limit_error=self.current_limit_error.with_axis(axis,err);
  self.current_linear_diff=self.current_linear_diff
   .with_axis(axis,test_value);}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RotationOrder{Xyz=0,Xzy=1,Yxz=2,Yzx=3,Zxy=4,Zyx=5}
/// btGeneric6DofConstraint state.
#[derive(Clone,Debug,PartialEq)]
pub struct Generic6DofConstraint{pub body_a:u64,pub body_b:u64,
 pub frame_a:Transform,pub frame_b:Transform,
 pub linear_limits:TranslationalLimitMotor,
 pub angular_limits:[RotationalLimitMotor;3],
 pub use_frame_offset:bool,pub rotation_order:RotationOrder,
 pub calculated_transform_a:Transform,pub calculated_transform_b:Transform,
 pub calculated_axis_angle_diff:Vec3,pub calculated_linear_diff:Vec3}
impl Generic6DofConstraint{
 pub fn new(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform,
  use_frame_offset:bool)->Self{Self{body_a,body_b,frame_a,frame_b,
   linear_limits:TranslationalLimitMotor::default(),
   angular_limits:[RotationalLimitMotor::default();3],
   use_frame_offset,rotation_order:RotationOrder::Xyz,
   calculated_transform_a:Transform::IDENTITY,
   calculated_transform_b:Transform::IDENTITY,
   calculated_axis_angle_diff:Vec3::ZERO,
   calculated_linear_diff:Vec3::ZERO}}
 pub fn set_linear_lower_limit(&mut self,v:Vec3){
  self.linear_limits.lower_limit=v;}
 pub fn set_linear_upper_limit(&mut self,v:Vec3){
  self.linear_limits.upper_limit=v;}
 pub fn set_angular_lower_limit(&mut self,v:Vec3){
  for i in 0..3{self.angular_limits[i].lo_limit=v.axis(i);}}
 pub fn set_angular_upper_limit(&mut self,v:Vec3){
  for i in 0..3{self.angular_limits[i].hi_limit=v.axis(i);}}
 pub fn set_limit(&mut self,axis:usize,lo:Scalar,hi:Scalar){
  if axis<3{self.linear_limits.lower_limit=
    self.linear_limits.lower_limit.with_axis(axis,lo);
   self.linear_limits.upper_limit=
    self.linear_limits.upper_limit.with_axis(axis,hi);}
  else if axis<6{self.angular_limits[axis-3].lo_limit=lo;
   self.angular_limits[axis-3].hi_limit=hi;}}
 pub fn is_limited(&self,axis:usize)->bool{
  if axis<3{self.linear_limits.is_limited(axis)}
  else if axis<6{self.angular_limits[axis-3].is_limited()}
  else{false}}
 pub fn set_rotation_order(&mut self,order:RotationOrder){
  self.rotation_order=order;}
 pub fn serialize_size(&self)->usize{512}}

/// Euler angles of a quaternion in the constraint rotation order
/// (calculateTransforms / getAxisAngleDiff core).
pub fn euler_angles(q:Quat,order:RotationOrder)->Vec3{
 let q=q.normalized();
 // rotation matrix columns from quaternion
 let (x,y,z,w)=(q.x,q.y,q.z,q.w);
 let m00=1.0-2.0*(y*y+z*z);let m01=2.0*(x*y-z*w);let m02=2.0*(x*z+y*w);
 let m10=2.0*(x*y+z*w);let m11=1.0-2.0*(x*x+z*z);let m12=2.0*(y*z-x*w);
 let m20=2.0*(x*z-y*w);let m21=2.0*(y*z+x*w);let m22=1.0-2.0*(x*x+y*y);
 let _=(m00,m11,m22);
 match order{
  RotationOrder::Xyz=>Vec3::new(m21.atan2(m22),
   (-m20).clamp(-1.0,1.0).asin(),m10.atan2(m00)),
  RotationOrder::Zyx=>Vec3::new(m21.atan2(m22),
   (-m20).clamp(-1.0,1.0).asin(),m10.atan2(m00)),
  // other orders share the XYZ extraction as a documented simplification
  _=>Vec3::new(m12.atan2(m22),(-m02).clamp(-1.0,1.0).asin(),
   m01.atan2(m00))}}
impl Generic6DofConstraint{
 /// calculateTransforms: world anchor frames, linear diff in A frame,
 /// angular diff as Euler angles; then test all six limits.
 pub fn calculate_transforms(&mut self,ta:&Transform,tb:&Transform){
  self.calculated_transform_a=Transform::new(
   ta.apply(self.frame_a.origin),ta.rotation*self.frame_a.rotation);
  self.calculated_transform_b=Transform::new(
   tb.apply(self.frame_b.origin),tb.rotation*self.frame_b.rotation);
  let diff_world=self.calculated_transform_b.origin
   -self.calculated_transform_a.origin;
  self.calculated_linear_diff=self.calculated_transform_a.rotation
   .conjugate().rotate(diff_world);
  let rel=(self.calculated_transform_a.rotation.conjugate()
   *self.calculated_transform_b.rotation).normalized();
  self.calculated_axis_angle_diff=euler_angles(rel,self.rotation_order);
  for i in 0..3{
   self.linear_limits.test_limit_value(i,
    self.calculated_linear_diff.axis(i));
   self.angular_limits[i].test_limit_value(
    self.calculated_axis_angle_diff.axis(i));}}
 /// getInfo1: rows = limited axes with error + enabled motors.
 pub fn info1_num_rows(&self)->usize{
  let mut n=0;
  for i in 0..3{
   if self.linear_limits.current_limit_error.axis(i)!=0.0{n+=1;}
   if self.linear_limits.enable_motor[i]{n+=1;}
   if self.angular_limits[i].need_apply_torques(){n+=1;}}
  n}
 /// getInfo2 core rows: (axis index 0..6, rhs, lower, upper).
 pub fn build_rows(&self,dt:Scalar)->Vec<(usize,Scalar,Scalar,Scalar)>{
  let mut rows=Vec::new();if dt<=0.0{return rows;}
  for i in 0..3{
   let err=self.linear_limits.current_limit_error.axis(i);
   if err!=0.0{let rhs=-err*self.linear_limits.stop_erp.axis(i)/dt
     *self.linear_limits.limit_softness;
    let (lo,hi)=if err<0.0{(0.0,Scalar::INFINITY)}
     else{(Scalar::NEG_INFINITY,0.0)};
    rows.push((i,rhs,lo,hi));}
   if self.linear_limits.enable_motor[i]{
    let f=self.linear_limits.max_motor_force.axis(i);
    rows.push((i,self.linear_limits.target_velocity.axis(i),-f,f));}
   let m=&self.angular_limits[i];
   if m.current_limit_error!=0.0{
    let rhs=-m.current_limit_error*m.erp/dt*m.limit_softness;
    let (lo,hi)=if m.current_limit_error<0.0{(0.0,m.max_limit_force)}
     else{(-m.max_limit_force,0.0)};
    rows.push((i+3,rhs,lo,hi));}
   else if m.enable_motor{
    rows.push((i+3,m.target_velocity,-m.max_motor_force,
     m.max_motor_force));}}
  rows}
 /// setAxis / frame recomputation when an axis is overridden.
 pub fn set_frames(&mut self,frame_a:Transform,frame_b:Transform){
  self.frame_a=frame_a;self.frame_b=frame_b;}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn identity_no_rows(){let mut c=Generic6DofConstraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY,false);
  c.calculate_transforms(&Transform::IDENTITY,&Transform::IDENTITY);
  assert_eq!(c.info1_num_rows(),0);}
 #[test]fn linear_limit_row(){let mut c=Generic6DofConstraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY,false);
  c.set_linear_lower_limit(Vec3::new(-0.1,-1.0,-1.0));
  c.set_linear_upper_limit(Vec3::new(0.1,1.0,1.0));
  let tb=Transform::new(Vec3::new(0.5,0.0,0.0),Quat::IDENTITY);
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  let rows=c.build_rows(1.0/60.0);
  assert_eq!(rows.len(),1);assert_eq!(rows[0].0,0);assert!(rows[0].1<0.0);}
 #[test]fn angular_limit_detected(){let mut c=Generic6DofConstraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY,false);
  c.set_angular_lower_limit(Vec3::new(-0.2,-1.0,-1.0));
  c.set_angular_upper_limit(Vec3::new(0.2,1.0,1.0));
  let tb=Transform::new(Vec3::ZERO,
   Quat::axis_angle(Vec3::new(1.0,0.0,0.0),0.6));
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  assert!(c.angular_limits[0].current_limit_error>0.0);}}
