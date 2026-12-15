//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btSimpleDynamicsWorld.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btSimpleDynamicsWorld.h";
pub const ORIGINAL_LINES: u32 = 84;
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

/// btSimpleDynamicsWorld: no islands, no constraint solver of its own; bodies
/// are integrated directly and actions updated each step.
pub struct SimpleDynamicsWorld{
 pub gravity:Vec3,pub body_ids:Vec<u64>,pub action_ids:Vec<u64>,
 pub solver_id:Option<u64>,pub owns_solver:bool}
impl Default for SimpleDynamicsWorld{fn default()->Self{Self::new()}}
impl SimpleDynamicsWorld{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),body_ids:Vec::new(),
  action_ids:Vec::new(),solver_id:None,owns_solver:false}}
 pub fn world_type(&self)->i32{1} // BT_SIMPLE_DYNAMICS_WORLD
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;}
 pub fn gravity(&self)->Vec3{self.gravity}
 pub fn add_rigid_body(&mut self,id:u64){if !self.body_ids.contains(&id){self.body_ids.push(id);}}
 pub fn remove_rigid_body(&mut self,id:u64){self.body_ids.retain(|b|*b!=id);}
 pub fn remove_collision_object(&mut self,id:u64){self.remove_rigid_body(id);}
 pub fn add_action(&mut self,id:u64){if !self.action_ids.contains(&id){self.action_ids.push(id);}}
 pub fn remove_action(&mut self,id:u64){self.action_ids.retain(|a|*a!=id);}
 pub fn set_constraint_solver(&mut self,id:Option<u64>){self.solver_id=id;}
 pub fn constraint_solver(&self)->Option<u64>{self.solver_id}
 pub fn num_bodies(&self)->usize{self.body_ids.len()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn bookkeeping(){let mut w=SimpleDynamicsWorld::new();w.add_rigid_body(7);
  w.add_rigid_body(7);assert_eq!(w.num_bodies(),1);w.remove_collision_object(7);
  assert_eq!(w.num_bodies(),0);assert_eq!(w.gravity().y,-10.0);}}
