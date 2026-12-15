//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.h";
pub const ORIGINAL_LINES: u32 = 244;
pub const STATUS: &str = "written-partial: dispatcher/broadphase/solver/island-manager are id handles, not the C++ object graph; debug-draw and serialization entry points declared only";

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

/// Fixed-step accumulator behaviour of btDiscreteDynamicsWorld::stepSimulation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StepConfig{pub fixed_time_step:Scalar,pub max_sub_steps:u32}
impl Default for StepConfig{fn default()->Self{Self{fixed_time_step:1.0/60.0,max_sub_steps:1}}}
/// Result of planning one stepSimulation call.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StepPlan{pub sub_steps:u32,pub step_size:Scalar,pub interpolation_ratio:Scalar,pub dropped_time:Scalar}
/// Discrete dynamics world state: bodies, constraints, actions, islands,
/// predictive manifolds and the local-time accumulator.
pub struct DiscreteDynamicsWorld{
 pub gravity:Vec3,pub body_ids:Vec<u64>,pub non_static_body_ids:Vec<u64>,
 pub constraint_ids:Vec<u64>,pub sorted_constraint_ids:Vec<u64>,pub action_ids:Vec<u64>,
 pub predictive_manifold_ids:Vec<u64>,pub local_time:Scalar,pub fixed_time_step:Scalar,
 pub owns_island_manager:bool,pub owns_constraint_solver:bool,
 pub synchronize_all_motion_states:bool,pub apply_speculative_contact_restitution:bool,
 pub latency_motion_state_interpolation:bool,pub profile_timings:i32,
 pub solver_id:Option<u64>,pub island_manager_id:Option<u64>,pub num_tasks:i32}
impl Default for DiscreteDynamicsWorld{fn default()->Self{Self::new()}}
impl DiscreteDynamicsWorld{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),body_ids:Vec::new(),
  non_static_body_ids:Vec::new(),constraint_ids:Vec::new(),sorted_constraint_ids:Vec::new(),
  action_ids:Vec::new(),predictive_manifold_ids:Vec::new(),local_time:0.0,
  fixed_time_step:1.0/60.0,owns_island_manager:true,owns_constraint_solver:true,
  synchronize_all_motion_states:true,apply_speculative_contact_restitution:false,
  latency_motion_state_interpolation:true,profile_timings:0,solver_id:None,
  island_manager_id:None,num_tasks:0}}
 pub fn world_type(&self)->i32{2} // BT_DISCRETE_DYNAMICS_WORLD
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;}
 pub fn add_rigid_body(&mut self,id:u64,is_static:bool){
  if !self.body_ids.contains(&id){self.body_ids.push(id);}
  if !is_static&&!self.non_static_body_ids.contains(&id){self.non_static_body_ids.push(id);}}
 pub fn remove_rigid_body(&mut self,id:u64){
  self.body_ids.retain(|b|*b!=id);self.non_static_body_ids.retain(|b|*b!=id);}
 pub fn add_constraint(&mut self,id:u64){if !self.constraint_ids.contains(&id){self.constraint_ids.push(id);}}
 pub fn remove_constraint(&mut self,id:u64){
  self.constraint_ids.retain(|c|*c!=id);self.sorted_constraint_ids.retain(|c|*c!=id);}
 pub fn add_action(&mut self,id:u64){if !self.action_ids.contains(&id){self.action_ids.push(id);}}
 pub fn remove_action(&mut self,id:u64){self.action_ids.retain(|a|*a!=id);}
 pub fn set_constraint_solver(&mut self,id:Option<u64>,owns:bool){self.solver_id=id;self.owns_constraint_solver=owns;}
 pub fn set_num_tasks(&mut self,n:i32){self.num_tasks=n.max(0);}
 pub fn release_predictive_contacts(&mut self){self.predictive_manifold_ids.clear();}
 /// Plan substeps exactly as the original accumulator: with max_sub_steps==0 a
 /// single variable step; otherwise accumulate, clamp, and keep the remainder
 /// as the motion-state interpolation ratio.
 pub fn plan_step(&mut self,dt:Scalar,cfg:StepConfig)->StepPlan{
  self.fixed_time_step=cfg.fixed_time_step;
  if cfg.max_sub_steps==0{self.local_time=0.0;
   return StepPlan{sub_steps:1,step_size:dt,interpolation_ratio:1.0,dropped_time:0.0};}
  self.local_time+=dt;
  let mut n=(self.local_time/cfg.fixed_time_step) as u32;
  let mut dropped=0.0;
  if n>cfg.max_sub_steps{dropped=self.local_time-cfg.max_sub_steps as Scalar*cfg.fixed_time_step;
   n=cfg.max_sub_steps;self.local_time=cfg.max_sub_steps as Scalar*cfg.fixed_time_step;}
  self.local_time-=n as Scalar*cfg.fixed_time_step;
  let ratio=if cfg.fixed_time_step>0.0{self.local_time/cfg.fixed_time_step}else{0.0};
  StepPlan{sub_steps:n,step_size:cfg.fixed_time_step,interpolation_ratio:ratio,dropped_time:dropped}}
 /// Sort constraints by island id (stable), mirroring the solver-island callback.
 pub fn sort_constraints_by_island(&mut self,island_of:&dyn Fn(u64)->i32){
  self.sorted_constraint_ids=self.constraint_ids.clone();
  self.sorted_constraint_ids.sort_by_key(|c|island_of(*c));}
}
/// InplaceSolverIslandCallback parameters.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct InplaceSolverIslandCallback{pub solver_info_iterations:u32,pub debug_drawer:bool,pub stack_alloc_size:usize}
impl Default for InplaceSolverIslandCallback{fn default()->Self{Self{solver_info_iterations:10,debug_drawer:false,stack_alloc_size:0}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn accumulator(){let mut w=DiscreteDynamicsWorld::new();
  let p=w.plan_step(1.0/30.0,StepConfig{fixed_time_step:1.0/60.0,max_sub_steps:4});
  assert_eq!(p.sub_steps,2);assert!(p.interpolation_ratio.abs()<1e-9);
  let p=w.plan_step(1.0,StepConfig{fixed_time_step:1.0/60.0,max_sub_steps:2});
  assert_eq!(p.sub_steps,2);assert!(p.dropped_time>0.9);}
 #[test] fn bodies(){let mut w=DiscreteDynamicsWorld::new();w.add_rigid_body(1,true);
  w.add_rigid_body(2,false);assert_eq!(w.non_static_body_ids,vec![2]);
  w.remove_rigid_body(2);assert!(w.non_static_body_ids.is_empty());}}
