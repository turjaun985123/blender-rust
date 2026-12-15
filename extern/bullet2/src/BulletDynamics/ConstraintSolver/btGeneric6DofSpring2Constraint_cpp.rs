//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpring2Constraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btGeneric6DofSpring2Constraint.cpp";
pub const ORIGINAL_LINES: u32 = 1243;
pub const STATUS: &str = "written-partial: Jacobian assembly against btRigidBody, non-XYZ rotation orders and serialization not ported; spring/limit/motor/servo row logic ported";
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

pub fn euler_xyz(q:Quat)->Vec3{let q=q.normalized();
 let (x,y,z,w)=(q.x,q.y,q.z,q.w);
 let m00=1.0-2.0*(y*y+z*z);let m10=2.0*(x*y+z*w);
 let m20=2.0*(x*z-y*w);let m21=2.0*(y*z+x*w);
 let m22=1.0-2.0*(x*x+y*y);
 Vec3::new(m21.atan2(m22),(-m20).clamp(-1.0,1.0).asin(),m10.atan2(m00))}
impl Generic6DofSpring2Constraint{
 pub fn calculate_transforms(&mut self,ta:&Transform,tb:&Transform){
  let ca=Transform::new(ta.apply(self.frame_a.origin),
   ta.rotation*self.frame_a.rotation);
  let cb=Transform::new(tb.apply(self.frame_b.origin),
   tb.rotation*self.frame_b.rotation);
  self.calculated_linear_diff=ca.rotation.conjugate()
   .rotate(cb.origin-ca.origin);
  self.calculated_angular_diff=euler_xyz(
   (ca.rotation.conjugate()*cb.rotation).normalized());
  for i in 0..3{
   self.axes[i].test_limit_value(self.calculated_linear_diff.axis(i));
   self.axes[i+3].test_limit_value(self.calculated_angular_diff.axis(i));}}
 /// Rows needed: spring axes always, limit axes when exceeded,
 /// motor/servo axes when enabled (getInfo1).
 pub fn info1_num_rows(&self)->usize{
  self.axes.iter().filter(|a|a.spring_enabled
   ||a.current_limit_error!=0.0||a.enable_motor||a.servo_enabled)
   .count()}
 /// getInfo2 core rows: (axis, rhs velocity, lower, upper).
 /// Spring rhs converts force to a velocity target over dt;
 /// servo drives position to target; motor drives velocity.
 pub fn build_rows(&self,axis_velocities:[Scalar;6],dt:Scalar)
  ->Vec<(usize,Scalar,Scalar,Scalar)>{
  let mut rows=Vec::new();if dt<=0.0{return rows;}
  for (i,a) in self.axes.iter().enumerate(){
   if a.spring_enabled{
    let force=a.spring_force(axis_velocities[i]);
    rows.push((i,axis_velocities[i]+force*dt,
     Scalar::NEG_INFINITY,Scalar::INFINITY));}
   else if a.current_limit_error!=0.0{
    let rhs=-a.current_limit_error*a.stop_erp/dt;
    let (lo,hi)=if a.current_limit_error<0.0{(0.0,Scalar::INFINITY)}
     else{(Scalar::NEG_INFINITY,0.0)};
    rows.push((i,rhs,lo,hi));}
   else if a.servo_enabled{
    let rhs=(a.servo_target-a.current_position)/dt;
    rows.push((i,rhs,-a.max_motor_force,a.max_motor_force));}
   else if a.enable_motor{
    rows.push((i,a.target_velocity,-a.max_motor_force,
     a.max_motor_force));}}
  rows}
 /// internalUpdateSprings equivalent: refresh equilibrium-relative
 /// state after calculate_transforms (positions already stored).
 pub fn update_springs(&mut self){
  for a in self.axes.iter_mut(){
   if a.spring_enabled&&!a.is_limited(){
    a.current_limit_error=0.0;}}}}
#[cfg(test)]mod tests{use super::*;
 fn mk()->Generic6DofSpring2Constraint{
  Generic6DofSpring2Constraint::new(1,2,Transform::IDENTITY,
   Transform::IDENTITY,RotationOrder::Xyz)}
 #[test]fn spring_row_pulls_back(){let mut c=mk();
  c.enable_spring(0,true);c.set_stiffness(0,100.0);c.set_damping(0,0.0);
  let tb=Transform::new(Vec3::new(0.1,0.0,0.0),Quat::IDENTITY);
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  let rows=c.build_rows([0.0;6],1.0/60.0);
  assert_eq!(rows.len(),1);assert!(rows[0].1<0.0);}
 #[test]fn limit_row_when_no_spring(){let mut c=mk();
  c.set_limit(1,-0.1,0.1);
  let tb=Transform::new(Vec3::new(0.0,0.5,0.0),Quat::IDENTITY);
  c.calculate_transforms(&Transform::IDENTITY,&tb);
  let rows=c.build_rows([0.0;6],1.0/60.0);
  assert_eq!(rows.len(),1);assert_eq!(rows[0].0,1);}
 #[test]fn servo_row(){let mut c=mk();c.set_servo(3,true);
  c.set_servo_target(3,0.3);c.set_max_motor_force(3,10.0);
  c.calculate_transforms(&Transform::IDENTITY,&Transform::IDENTITY);
  let rows=c.build_rows([0.0;6],1.0/60.0);
  assert_eq!(rows.len(),1);assert!(rows[0].1>0.0);}}
