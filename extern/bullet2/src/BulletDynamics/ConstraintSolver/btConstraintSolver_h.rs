//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btConstraintSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 59;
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

/// btConstraintSolver interface: solve a set of constraints over bodies.
pub trait ConstraintSolver{
 fn solve_group(&mut self,body_ids:&[u64],constraint_ids:&[u64],dt:Scalar)
  ->Scalar;
 fn reset(&mut self);
 fn solver_type(&self)->ConstraintSolverType;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConstraintSolverType{SequentialImpulse=1,MLCP=2,NNCG=3,
 MultiBody=4,Batched=5}
/// btSolverConstraintType row kinds.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SolverConstraintType{Contact1D=0,Friction1D=1}
/// Solver body placeholder (btSolverBody): velocity deltas accumulated
/// during a solve, applied back to the rigid body afterwards.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SolverBody{pub linear_velocity:Vec3,pub angular_velocity:Vec3,
 pub inv_mass:Scalar,pub friction:Scalar,pub restitution:Scalar,
 pub original_body:u64}
impl SolverBody{
 pub fn apply_impulse(&mut self,lin:Vec3,ang:Vec3,lambda:Scalar){
  self.linear_velocity+=lin*(lambda*self.inv_mass);
  self.angular_velocity+=ang*lambda;}
 pub fn velocity_at(&self,rel_pos:Vec3)->Vec3{
  self.linear_velocity+self.angular_velocity.cross(rel_pos)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn solver_body_impulse(){let mut b=SolverBody{inv_mass:0.5,
   ..Default::default()};
  b.apply_impulse(Vec3::new(2.0,0.0,0.0),Vec3::ZERO,2.0);
  assert_eq!(b.linear_velocity.x,2.0);}}
