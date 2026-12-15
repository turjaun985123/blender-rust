//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btContactSolverInfo.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btContactSolverInfo.h";
pub const ORIGINAL_LINES: u32 = 177;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SolverMode{RandomizeOrder=1,FrictionSeparate=2,UseWarmstarting=4,
 UseFrictionWarmstarting=8,Use2FrictionDirections=16,
 EnableFrictionDirectionCaching=32,DisableVelocityDependentFrictionDirection=64,
 CacheFriendly=128,Simd=256,InterleaveContactAndFrictionConstraints=512,
 AllowZeroLengthFrictionDirections=1024}
/// btContactSolverInfo: global solver parameters with Bullet defaults.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactSolverInfo{
 pub tau:Scalar,pub damping:Scalar,pub friction:Scalar,pub time_step:Scalar,
 pub restitution:Scalar,pub max_error_reduction:Scalar,
 pub sor:Scalar,pub erp:Scalar,pub erp2:Scalar,pub global_cfm:Scalar,
 pub split_impulse:bool,pub split_impulse_penetration_threshold:Scalar,
 pub linear_slop:Scalar,pub warmstarting_factor:Scalar,
 pub solver_mode:u32,pub num_iterations:u32,pub restitution_velocity_threshold:Scalar,
 pub minimum_solver_batch_size:u32,pub max_num_batch_constraint_pool_size:u32}
impl Default for ContactSolverInfo{fn default()->Self{Self{
 tau:0.6,damping:1.0,friction:0.3,time_step:1.0/60.0,restitution:0.0,
 max_error_reduction:20.0,sor:1.0,erp:0.2,erp2:0.8,global_cfm:0.0,
 split_impulse:false,split_impulse_penetration_threshold:-0.04,
 linear_slop:0.0,warmstarting_factor:0.85,
 solver_mode:SolverMode::UseWarmstarting as u32
  |SolverMode::UseFrictionWarmstarting as u32
  |SolverMode::Use2FrictionDirections as u32,
 num_iterations:10,restitution_velocity_threshold:0.2,
 minimum_solver_batch_size:128,max_num_batch_constraint_pool_size:0}}}
impl ContactSolverInfo{
 pub fn has_mode(&self,m:SolverMode)->bool{self.solver_mode&(m as u32)!=0}
 pub fn set_mode(&mut self,m:SolverMode,on:bool){
  if on{self.solver_mode|=m as u32;}else{self.solver_mode&=!(m as u32);}}
 /// Clamp parameters into their meaningful ranges (defensive; upstream
 /// trusts the caller, we normalise for the Rust API).
 pub fn sanitised(mut self)->Self{
  self.erp=clamp(self.erp,0.0,1.0);self.erp2=clamp(self.erp2,0.0,1.0);
  self.sor=clamp(self.sor,0.0,2.0);self.damping=clamp(self.damping,0.0,1.0);
  self.friction=self.friction.max(0.0);
  self.warmstarting_factor=clamp(self.warmstarting_factor,0.0,1.0);
  self.num_iterations=self.num_iterations.max(1);
  if self.time_step<=0.0{self.time_step=1.0/60.0;}
  self}
 /// Positional correction velocity for a penetration depth:
 /// erp/dt * depth, capped by max_error_reduction.
 pub fn penetration_correction(&self,depth:Scalar)->Scalar{
  let erp=if self.split_impulse{self.erp2}else{self.erp};
  clamp(erp*depth/self.time_step,0.0,self.max_error_reduction)}
 pub fn use_split_impulse_for(&self,depth:Scalar)->bool{
  self.split_impulse&&depth<self.split_impulse_penetration_threshold}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let i=ContactSolverInfo::default();
  assert_eq!(i.num_iterations,10);
  assert!(i.has_mode(SolverMode::UseWarmstarting));}
 #[test]fn correction_capped(){let i=ContactSolverInfo::default();
  assert!(i.penetration_correction(10.0)<=20.0);
  assert!(i.penetration_correction(0.01)>0.0);}
 #[test]fn sanitise(){let mut i=ContactSolverInfo::default();
  i.erp=5.0;i.num_iterations=0;let i=i.sanitised();
  assert_eq!(i.erp,1.0);assert_eq!(i.num_iterations,1);}}
