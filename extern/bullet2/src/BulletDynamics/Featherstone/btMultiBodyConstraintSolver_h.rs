//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraintSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written-partial: btSequentialImpulseConstraintSolver base reduced to solver state; interface and row/body types implemented";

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

/// Solver parameters (btContactSolverInfo subset).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverInfo{pub num_iterations:u32,pub erp:Scalar,pub erp2:Scalar,
 pub global_cfm:Scalar,pub split_impulse:bool,
 pub split_impulse_penetration_threshold:Scalar,pub warmstarting_factor:Scalar,
 pub sor:Scalar,pub max_error_reduction:Scalar,pub time_step:Scalar,
 pub restitution:Scalar,pub friction:Scalar,pub damping:Scalar}
impl Default for SolverInfo{fn default()->Self{Self{num_iterations:10,erp:0.2,erp2:0.8,
 global_cfm:0.0,split_impulse:false,split_impulse_penetration_threshold:-0.04,
 warmstarting_factor:0.85,sor:1.0,max_error_reduction:20.0,time_step:1.0/60.0,
 restitution:0.0,friction:0.3,damping:1.0}}}
/// A generalized velocity coordinate block for one solver body: either a rigid
/// body (6 spatial DOFs) or a multi-body (6 + joint DOFs). Velocities are
/// delta-vee accumulators exactly as in the original solver.
#[derive(Clone,Debug,PartialEq)]
pub struct SolverBody{pub id:u64,pub is_multi_body:bool,pub inv_mass:Scalar,
 pub inv_inertia:Vec3,pub lin_vel:Vec3,pub ang_vel:Vec3,
 pub delta_lin:Vec3,pub delta_ang:Vec3,pub joint_delta_vel:Vec<Scalar>,
 pub joint_inv_mass:Vec<Scalar>,pub push_lin:Vec3,pub push_ang:Vec3}
impl SolverBody{
 pub fn rigid(id:u64,inv_mass:Scalar,inv_inertia:Vec3,lin:Vec3,ang:Vec3)->Self{
  Self{id,is_multi_body:false,inv_mass,inv_inertia,lin_vel:lin,ang_vel:ang,
   delta_lin:Vec3::ZERO,delta_ang:Vec3::ZERO,joint_delta_vel:Vec::new(),
   joint_inv_mass:Vec::new(),push_lin:Vec3::ZERO,push_ang:Vec3::ZERO}}
 pub fn multi(id:u64,joint_inv_mass:Vec<Scalar>,lin:Vec3,ang:Vec3)->Self{
  let n=joint_inv_mass.len();
  Self{id,is_multi_body:true,inv_mass:0.0,inv_inertia:Vec3::ZERO,lin_vel:lin,ang_vel:ang,
   delta_lin:Vec3::ZERO,delta_ang:Vec3::ZERO,joint_delta_vel:vec![0.0;n],
   joint_inv_mass,push_lin:Vec3::ZERO,push_ang:Vec3::ZERO}}
 pub fn num_dofs(&self)->usize{6+self.joint_delta_vel.len()}
 /// Velocity along a row Jacobian (spatial part + joint part).
 pub fn row_velocity(&self,jac_spatial_lin:Vec3,jac_spatial_ang:Vec3,jac_joint:&[Scalar])->Scalar{
  (self.lin_vel+self.delta_lin).dot(jac_spatial_lin)
  +(self.ang_vel+self.delta_ang).dot(jac_spatial_ang)
  +self.joint_delta_vel.iter().zip(jac_joint.iter()).map(|(v,j)|v*j).sum::<Scalar>()}
 /// J M^-1 J^T contribution of this body.
 pub fn jac_diag(&self,jac_lin:Vec3,jac_ang:Vec3,jac_joint:&[Scalar])->Scalar{
  let lin=jac_lin.length2()*self.inv_mass;
  let ang=jac_ang.x*jac_ang.x*self.inv_inertia.x
         +jac_ang.y*jac_ang.y*self.inv_inertia.y
         +jac_ang.z*jac_ang.z*self.inv_inertia.z;
  let joint:f64=jac_joint.iter().zip(self.joint_inv_mass.iter())
   .map(|(j,m)|j*j*m).sum();
  lin+ang+joint}
 /// applyDeltaVee: accumulate impulse * M^-1 J^T into delta velocities.
 pub fn apply_delta_vee(&mut self,jac_lin:Vec3,jac_ang:Vec3,jac_joint:&[Scalar],impulse:Scalar){
  self.delta_lin+=jac_lin*(self.inv_mass*impulse);
  self.delta_ang+=Vec3::new(jac_ang.x*self.inv_inertia.x,
   jac_ang.y*self.inv_inertia.y,jac_ang.z*self.inv_inertia.z)*impulse;
  for (dv,(j,m)) in self.joint_delta_vel.iter_mut()
    .zip(jac_joint.iter().zip(self.joint_inv_mass.iter())){*dv+=j*m*impulse;}}
 pub fn write_back(&mut self){self.lin_vel+=self.delta_lin;self.ang_vel+=self.delta_ang;
  self.delta_lin=Vec3::ZERO;self.delta_ang=Vec3::ZERO;}
}
/// One constraint row between two solver bodies (contact, friction or
/// multi-body constraint row).
#[derive(Clone,Debug,PartialEq)]
pub struct SolverRow{pub body_a:usize,pub body_b:usize,
 pub jac_lin_a:Vec3,pub jac_ang_a:Vec3,pub jac_joint_a:Vec<Scalar>,
 pub jac_lin_b:Vec3,pub jac_ang_b:Vec3,pub jac_joint_b:Vec<Scalar>,
 pub rhs:Scalar,pub rhs_penetration:Scalar,pub cfm:Scalar,
 pub lower_limit:Scalar,pub upper_limit:Scalar,
 pub applied_impulse:Scalar,pub applied_push_impulse:Scalar,
 pub friction:Scalar,pub friction_index:i32,pub is_friction:bool,
 pub jac_diag_ab_inv:Scalar,pub restitution:Scalar}
impl SolverRow{
 pub fn new(body_a:usize,body_b:usize)->Self{Self{body_a,body_b,
  jac_lin_a:Vec3::ZERO,jac_ang_a:Vec3::ZERO,jac_joint_a:Vec::new(),
  jac_lin_b:Vec3::ZERO,jac_ang_b:Vec3::ZERO,jac_joint_b:Vec::new(),
  rhs:0.0,rhs_penetration:0.0,cfm:0.0,lower_limit:0.0,upper_limit:Scalar::INFINITY,
  applied_impulse:0.0,applied_push_impulse:0.0,friction:0.0,friction_index:-1,
  is_friction:false,jac_diag_ab_inv:0.0,restitution:0.0}}
}

/// btMultiBodyConstraintSolver: sequential-impulse solver extended with
/// multi-body rows.
pub struct MultiBodyConstraintSolver{
 pub info:SolverInfo,pub rows:Vec<SolverRow>,pub bodies:Vec<SolverBody>,
 pub num_tmp_solver_bodies:usize,pub solver_type:i32}
impl Default for MultiBodyConstraintSolver{fn default()->Self{Self::new()}}
impl MultiBodyConstraintSolver{
 pub fn new()->Self{Self{info:SolverInfo::default(),rows:Vec::new(),bodies:Vec::new(),
  num_tmp_solver_bodies:0,solver_type:1}} // BT_MULTI_BODY_SOLVER
 pub fn solver_type(&self)->i32{self.solver_type}
 pub fn reset(&mut self){self.rows.clear();self.bodies.clear();
  self.num_tmp_solver_bodies=0;}
 pub fn add_body(&mut self,b:SolverBody)->usize{self.bodies.push(b);
  self.num_tmp_solver_bodies=self.bodies.len();self.bodies.len()-1}
 pub fn add_row(&mut self,r:SolverRow){self.rows.push(r);}
 pub fn num_rows(&self)->usize{self.rows.len()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn solver_state(){let mut s=MultiBodyConstraintSolver::new();
  let i=s.add_body(SolverBody::rigid(1,1.0,Vec3::new(1.0,1.0,1.0),Vec3::ZERO,Vec3::ZERO));
  assert_eq!(i,0);s.add_row(SolverRow::new(0,0));assert_eq!(s.num_rows(),1);
  s.reset();assert_eq!(s.num_rows(),0);assert!(s.bodies.is_empty());}}
