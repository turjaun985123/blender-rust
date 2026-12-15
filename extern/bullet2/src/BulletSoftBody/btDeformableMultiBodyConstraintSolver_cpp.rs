//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyConstraintSolver.cpp` (Blender upstream 7d892b4e).
//! Group iteration loop interleaving rigid solver bodies with deformable contact solves.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyConstraintSolver.cpp";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: inherited btMultiBodyConstraintSolver single-iteration/setup/finish and manifold pool internals replaced by caller-supplied iteration closures; split-impulse phase, deformable/rigid interleaving, solver-body write-back/write-to and analytics implemented";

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
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidBodyState{pub id:u64,pub inv_mass:Scalar,
 pub linear_velocity:Vec3,pub angular_velocity:Vec3,pub companion_id:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverBody{pub original:Option<usize>,pub inv_mass:Scalar,
 pub linear_velocity:Vec3,pub angular_velocity:Vec3,
 pub delta_linear_velocity:Vec3,pub delta_angular_velocity:Vec3}
impl Default for SolverBody{
 fn default()->Self{Self{original:None,inv_mass:0.0,
  linear_velocity:Vec3::ZERO,angular_velocity:Vec3::ZERO,
  delta_linear_velocity:Vec3::ZERO,delta_angular_velocity:Vec3::ZERO}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SolverAnalytics{pub num_solver_calls:usize,
 pub num_iterations_used:usize,pub island_id:i32,pub num_bodies:usize,
 pub num_contact_manifolds:usize,pub remaining_residual:Scalar}
/// One split-impulse pool constraint between two solver bodies.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SplitConstraint{pub body_a:usize,pub body_b:usize,
 pub normal:Vec3,pub penetration:Scalar,pub erp:Scalar}
#[derive(Clone,Debug,Default)]
pub struct DeformableGroupSolver{
 pub pool:Vec<SolverBody>,
 pub max_override_iterations:usize,
 pub least_squares_residual:Scalar,
 pub analytics:SolverAnalytics,
 pub tmp_num_multi_body_constraints:usize}
impl DeformableGroupSolver{
 pub fn new()->Self{Self::default()}
 fn get_or_init(&mut self,index:usize,body:&RigidBodyState)->usize{
  if let Some(i)=self.pool.iter().position(|b|b.original==Some(index)){
   return i;}
  self.pool.push(SolverBody{original:Some(index),inv_mass:body.inv_mass,
   linear_velocity:body.linear_velocity,
   angular_velocity:body.angular_velocity,..SolverBody::default()});
  self.pool.len()-1}
 /// solverBodyWriteBack: rigid velocity = solver velocity + delta.
 pub fn solver_body_write_back(&self,bodies:&mut [RigidBodyState]){
  for sb in &self.pool{
   if let Some(i)=sb.original{
    if i<bodies.len(){
     bodies[i].linear_velocity=sb.linear_velocity+sb.delta_linear_velocity;
     bodies[i].angular_velocity=sb.angular_velocity+sb.delta_angular_velocity;}}}}
 /// writeToSolverBody: solver velocity = rigid velocity - delta.
 pub fn write_to_solver_body(&mut self,bodies:&[RigidBodyState]){
  for (i,body) in bodies.iter().enumerate(){
   let id=self.get_or_init(i,body);
   if body.inv_mass!=0.0{
    self.pool[id].linear_velocity=
     body.linear_velocity-self.pool[id].delta_linear_velocity;
    self.pool[id].angular_velocity=
     body.angular_velocity-self.pool[id].delta_angular_velocity;}}}
 /// resolveSplitPenetrationImpulse for one pool constraint.
 fn resolve_split(&mut self,c:&SplitConstraint,info:&SolverInfo)->Scalar{
  let n=c.normal.normalized();
  let (ia,ib)=(self.pool[c.body_a].inv_mass,self.pool[c.body_b].inv_mass);
  let denom=ia+ib;if denom<=0.0{return 0.0;}
  let va=self.pool[c.body_a].linear_velocity
   +self.pool[c.body_a].delta_linear_velocity;
  let vb=self.pool[c.body_b].linear_velocity
   +self.pool[c.body_b].delta_linear_velocity;
  let dn=(vb-va).dot(n)+c.penetration*c.erp/info.time_step;
  if dn>=0.0{return dn;}
  let lambda=-dn/denom;
  self.pool[c.body_a].delta_linear_velocity-=n*(lambda*ia);
  self.pool[c.body_b].delta_linear_velocity+=n*(lambda*ib);
  dn}
 /// Split-impulse phase: pool constraints + deformable projection hook.
 pub fn solve_split_impulse_iterations(&mut self,
   constraints:&[SplitConstraint],order:&[usize],
   deformable_split:&mut dyn FnMut()->Scalar,info:&SolverInfo)->Scalar{
  if !info.split_impulse{return 0.0;}
  let mut residual:Scalar=0.0;
  for iteration in 0..info.num_iterations{
   residual=0.0;
   for &j in order{
    if j<constraints.len(){
     let r=self.resolve_split(&constraints[j],info);
     residual=residual.max(r*r);}}
   let r=deformable_split();
   residual=residual.max(r*r);
   if residual<=info.least_squares_residual_threshold
     ||iteration+1>=info.num_iterations{break;}}
  residual}
 /// solveDeformableGroupIterations: split phase, then per iteration
 /// rigid solve -> write back -> deformable solve -> write to solver.
 pub fn solve_deformable_group_iterations(&mut self,
   bodies:&mut [RigidBodyState],num_deformable_bodies:usize,
   num_manifolds:usize,split_constraints:&[SplitConstraint],
   split_order:&[usize],
   rigid_iteration:&mut dyn FnMut(usize,&mut [SolverBody])->Scalar,
   deformable_contacts:&mut dyn FnMut(&mut [RigidBodyState])->Scalar,
   deformable_split:&mut dyn FnMut()->Scalar,
   info:&SolverInfo)->Scalar{
  self.write_to_solver_body(bodies);
  self.solve_split_impulse_iterations(
   split_constraints,split_order,deformable_split,info);
  let max_iterations=self.max_override_iterations.max(info.num_iterations);
  for iteration in 0..max_iterations{
   self.least_squares_residual=rigid_iteration(iteration,&mut self.pool);
   self.solver_body_write_back(bodies);
   if num_deformable_bodies>0{
    let deformable_residual=deformable_contacts(bodies);
    self.least_squares_residual=
     self.least_squares_residual.max(deformable_residual);}
   self.write_to_solver_body(bodies);
   if self.least_squares_residual<=info.least_squares_residual_threshold
     ||iteration+1>=max_iterations{
    self.analytics.num_solver_calls+=1;
    self.analytics.num_iterations_used=iteration+1;
    self.analytics.island_id=if bodies.is_empty(){-2}
     else{bodies[0].companion_id};
    self.analytics.num_bodies=bodies.len();
    self.analytics.num_contact_manifolds=num_manifolds;
    self.analytics.remaining_residual=self.least_squares_residual;
    break;}}
  self.solver_body_write_back(bodies);
  0.0}
 /// solveDeformableBodyGroup: setup/iterations/finish bracket; the
 /// multibody constraint list is stashed only for the duration.
 pub fn solve_deformable_body_group(&mut self,
   bodies:&mut [RigidBodyState],num_deformable_bodies:usize,
   num_manifolds:usize,num_multi_body_constraints:usize,
   split_constraints:&[SplitConstraint],split_order:&[usize],
   setup:&mut dyn FnMut(&mut [SolverBody]),
   finish:&mut dyn FnMut(&mut [SolverBody]),
   rigid_iteration:&mut dyn FnMut(usize,&mut [SolverBody])->Scalar,
   deformable_contacts:&mut dyn FnMut(&mut [RigidBodyState])->Scalar,
   deformable_split:&mut dyn FnMut()->Scalar,
   info:&SolverInfo){
  self.tmp_num_multi_body_constraints=num_multi_body_constraints;
  self.write_to_solver_body(bodies);
  setup(&mut self.pool);
  self.solve_deformable_group_iterations(bodies,num_deformable_bodies,
   num_manifolds,split_constraints,split_order,rigid_iteration,
   deformable_contacts,deformable_split,info);
  finish(&mut self.pool);
  self.tmp_num_multi_body_constraints=0;}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn body(id:u64,v:Vec3)->RigidBodyState{
  RigidBodyState{id,inv_mass:1.0,linear_velocity:v,
   angular_velocity:Vec3::ZERO,companion_id:5}}
 #[test] fn write_back_round_trip(){
  let mut solver=DeformableGroupSolver::new();
  let mut bodies=vec![body(1,Vec3::new(1.0,0.0,0.0))];
  solver.write_to_solver_body(&bodies);
  solver.pool[0].delta_linear_velocity=Vec3::new(0.0,2.0,0.0);
  solver.solver_body_write_back(&mut bodies);
  assert_eq!(bodies[0].linear_velocity,Vec3::new(1.0,2.0,0.0));
  solver.write_to_solver_body(&bodies);
  assert_eq!(solver.pool[0].linear_velocity,Vec3::new(1.0,0.0,0.0));}
 #[test] fn group_iterations_interleave_and_stop(){
  let mut solver=DeformableGroupSolver::new();
  let mut bodies=vec![body(1,Vec3::ZERO)];
  let info=SolverInfo{num_iterations:10,..SolverInfo::default()};
  let mut rigid_calls=0;let mut deformable_calls=0;
  solver.solve_deformable_group_iterations(&mut bodies,1,2,&[],&[],
   &mut |it,_pool|{rigid_calls+=1;if it>=2{0.0}else{1.0}},
   &mut |_b|{deformable_calls+=1;0.0},
   &mut ||0.0,&info);
  assert_eq!(rigid_calls,3);assert_eq!(deformable_calls,3);
  assert_eq!(solver.analytics.num_iterations_used,3);
  assert_eq!(solver.analytics.island_id,5);
  assert_eq!(solver.analytics.num_contact_manifolds,2);}
 #[test] fn split_impulse_separates(){
  let mut solver=DeformableGroupSolver::new();
  let mut bodies=vec![body(1,Vec3::ZERO),body(2,Vec3::ZERO)];
  solver.write_to_solver_body(&bodies);
  let c=SplitConstraint{body_a:0,body_b:1,normal:Vec3::new(0.0,1.0,0.0),
   penetration:0.06,erp:0.2};
  let info=SolverInfo::default();
  solver.solve_split_impulse_iterations(&[c],&[0],&mut ||0.0,&info);
  solver.solver_body_write_back(&mut bodies);
  assert!(bodies[1].linear_velocity.y>bodies[0].linear_velocity.y);}
}
