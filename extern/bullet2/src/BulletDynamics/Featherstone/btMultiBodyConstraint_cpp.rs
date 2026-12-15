//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 388;
pub const STATUS: &str = "written-partial: spatial-algebra Jacobian assembly against btMultiBody internals reduced to dense row operations; applyDeltaVee and fillMultiBodyConstraint arithmetic implemented";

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

/// btTypedMultiBodyConstraintType values.
pub const MULTIBODY_CONSTRAINT_LIMIT:i32=3;
pub const MULTIBODY_CONSTRAINT_1DOF_JOINT_MOTOR:i32=4;
pub const MULTIBODY_CONSTRAINT_GEAR:i32=5;
pub const MULTIBODY_CONSTRAINT_POINT_TO_POINT:i32=6;
pub const MULTIBODY_CONSTRAINT_SLIDER:i32=7;
pub const MULTIBODY_CONSTRAINT_SPHERICAL_MOTOR:i32=8;
pub const MULTIBODY_CONSTRAINT_FIXED:i32=9;
pub const MAX_MULTIBODY_CONSTRAINT_TYPE:i32=10;
/// Solver parameters relevant to constraint row creation (btSolverInfo subset).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverInfo{pub erp:Scalar,pub erp2:Scalar,pub global_cfm:Scalar,
 pub split_impulse:bool,pub num_iterations:u32,pub warmstarting_factor:Scalar,
 pub max_error_reduction:Scalar,pub sor:Scalar,pub time_step:Scalar}
impl Default for SolverInfo{fn default()->Self{Self{erp:0.2,erp2:0.8,global_cfm:0.0,
 split_impulse:false,num_iterations:10,warmstarting_factor:0.85,
 max_error_reduction:20.0,sor:1.0,time_step:1.0/60.0}}}
/// Jacobian scratch space (btMultiBodyJacobianData): per-side spatial Jacobians
/// flattened as rows x (6 + num_dofs) blocks.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct JacobianData{pub jac_a:Vec<Scalar>,pub jac_b:Vec<Scalar>,
 pub delta_vel_a:Vec<Scalar>,pub delta_vel_b:Vec<Scalar>}
impl JacobianData{
 pub fn resize(&mut self,rows:usize,size_a:usize,size_b:usize){
  self.jac_a=vec![0.0;rows*size_a];self.jac_b=vec![0.0;rows*size_b];
  self.delta_vel_a=vec![0.0;size_a];self.delta_vel_b=vec![0.0;size_b];}
}
/// One filled solver row produced by fillMultiBodyConstraint.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverRow{pub rhs:Scalar,pub cfm:Scalar,pub lower_limit:Scalar,
 pub upper_limit:Scalar,pub jac_diag_ab_inv:Scalar,pub applied_impulse:Scalar,
 pub is_friction:bool,pub desired_velocity:Scalar}
/// Base multi-body constraint (btMultiBodyConstraint). Bodies are ids;
/// link -1 is the base, link >= num_links denotes a rigid body in the
/// original encoding (fixedBodyId).
#[derive(Clone,Debug)]
pub struct MultiBodyConstraint{
 pub fixed_body_id:i32,pub body_a:Option<u64>,pub body_b:Option<u64>,
 pub link_a:i32,pub link_b:i32,pub constraint_type:i32,pub num_rows:usize,
 pub jac_size_a:usize,pub jac_size_both:usize,pub pos_offset:usize,
 pub is_unilateral:bool,pub num_dofs_finalized:usize,
 pub max_applied_impulse:Scalar,pub applied_impulses:Vec<Scalar>,
 pub positions:Vec<Scalar>,pub jacobians_a:Vec<Scalar>,pub jacobians_b:Vec<Scalar>,
 pub dofs_a:usize,pub dofs_b:usize,pub enabled:bool}
impl MultiBodyConstraint{
 pub fn new(body_a:Option<u64>,body_b:Option<u64>,link_a:i32,link_b:i32,
   num_rows:usize,is_unilateral:bool,constraint_type:i32)->Self{
  Self{fixed_body_id:-1,body_a,body_b,link_a,link_b,constraint_type,num_rows,
   jac_size_a:0,jac_size_both:0,pos_offset:0,is_unilateral,num_dofs_finalized:0,
   max_applied_impulse:Scalar::INFINITY,applied_impulses:vec![0.0;num_rows],
   positions:vec![0.0;num_rows],jacobians_a:Vec::new(),jacobians_b:Vec::new(),
   dofs_a:0,dofs_b:0,enabled:true}}
 /// updateJacobianSizes: each side needs 6 (base spatial) + its DOFs.
 pub fn update_jacobian_sizes(&mut self,dofs_a:usize,dofs_b:usize){
  self.dofs_a=dofs_a;self.dofs_b=dofs_b;
  self.jac_size_a=6+dofs_a;self.jac_size_both=self.jac_size_a+6+dofs_b;}
 pub fn allocate_jacobians(&mut self){
  self.jacobians_a=vec![0.0;self.num_rows*self.jac_size_a];
  self.jacobians_b=vec![0.0;self.num_rows*(self.jac_size_both-self.jac_size_a)];}
 pub fn jacobian_a(&self,row:usize)->&[Scalar]{
  &self.jacobians_a[row*self.jac_size_a..(row+1)*self.jac_size_a]}
 pub fn jacobian_b(&self,row:usize)->&[Scalar]{let s=self.jac_size_both-self.jac_size_a;
  &self.jacobians_b[row*s..(row+1)*s]}
 pub fn set_max_applied_impulse(&mut self,v:Scalar){self.max_applied_impulse=v.abs();}
 pub fn internal_set_applied_impulse(&mut self,row:usize,v:Scalar){
  if row<self.applied_impulses.len(){self.applied_impulses[row]=v;}}
 pub fn applied_impulse(&self,row:usize)->Scalar{
  self.applied_impulses.get(row).copied().unwrap_or(0.0)}
 pub fn position(&self,row:usize)->Scalar{self.positions.get(row).copied().unwrap_or(0.0)}
 pub fn set_position(&mut self,row:usize,v:Scalar){
  if row<self.positions.len(){self.positions[row]=v;}}
 /// fillMultiBodyConstraint core: rhs from position error (ERP/dt, clamped to
 /// max error reduction), limits from max applied impulse, cfm from solver.
 pub fn fill_row(&self,info:&SolverInfo,pos_error:Scalar,lower:Scalar,upper:Scalar,
   relaxation:Scalar,is_friction:bool,desired_velocity:Scalar,cfm_slip:Scalar,
   jac_diag_ab:Scalar)->SolverRow{
  let erp=if info.split_impulse{info.erp2}else{info.erp};
  let mut rhs=if info.time_step>0.0{-pos_error*erp/info.time_step*relaxation}else{0.0};
  rhs=rhs.clamp(-info.max_error_reduction,info.max_error_reduction);
  if is_friction{rhs=desired_velocity;}
  let lo=lower.max(-self.max_applied_impulse);
  let hi=upper.min(self.max_applied_impulse);
  SolverRow{rhs,cfm:info.global_cfm+cfm_slip,lower_limit:lo,upper_limit:hi,
   jac_diag_ab_inv:if jac_diag_ab>1e-12{1.0/(jac_diag_ab+info.global_cfm)}else{0.0},
   applied_impulse:0.0,is_friction,desired_velocity}}
}

/// applyDeltaVee: delta_vee += J^T * impulse for one side, where J is the
/// flattened row Jacobian (first 6 entries spatial, rest joint DOFs).
pub fn apply_delta_vee(jacobian:&[Scalar],delta_vee:&mut [Scalar],impulse:Scalar){
 for (dv,j) in delta_vee.iter_mut().zip(jacobian.iter()){*dv+=j*impulse;}}
/// Effective mass denominator J * M^-1 * J^T given per-coordinate inverse
/// masses (spatial + DOF) for both sides.
pub fn jac_diag_ab(jac_a:&[Scalar],inv_mass_a:&[Scalar],
  jac_b:&[Scalar],inv_mass_b:&[Scalar])->Scalar{
 let side=|j:&[Scalar],m:&[Scalar]|j.iter().zip(m.iter()).map(|(a,b)|a*a*b).sum::<Scalar>();
 side(jac_a,inv_mass_a)+side(jac_b,inv_mass_b)}
/// Relative velocity along a row: J_a . v_a + J_b . v_b.
pub fn row_velocity(jac_a:&[Scalar],vel_a:&[Scalar],jac_b:&[Scalar],vel_b:&[Scalar])->Scalar{
 let dot=|a:&[Scalar],b:&[Scalar]|a.iter().zip(b.iter()).map(|(x,y)|x*y).sum::<Scalar>();
 dot(jac_a,vel_a)+dot(jac_b,vel_b)}
/// Solve one row (projected Gauss-Seidel) and apply delta-vee to both sides.
/// Returns the impulse delta actually applied after clamping.
pub fn solve_row(row:&mut SolverRow,rel_vel:Scalar,
  jac_a:&[Scalar],jac_b:&[Scalar],
  delta_vel_a:&mut [Scalar],delta_vel_b:&mut [Scalar])->Scalar{
 let lambda=-(rel_vel-row.rhs)*row.jac_diag_ab_inv;
 let old=row.applied_impulse;
 row.applied_impulse=(old+lambda).clamp(row.lower_limit,row.upper_limit);
 let delta=row.applied_impulse-old;
 apply_delta_vee(jac_a,delta_vel_a,delta);
 apply_delta_vee(jac_b,delta_vel_b,delta);
 delta}
/// Warm-start scaling of accumulated impulses between frames.
pub fn warm_start(rows:&mut [SolverRow],factor:Scalar){
 for r in rows{r.applied_impulse*=factor;}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn delta_vee_and_solve(){
  let jac=[1.0,0.0,2.0];let mut dv=[0.0;3];
  apply_delta_vee(&jac,&mut dv,0.5);assert_eq!(dv,[0.5,0.0,1.0]);
  assert_eq!(jac_diag_ab(&jac,&[1.0,1.0,0.25],&[],&[]),2.0);
  let mut row=SolverRow{rhs:0.0,cfm:0.0,lower_limit:-10.0,upper_limit:10.0,
   jac_diag_ab_inv:0.5,applied_impulse:0.0,is_friction:false,desired_velocity:0.0};
  let mut dva=[0.0;3];let mut dvb=[0.0;0];
  let d=solve_row(&mut row,-4.0,&jac,&[],&mut dva,&mut dvb);
  assert_eq!(d,2.0);assert_eq!(dva,[2.0,0.0,4.0]);}}
