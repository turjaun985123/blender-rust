//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySolverConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySolverConstraint.h";
pub const ORIGINAL_LINES: u32 = 90;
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

/// btSolverConstraintType.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SolverConstraintType{Contact1d=0,Friction1d=1}
/// One solver row (btMultiBodySolverConstraint): Jacobian data for a contact,
/// friction or multi-body constraint row between two solver bodies/links.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MultiBodySolverConstraint{
 pub relpos1_cross_normal:Vec3,pub contact_normal1:Vec3,
 pub relpos2_cross_normal:Vec3,pub contact_normal2:Vec3,
 pub angular_component_a:Vec3,pub angular_component_b:Vec3,
 pub applied_push_impulse:Scalar,pub applied_impulse:Scalar,
 pub friction:Scalar,pub jac_diag_ab_inv:Scalar,pub rhs:Scalar,pub cfm:Scalar,
 pub lower_limit:Scalar,pub upper_limit:Scalar,pub rhs_penetration:Scalar,
 pub override_num_solver_iterations:i32,pub friction_index:i32,
 pub solver_body_id_a:i32,pub multi_body_a:Option<u64>,pub link_a:i32,
 pub solver_body_id_b:i32,pub multi_body_b:Option<u64>,pub link_b:i32,
 pub org_constraint:Option<u64>,pub org_dof_index:i32,
 pub constraint_type:SolverConstraintType}
impl Default for MultiBodySolverConstraint{fn default()->Self{Self{
 relpos1_cross_normal:Vec3::ZERO,contact_normal1:Vec3::ZERO,
 relpos2_cross_normal:Vec3::ZERO,contact_normal2:Vec3::ZERO,
 angular_component_a:Vec3::ZERO,angular_component_b:Vec3::ZERO,
 applied_push_impulse:0.0,applied_impulse:0.0,friction:0.0,jac_diag_ab_inv:0.0,
 rhs:0.0,cfm:0.0,lower_limit:0.0,upper_limit:0.0,rhs_penetration:0.0,
 override_num_solver_iterations:0,friction_index:-1,
 solver_body_id_a:-1,multi_body_a:None,link_a:-1,
 solver_body_id_b:-1,multi_body_b:None,link_b:-1,
 org_constraint:None,org_dof_index:-1,constraint_type:SolverConstraintType::Contact1d}}}
impl MultiBodySolverConstraint{
 /// Relative normal velocity of the row given endpoint velocities.
 pub fn relative_velocity(&self,lin_a:Vec3,ang_a:Vec3,lin_b:Vec3,ang_b:Vec3)->Scalar{
  let va=lin_a.dot(self.contact_normal1)+ang_a.dot(self.relpos1_cross_normal);
  let vb=lin_b.dot(self.contact_normal2)+ang_b.dot(self.relpos2_cross_normal);
  va+vb}
 /// One projected Gauss-Seidel update of this row: returns the impulse delta
 /// to apply, clamping the accumulated impulse to [lower, upper].
 pub fn solve_row(&mut self,rel_vel:Scalar)->Scalar{
  let lambda=-(rel_vel-self.rhs)*self.jac_diag_ab_inv;
  let old=self.applied_impulse;
  self.applied_impulse=(old+lambda).clamp(self.lower_limit,self.upper_limit);
  self.applied_impulse-old}
 pub fn reset_warm_start(&mut self,factor:Scalar){self.applied_impulse*=factor;
  self.applied_push_impulse*=factor;}
}
pub type MultiBodyConstraintArray=Vec<MultiBodySolverConstraint>;
#[cfg(test)] mod tests{use super::*;
 #[test] fn row_clamps(){let mut c=MultiBodySolverConstraint{jac_diag_ab_inv:0.5,
   lower_limit:0.0,upper_limit:10.0,..Default::default()};
  assert_eq!(c.solve_row(-4.0),2.0);
  assert_eq!(c.solve_row(-100.0),8.0); // clamped at upper limit
  assert_eq!(c.applied_impulse,10.0);}
 #[test] fn rel_vel(){let c=MultiBodySolverConstraint{
   contact_normal1:Vec3::new(0.0,1.0,0.0),contact_normal2:Vec3::new(0.0,-1.0,0.0),
   ..Default::default()};
  assert_eq!(c.relative_velocity(Vec3::new(0.0,3.0,0.0),Vec3::ZERO,
   Vec3::new(0.0,1.0,0.0),Vec3::ZERO),2.0);}}
