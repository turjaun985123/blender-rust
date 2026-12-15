//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btConeTwistConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btConeTwistConstraint.h";
pub const ORIGINAL_LINES: u32 = 423;
pub const STATUS: &str = "written-partial: btTypedConstraint base members and exact serialization byte layout not ported";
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

/// btConeTwistConstraint state: ball-socket with swing cone (span1/2),
/// twist limit, softness/bias/relaxation, and an angular motor.
#[derive(Clone,Debug,PartialEq)]
pub struct ConeTwistConstraint{
 pub body_a:u64,pub body_b:u64,pub frame_a:Transform,pub frame_b:Transform,
 pub swing_span1:Scalar,pub swing_span2:Scalar,pub twist_span:Scalar,
 pub limit_softness:Scalar,pub bias_factor:Scalar,pub relaxation_factor:Scalar,
 pub damping:Scalar,pub fix_threshold:Scalar,pub motor_enabled:bool,
 pub max_motor_impulse:Scalar,pub motor_target:Quat,pub use_frame_offset:bool,
 pub accumulated_swing_impulse:Scalar,pub accumulated_twist_impulse:Scalar}
impl ConeTwistConstraint{
 pub fn new(body_a:u64,body_b:u64,frame_a:Transform,frame_b:Transform)->Self{Self{
  body_a,body_b,frame_a,frame_b,swing_span1:0.0,swing_span2:0.0,twist_span:0.0,
  limit_softness:1.0,bias_factor:0.3,relaxation_factor:1.0,damping:1.0,
  fix_threshold:0.0,motor_enabled:false,max_motor_impulse:0.0,
  motor_target:Quat::IDENTITY,use_frame_offset:false,
  accumulated_swing_impulse:0.0,accumulated_twist_impulse:0.0}}
 pub fn set_limit(&mut self,swing1:Scalar,swing2:Scalar,twist:Scalar){
  self.swing_span1=swing1.abs();self.swing_span2=swing2.abs();
  self.twist_span=twist.abs();}
 pub fn set_angular_only(&mut self,angular_only:bool){
  self.fix_threshold=if angular_only{1.0}else{0.0};}
 pub fn angular_only(&self)->bool{self.fix_threshold>0.0}
 pub fn set_damping(&mut self,d:Scalar){self.damping=d;}
 pub fn enable_motor(&mut self,enable:bool){self.motor_enabled=enable;}
 pub fn set_max_motor_impulse(&mut self,i:Scalar){self.max_motor_impulse=i.abs();}
 pub fn set_motor_target(&mut self,q:Quat){self.motor_target=q.normalized();}
 pub fn set_motor_target_in_constraint_space(&mut self,q:Quat){
  self.motor_target=q.normalized();self.motor_enabled=true;}
 /// Relative rotation q_a^-1 * q_b in constraint space.
 pub fn relative_rotation(&self,qa:Quat,qb:Quat)->Quat{
  (self.frame_a.rotation.conjugate()*qa.conjugate()*qb
   *self.frame_b.rotation).normalized()}
 /// Swing/twist decomposition about the constraint X axis:
 /// returns (swing_angle, twist_angle, swing_axis).
 pub fn swing_twist(&self,rel:Quat)->(Scalar,Scalar,Vec3){
  let q=rel.normalized();
  // twist part: projection onto x axis
  let twist_q=Quat::new(q.x,0.0,0.0,q.w).normalized();
  let swing_q=(q*twist_q.conjugate()).normalized();
  let mut twist=2.0*q.x.atan2(q.w);
  if twist>std::f64::consts::PI{twist-=2.0*std::f64::consts::PI;}
  if twist<-std::f64::consts::PI{twist+=2.0*std::f64::consts::PI;}
  (swing_q.angle(),twist,swing_q.axis())}
 /// Elliptical cone test: swing axis components scaled by spans.
 pub fn swing_limit_exceeded(&self,rel:Quat)->Option<Scalar>{
  let (angle,_,axis)=self.swing_twist(rel);
  if angle<1e-9{return None;}
  // effective span in the swing direction (ellipse in Y/Z)
  let (sy,sz)=(self.swing_span1,self.swing_span2);
  let denom=((axis.y*sy).powi(2)+(axis.z*sz).powi(2)).sqrt();
  let span=if denom>1e-9{sy*sz/denom}else{sy.max(sz)};
  if angle>span{Some(angle-span)}else{None}}
 pub fn twist_limit_exceeded(&self,rel:Quat)->Option<Scalar>{
  let (_,twist,_)=self.swing_twist(rel);
  if twist.abs()>self.twist_span{Some(twist-self.twist_span*twist.signum())}
  else{None}}
 pub fn serialize_size(&self)->usize{256}}

#[cfg(test)]mod tests{use super::*;
 #[test]fn limits(){let mut c=ConeTwistConstraint::new(1,2,
   Transform::IDENTITY,Transform::IDENTITY);
  c.set_limit(0.5,0.5,0.3);
  let rel=Quat::axis_angle(Vec3::new(0.0,1.0,0.0),0.8);
  assert!(c.swing_limit_exceeded(rel).is_some());
  let rel2=Quat::axis_angle(Vec3::new(1.0,0.0,0.0),0.1);
  assert!(c.twist_limit_exceeded(rel2).is_none());}}
