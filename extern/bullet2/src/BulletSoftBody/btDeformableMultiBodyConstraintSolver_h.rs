//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyConstraintSolver.h` (Blender upstream 7d892b4e).
//! Constraint solver coupling rigid/multibody islands with deformable contact solving.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: btMultiBodyConstraintSolver base, manifold/constraint pointer arrays and debug drawer replaced by counts and solver-body pool data; solver state, analytics and deformable-solver hook implemented (iteration loop in the .cpp port)";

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
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverInfo{
 pub time_step:Scalar,pub num_iterations:usize,pub split_impulse:bool,
 pub least_squares_residual_threshold:Scalar}
impl Default for SolverInfo{
 fn default()->Self{Self{time_step:1.0/60.0,num_iterations:10,
  split_impulse:true,least_squares_residual_threshold:1e-7}}}
/// Solver-body pool entry mirroring a rigid body during iterations.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverBody{
 pub original_body:Option<u64>,pub inv_mass:Scalar,
 pub linear_velocity:Vec3,pub angular_velocity:Vec3,
 pub delta_linear_velocity:Vec3,pub delta_angular_velocity:Vec3,
 pub companion_id:i32}
impl Default for SolverBody{
 fn default()->Self{Self{original_body:None,inv_mass:0.0,
  linear_velocity:Vec3::ZERO,angular_velocity:Vec3::ZERO,
  delta_linear_velocity:Vec3::ZERO,delta_angular_velocity:Vec3::ZERO,
  companion_id:-1}}}
/// btSolverAnalyticsData subset updated each group solve.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SolverAnalytics{
 pub num_solver_calls:usize,pub num_iterations_used:usize,
 pub island_id:i32,pub num_bodies:usize,pub num_contact_manifolds:usize,
 pub remaining_least_squares_residual:Scalar}
#[derive(Clone,Debug,Default)]
pub struct DeformableMultiBodyConstraintSolver{
 pub deformable_solver_id:Option<u64>,
 pub max_override_num_solver_iterations:usize,
 pub least_squares_residual:Scalar,
 pub solver_body_pool:Vec<SolverBody>,
 pub analytics:SolverAnalytics,
 pub tmp_num_multi_body_constraints:usize}
impl DeformableMultiBodyConstraintSolver{
 pub fn new()->Self{Self::default()}
 pub fn set_deformable_solver(&mut self,id:Option<u64>){
  self.deformable_solver_id=id;}
 pub fn has_deformable_solver(&self)->bool{self.deformable_solver_id.is_some()}
 /// Effective iteration cap: override wins when larger.
 pub fn max_iterations(&self,info:&SolverInfo)->usize{
  self.max_override_num_solver_iterations.max(info.num_iterations)}
 pub fn get_or_init_solver_body(&mut self,body:u64,inv_mass:Scalar,
   companion_id:i32)->usize{
  if let Some(i)=self.solver_body_pool.iter()
   .position(|b|b.original_body==Some(body)){return i;}
  self.solver_body_pool.push(SolverBody{original_body:Some(body),
   inv_mass,companion_id,..SolverBody::default()});
  self.solver_body_pool.len()-1}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn iteration_override_and_pool(){
  let mut s=DeformableMultiBodyConstraintSolver::new();
  let info=SolverInfo::default();
  assert_eq!(s.max_iterations(&info),10);
  s.max_override_num_solver_iterations=25;
  assert_eq!(s.max_iterations(&info),25);
  let a=s.get_or_init_solver_body(7,1.0,3);
  let b=s.get_or_init_solver_body(7,1.0,3);
  assert_eq!(a,b);assert_eq!(s.solver_body_pool.len(),1);
  s.set_deformable_solver(Some(1));assert!(s.has_deformable_solver());}
}
