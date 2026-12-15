//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyDynamicsWorld.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyDynamicsWorld.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: dispatcher/broadphase/solver are id handles; debug-draw and serialization declared only";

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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn from_axis_angle(axis:Vec3,angle:Scalar)->Self{let h=angle*0.5;let a=axis.normalized();
  Self::new(a.x*h.sin(),a.y*h.sin(),a.z*h.sin(),h.cos())}
 pub fn length2(self)->Scalar{self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w}
 pub fn normalized(self)->Self{let l=self.length2().sqrt();if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn mul(self,o:Self)->Self{Self::new(
  self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z)}
 pub fn rotate(self,v:Vec3)->Vec3{let qv=Vec3::new(self.x,self.y,self.z);
  v+qv.cross(qv.cross(v)+v*self.w)*2.0}
 /// Integrate angular velocity (world frame) over dt, as btTransformUtil does.
 pub fn integrate(self,ang_vel:Vec3,dt:Scalar)->Self{
  let dq=Self::new(ang_vel.x,ang_vel.y,ang_vel.z,0.0).mul(self);
  Self::new(self.x+dq.x*0.5*dt,self.y+dq.y*0.5*dt,self.z+dq.z*0.5*dt,self.w+dq.w*0.5*dt).normalized()}
 pub fn angle_to(self,o:Self)->Scalar{let d=(self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w).abs().min(1.0);2.0*d.acos()}
}

/// Minimal articulated body state used by the world: base transform/velocity
/// plus per-link joint positions/velocities and parent topology.
#[derive(Clone,Debug,PartialEq)]
pub struct MultiBodyState{pub id:u64,pub base_pos:Vec3,pub base_quat:Quat,
 pub base_lin_vel:Vec3,pub base_ang_vel:Vec3,pub base_mass:Scalar,
 pub link_parents:Vec<i32>,pub link_offsets:Vec<Vec3>,
 pub joint_pos:Vec<Scalar>,pub joint_vel:Vec<Scalar>,
 pub joint_axes:Vec<Vec3>,pub link_world_pos:Vec<Vec3>,
 pub gravity:Vec3,pub island:i32,pub active:bool,pub fixed_base:bool,
 pub applied_joint_torque:Vec<Scalar>}
impl MultiBodyState{
 pub fn new(id:u64,base_mass:Scalar,fixed_base:bool)->Self{Self{id,
  base_pos:Vec3::ZERO,base_quat:Quat::IDENTITY,base_lin_vel:Vec3::ZERO,
  base_ang_vel:Vec3::ZERO,base_mass,link_parents:Vec::new(),link_offsets:Vec::new(),
  joint_pos:Vec::new(),joint_vel:Vec::new(),joint_axes:Vec::new(),
  link_world_pos:Vec::new(),gravity:Vec3::new(0.0,-10.0,0.0),island:-1,
  active:true,fixed_base,applied_joint_torque:Vec::new()}}
 pub fn add_link(&mut self,parent:i32,offset:Vec3,axis:Vec3)->usize{
  self.link_parents.push(parent);self.link_offsets.push(offset);
  self.joint_pos.push(0.0);self.joint_vel.push(0.0);self.joint_axes.push(axis);
  self.link_world_pos.push(Vec3::ZERO);self.applied_joint_torque.push(0.0);
  self.link_parents.len()-1}
 pub fn num_links(&self)->usize{self.link_parents.len()}
 /// forwardKinematics: revolute chain, parents precede children.
 pub fn forward_kinematics(&mut self){
  let mut quats:Vec<Quat>=Vec::with_capacity(self.num_links());
  for i in 0..self.num_links(){
   let parent=self.link_parents[i];
   let (p_pos,p_quat)=if parent<0{(self.base_pos,self.base_quat)}
    else{(self.link_world_pos[parent as usize],quats[parent as usize])};
   let q=p_quat.mul(Quat::from_axis_angle(self.joint_axes[i],self.joint_pos[i]));
   self.link_world_pos[i]=p_pos+p_quat.rotate(self.link_offsets[i]);
   quats.push(q);}}
 pub fn clear_forces(&mut self){
  for t in&mut self.applied_joint_torque{*t=0.0;}}
}

/// btMultiBodyDynamicsWorld state: rigid bodies (ids), multi-bodies,
/// multi-body constraints and the multi-body solver.
pub struct MultiBodyDynamicsWorld{
 pub gravity:Vec3,pub rigid_body_ids:Vec<u64>,pub multi_bodies:Vec<MultiBodyState>,
 pub multi_body_constraint_ids:Vec<u64>,pub constraint_ids:Vec<u64>,
 pub solver_id:Option<u64>,pub owns_solver:bool,pub local_time:Scalar}
impl Default for MultiBodyDynamicsWorld{fn default()->Self{Self::new()}}
impl MultiBodyDynamicsWorld{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),rigid_body_ids:Vec::new(),
  multi_bodies:Vec::new(),multi_body_constraint_ids:Vec::new(),
  constraint_ids:Vec::new(),solver_id:None,owns_solver:true,local_time:0.0}}
 pub fn world_type(&self)->i32{2}
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;
  for mb in&mut self.multi_bodies{mb.gravity=g;}}
 pub fn add_multi_body(&mut self,mut mb:MultiBodyState){mb.gravity=self.gravity;
  if !self.multi_bodies.iter().any(|x|x.id==mb.id){self.multi_bodies.push(mb);}}
 pub fn remove_multi_body(&mut self,id:u64){self.multi_bodies.retain(|m|m.id!=id);}
 pub fn num_multi_bodies(&self)->usize{self.multi_bodies.len()}
 pub fn multi_body(&self,i:usize)->Option<&MultiBodyState>{self.multi_bodies.get(i)}
 pub fn add_multi_body_constraint(&mut self,id:u64){
  if !self.multi_body_constraint_ids.contains(&id){self.multi_body_constraint_ids.push(id);}}
 pub fn remove_multi_body_constraint(&mut self,id:u64){
  self.multi_body_constraint_ids.retain(|c|*c!=id);}
 pub fn num_multi_body_constraints(&self)->usize{self.multi_body_constraint_ids.len()}
 pub fn set_multi_body_constraint_solver(&mut self,id:Option<u64>,owns:bool){
  self.solver_id=id;self.owns_solver=owns;}
 pub fn forward_kinematics(&mut self){
  for mb in&mut self.multi_bodies{mb.forward_kinematics();}}
 pub fn clear_multi_body_forces(&mut self){
  for mb in&mut self.multi_bodies{mb.clear_forces();}}
 pub fn clear_forces(&mut self){self.clear_multi_body_forces();}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn world_bookkeeping(){let mut w=MultiBodyDynamicsWorld::new();
  let mut mb=MultiBodyState::new(1,1.0,false);
  mb.add_link(-1,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0));
  w.add_multi_body(mb);assert_eq!(w.num_multi_bodies(),1);
  w.forward_kinematics();
  assert_eq!(w.multi_body(0).unwrap().link_world_pos[0],Vec3::new(1.0,0.0,0.0));
  w.remove_multi_body(1);assert_eq!(w.num_multi_bodies(),0);}}
