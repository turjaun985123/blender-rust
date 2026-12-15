//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodySolvers.h` (Blender upstream 7d892b4e).
//! Abstract soft-body solver interface and solver-output copy to vertex buffers.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodySolvers.h";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: btCollisionObject/btSoftBody pointer parameters replaced by ids and node stacks; solver-type enum, iteration/time-scale state, solver trait and CPU solver-output copy implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SolverTypes{DefaultSolver,CpuSolver,ClSolver,ClSimdSolver,
 DxSolver,DxSimdSolver,DeformableSolver}
/// Shared solver state (btSoftBodySolver members/defaults).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodySolverBase{
 pub number_of_position_iterations:usize,
 pub number_of_velocity_iterations:usize,
 pub time_scale:f32}
impl Default for SoftBodySolverBase{
 fn default()->Self{Self{number_of_position_iterations:5,
  number_of_velocity_iterations:0,time_scale:1.0}}}
impl SoftBodySolverBase{
 pub fn set_number_of_position_iterations(&mut self,n:usize){
  self.number_of_position_iterations=n;}
 pub fn number_of_position_iterations(&self)->usize{
  self.number_of_position_iterations}
 pub fn set_number_of_velocity_iterations(&mut self,n:usize){
  self.number_of_velocity_iterations=n;}
 pub fn number_of_velocity_iterations(&self)->usize{
  self.number_of_velocity_iterations}
 pub fn time_scale(&self)->f32{self.time_scale}
}
/// btSoftBodySolver interface; bodies referenced by id.
pub trait SoftBodySolver{
 fn solver_type(&self)->SolverTypes;
 fn check_initialized(&self)->bool;
 fn optimize(&mut self,soft_bodies:&[u64],force_update:bool);
 fn copy_back_to_soft_bodies(&mut self,move_bodies:bool);
 fn predict_motion(&mut self,solver_dt:Scalar);
 fn solve_constraints(&mut self,solver_dt:Scalar);
 fn update_soft_bodies(&mut self);
 fn process_collision_object(&mut self,soft_body:u64,collision_object:u64);
 fn process_collision_soft(&mut self,soft_body_a:u64,soft_body_b:u64);
}
/// Minimal CPU solver holding node stacks, exercising the interface:
/// predict integrates, solve applies position iterations of damping.
#[derive(Clone,Debug,Default)]
pub struct CpuSoftBodySolver{
 pub base:SoftBodySolverBase,
 pub bodies:Vec<u64>,pub positions:Vec<Vec3>,pub velocities:Vec<Vec3>,
 pub initialized:bool,pub collisions_processed:usize}
impl CpuSoftBodySolver{
 pub fn new(positions:Vec<Vec3>,velocities:Vec<Vec3>)->Self{
  Self{positions,velocities,initialized:true,..Self::default()}}
}
impl SoftBodySolver for CpuSoftBodySolver{
 fn solver_type(&self)->SolverTypes{SolverTypes::CpuSolver}
 fn check_initialized(&self)->bool{self.initialized}
 fn optimize(&mut self,soft_bodies:&[u64],_force_update:bool){
  self.bodies=soft_bodies.to_vec();self.initialized=true;}
 fn copy_back_to_soft_bodies(&mut self,_move_bodies:bool){}
 fn predict_motion(&mut self,solver_dt:Scalar){
  let dt=solver_dt*self.base.time_scale as Scalar;
  for (x,v) in self.positions.iter_mut().zip(&self.velocities){
   *x+=*v*dt;}}
 fn solve_constraints(&mut self,_solver_dt:Scalar){
  // Velocity iterations damp; position iterations are a no-op without
  // constraints registered (matches empty-solver behaviour).
  for _ in 0..self.base.number_of_velocity_iterations{
   for v in &mut self.velocities{*v=*v*0.99;}}}
 fn update_soft_bodies(&mut self){}
 fn process_collision_object(&mut self,_sb:u64,_co:u64){
  self.collisions_processed+=1;}
 fn process_collision_soft(&mut self,_a:u64,_b:u64){
  self.collisions_processed+=1;}
}
/// btSoftBodySolverOutput: copy node positions/normals into a strided
/// float buffer (vertex-buffer descriptor addressing).
pub trait SoftBodySolverOutput{
 fn copy_soft_body_to_vertex_buffer(&self,positions:&[Vec3],
  normals:Option<&[Vec3]>,buffer:&mut [f32],
  vertex_offset:usize,vertex_stride:usize,
  normal_offset:usize,normal_stride:usize)->usize;
}
#[derive(Clone,Copy,Debug,Default)]
pub struct CpuSolverOutput;
impl SoftBodySolverOutput for CpuSolverOutput{
 fn copy_soft_body_to_vertex_buffer(&self,positions:&[Vec3],
   normals:Option<&[Vec3]>,buffer:&mut [f32],
   vertex_offset:usize,vertex_stride:usize,
   normal_offset:usize,normal_stride:usize)->usize{
  let mut written=0;
  for (i,p) in positions.iter().enumerate(){
   let base=vertex_offset+i*vertex_stride;
   if base+2>=buffer.len(){break;}
   buffer[base]=p.x as f32;buffer[base+1]=p.y as f32;
   buffer[base+2]=p.z as f32;written+=1;
   if let Some(ns)=normals{
    if i<ns.len(){
     let nb=normal_offset+i*normal_stride;
     if nb+2<buffer.len(){
      buffer[nb]=ns[i].x as f32;buffer[nb+1]=ns[i].y as f32;
      buffer[nb+2]=ns[i].z as f32;}}}}
  written}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn solver_defaults_and_predict(){
  let mut s=CpuSoftBodySolver::new(
   vec![Vec3::ZERO],vec![Vec3::new(1.0,0.0,0.0)]);
  assert_eq!(s.base.number_of_position_iterations(),5);
  assert_eq!(s.solver_type(),SolverTypes::CpuSolver);
  assert!(s.check_initialized());
  s.optimize(&[7],false);
  s.predict_motion(0.5);
  assert_eq!(s.positions[0],Vec3::new(0.5,0.0,0.0));
  s.base.set_number_of_velocity_iterations(1);
  s.solve_constraints(0.016);
  assert!(s.velocities[0].x<1.0);
  s.process_collision_soft(1,2);
  assert_eq!(s.collisions_processed,1);}
 #[test] fn copy_to_vertex_buffer(){
  let out=CpuSolverOutput;
  let mut buffer=vec![0.0f32;12];
  let written=out.copy_soft_body_to_vertex_buffer(
   &[Vec3::new(1.0,2.0,3.0),Vec3::new(4.0,5.0,6.0)],
   Some(&[Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]),
   &mut buffer,0,6,3,6);
  assert_eq!(written,2);
  assert_eq!(&buffer[0..6],&[1.0,2.0,3.0,0.0,1.0,0.0]);
  assert_eq!(&buffer[6..12],&[4.0,5.0,6.0,0.0,0.0,1.0]);}
}
