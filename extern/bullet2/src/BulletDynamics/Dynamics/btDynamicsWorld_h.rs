//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btDynamicsWorld.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btDynamicsWorld.h";
pub const ORIGINAL_LINES: u32 = 174;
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

/// Mirrors btDynamicsWorldType.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DynamicsWorldType{Simple=1,Discrete=2,Continuous=3,SoftRigid=4,Gpu=5,SoftMultiBody=6}
/// Solver-wide contact parameters (btContactSolverInfo subset used by worlds).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactSolverInfo{pub split_impulse:bool,pub split_impulse_penetration_threshold:Scalar,
 pub num_iterations:u32,pub erp:Scalar,pub erp2:Scalar,pub global_cfm:Scalar,
 pub restitution:Scalar,pub max_error_reduction:Scalar,pub sor:Scalar,
 pub warmstarting_factor:Scalar,pub friction:Scalar,pub damping:Scalar}
impl Default for ContactSolverInfo{fn default()->Self{Self{split_impulse:false,
 split_impulse_penetration_threshold:-0.04,num_iterations:10,erp:0.2,erp2:0.8,global_cfm:0.0,
 restitution:0.0,max_error_reduction:20.0,sor:1.0,warmstarting_factor:0.85,friction:0.3,damping:1.0}}}
/// An action (btActionInterface): per-step callback, e.g. a character controller.
pub trait Action{fn update_action(&mut self,dt:Scalar);fn debug_draw(&self)->Vec<(Vec3,Vec3)>}
/// A typed constraint handle as seen by the world (btTypedConstraint identity).
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct ConstraintRef{pub id:u64,pub body_a:u64,pub body_b:u64,pub disable_collisions:bool}
/// Abstract dynamics world: gravity, constraints, actions, solver info, stepping
/// contract. Concrete worlds (simple/discrete/multi-body) implement `step`.
pub struct DynamicsWorld{
 pub gravity:Vec3,pub constraints:Vec<ConstraintRef>,pub action_ids:Vec<u64>,
 pub solver_info:ContactSolverInfo,pub world_type:DynamicsWorldType,
 pub num_tasks:i32,pub internal_tick:Option<fn(&mut Self,Scalar)>,
 pub pre_tick:Option<fn(&mut Self,Scalar)>,pub owns_solver:bool,pub solver_id:Option<u64>}
impl DynamicsWorld{
 pub fn new(world_type:DynamicsWorldType)->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),
  constraints:Vec::new(),action_ids:Vec::new(),solver_info:ContactSolverInfo::default(),
  world_type,num_tasks:0,internal_tick:None,pre_tick:None,owns_solver:false,solver_id:None}}
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;}
 pub fn gravity(&self)->Vec3{self.gravity}
 pub fn add_constraint(&mut self,c:ConstraintRef){
  if !self.constraints.iter().any(|x|x.id==c.id){self.constraints.push(c);}}
 pub fn remove_constraint(&mut self,id:u64){self.constraints.retain(|c|c.id!=id);}
 pub fn num_constraints(&self)->usize{self.constraints.len()}
 pub fn constraint(&self,i:usize)->Option<&ConstraintRef>{self.constraints.get(i)}
 pub fn add_action(&mut self,id:u64){if !self.action_ids.contains(&id){self.action_ids.push(id);}}
 pub fn remove_action(&mut self,id:u64){self.action_ids.retain(|a|*a!=id);}
 pub fn set_constraint_solver(&mut self,id:Option<u64>,owns:bool){self.solver_id=id;self.owns_solver=owns;}
 pub fn set_num_tasks(&mut self,n:i32){self.num_tasks=n.max(0);}
 /// Constraints whose linked bodies must not collide with each other.
 pub fn collision_disabled_pairs(&self)->Vec<(u64,u64)>{
  self.constraints.iter().filter(|c|c.disable_collisions).map(|c|(c.body_a,c.body_b)).collect()}
 pub fn run_pre_tick(&mut self,dt:Scalar){if let Some(f)=self.pre_tick{f(self,dt);}}
 pub fn run_internal_tick(&mut self,dt:Scalar){if let Some(f)=self.internal_tick{f(self,dt);}}
}
/// Serialized world info (btDynamicsWorldFloatData / DoubleData share layout).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DynamicsWorldData{pub gravity:Vec3,pub solver_info:ContactSolverInfo}
impl DynamicsWorldData{
 pub fn capture(w:&DynamicsWorld)->Self{Self{gravity:w.gravity,solver_info:w.solver_info}}
 pub fn apply(&self,w:&mut DynamicsWorld){w.gravity=self.gravity;w.solver_info=self.solver_info;}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn constraint_bookkeeping(){let mut w=DynamicsWorld::new(DynamicsWorldType::Discrete);
  w.add_constraint(ConstraintRef{id:1,body_a:2,body_b:3,disable_collisions:true});
  w.add_constraint(ConstraintRef{id:1,body_a:2,body_b:3,disable_collisions:true});
  assert_eq!(w.num_constraints(),1);assert_eq!(w.collision_disabled_pairs(),vec![(2,3)]);
  w.remove_constraint(1);assert_eq!(w.num_constraints(),0);}
 #[test] fn data_roundtrip(){let mut w=DynamicsWorld::new(DynamicsWorldType::Simple);
  w.set_gravity(Vec3::new(0.0,-9.81,0.0));let d=DynamicsWorldData::capture(&w);
  let mut w2=DynamicsWorld::new(DynamicsWorldType::Simple);d.apply(&mut w2);
  assert_eq!(w2.gravity().y,-9.81);}}
