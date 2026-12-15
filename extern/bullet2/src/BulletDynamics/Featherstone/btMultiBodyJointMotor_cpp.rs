//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointMotor.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointMotor.cpp";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: spatial Jacobian assembly reduced to unit DOF coefficient; PD motor row rhs implemented";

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

/// createConstraintRows: rhs = kd*desiredVelocity + kp*(desiredPosition - q)
/// (position term through ERP), clamped to rhs_clamp; impulse bounded by
/// max applied impulse (motor strength).
pub fn create_constraint_rows(desired_velocity:Scalar,desired_position:Scalar,
  kd:Scalar,kp:Scalar,erp:Scalar,rhs_clamp:Scalar,q:Scalar,dt:Scalar,
  max_impulse:Scalar)->Vec<Row>{
 let pos_term=if kp>0.0{erp_rhs(q-desired_position,erp*kp,dt,rhs_clamp)}else{0.0};
 let rhs=(kd*desired_velocity+pos_term).clamp(-rhs_clamp,rhs_clamp);
 vec![Row{normal:Vec3::new(1.0,0.0,0.0),rhs,lower:-max_impulse,
  upper:max_impulse,cfm:0.0,angular:true}]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn velocity_motor(){
  let rows=create_constraint_rows(2.0,0.0,1.0,0.0,0.2,1.0e9,0.0,0.01,10.0);
  assert_eq!(rows[0].rhs,2.0);}
 #[test] fn position_motor_pulls_back(){
  let rows=create_constraint_rows(0.0,0.0,0.0,1.0,0.2,100.0,0.5,0.01,10.0);
  assert!(rows[0].rhs<0.0);}}
