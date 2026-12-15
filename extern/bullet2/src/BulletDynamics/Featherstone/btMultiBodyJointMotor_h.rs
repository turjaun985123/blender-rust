//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointMotor.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointMotor.h";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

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

/// Constraint identity: bodies are ids, link -1 = base.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ConstraintBase{pub body_a:Option<u64>,pub body_b:Option<u64>,
 pub link_a:i32,pub link_b:i32,pub num_rows:usize,pub is_unilateral:bool,
 pub constraint_type:i32,pub max_applied_impulse:Scalar,pub applied_impulse:Scalar}
impl ConstraintBase{
 pub fn new(body_a:Option<u64>,body_b:Option<u64>,link_a:i32,link_b:i32,
   num_rows:usize,is_unilateral:bool,constraint_type:i32)->Self{
  Self{body_a,body_b,link_a,link_b,num_rows,is_unilateral,constraint_type,
   max_applied_impulse:Scalar::INFINITY,applied_impulse:0.0}}
 pub fn island_id_a(&self,island_of:&dyn Fn(Option<u64>,i32)->i32)->i32{
  island_of(self.body_a,self.link_a)}
 pub fn island_id_b(&self,island_of:&dyn Fn(Option<u64>,i32)->i32)->i32{
  island_of(self.body_b,self.link_b)}
}
/// One solver row.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Row{pub normal:Vec3,pub rhs:Scalar,pub lower:Scalar,pub upper:Scalar,
 pub cfm:Scalar,pub angular:bool}
/// ERP position-correction rhs, clamped like fillMultiBodyConstraint.
pub fn erp_rhs(pos_error:Scalar,erp:Scalar,dt:Scalar,max_err:Scalar)->Scalar{
 if dt<=0.0{return 0.0;}
 (-pos_error*erp/dt).clamp(-max_err,max_err)}

/// btMultiBodyJointMotor: 1-DOF velocity/position motor (PD row).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MultiBodyJointMotor{pub base:ConstraintBase,
 pub desired_velocity:Scalar,pub desired_position:Scalar,
 pub kd:Scalar,pub kp:Scalar,pub erp:Scalar,pub rhs_clamp:Scalar}
impl MultiBodyJointMotor{
 pub fn new(body:Option<u64>,link:i32)->Self{
  Self{base:ConstraintBase::new(body,None,link,-1,1,false,4),
   desired_velocity:0.0,desired_position:0.0,kd:1.0,kp:0.0,erp:0.2,rhs_clamp:1.0e9}}
 pub fn set_velocity_target(&mut self,v:Scalar,kd:Scalar){
  self.desired_velocity=v;self.kd=kd;}
 pub fn set_position_target(&mut self,p:Scalar,kp:Scalar){
  self.desired_position=p;self.kp=kp;}
 pub fn set_erp(&mut self,e:Scalar){self.erp=e;}
 pub fn erp(&self)->Scalar{self.erp}
 pub fn set_rhs_clamp(&mut self,c:Scalar){self.rhs_clamp=c.abs();}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn targets(){let mut m=MultiBodyJointMotor::new(Some(1),0);
  m.set_velocity_target(2.0,0.5);assert_eq!(m.desired_velocity,2.0);assert_eq!(m.kd,0.5);
  m.set_position_target(1.0,3.0);assert_eq!(m.kp,3.0);}}
