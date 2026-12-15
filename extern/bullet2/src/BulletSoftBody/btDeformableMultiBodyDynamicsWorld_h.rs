//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyDynamicsWorld.h` (Blender upstream 7d892b4e).
//! Dynamics world hosting rigid, multibody and deformable soft bodies together.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyDynamicsWorld.h";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written-partial: btMultiBodyDynamicsWorld base, island callbacks and broadphase proxy internals replaced by registries; world state, draw flags, implicit/line-search/projection switches, force registry and ray-test types implemented (stepping in the .cpp port)";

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
pub enum DynamicsWorldType{DeformableMultiBody}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodyEntry{pub id:u64,pub collision_filter_group:i32,
 pub collision_filter_mask:i32,pub gravity_factor:Scalar,pub active:bool,
 pub center:Vec3,pub radius:Scalar}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ForceEntry{pub soft_body:u64,pub force_id:u64,pub force_type_code:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RayHit{pub body:u64,pub fraction:Scalar,pub point:Vec3,pub normal:Vec3}

pub const DEFAULT_FILTER:i32=1;
pub const ALL_FILTER:i32=-1;
#[derive(Clone,Debug)]
pub struct DeformableMultiBodyDynamicsWorld{
 pub deformable_body_solver_id:Option<u64>,
 pub constraint_solver_id:Option<u64>,
 pub soft_bodies:Vec<SoftBodyEntry>,
 pub forces:Vec<ForceEntry>,
 pub collision_objects:Vec<u64>,
 pub draw_flags:i32,pub draw_node_tree:bool,pub draw_face_tree:bool,
 pub draw_cluster_tree:bool,
 pub internal_time:Scalar,pub ccd_iterations:usize,
 pub implicit:bool,pub line_search:bool,pub use_projection:bool,
 pub gravity:Vec3,pub solver_callback:Option<u64>}
impl Default for DeformableMultiBodyDynamicsWorld{
 fn default()->Self{Self{deformable_body_solver_id:None,
  constraint_solver_id:None,soft_bodies:Vec::new(),forces:Vec::new(),
  collision_objects:Vec::new(),draw_flags:0,draw_node_tree:false,
  draw_face_tree:false,draw_cluster_tree:false,internal_time:0.0,
  ccd_iterations:1,implicit:true,line_search:true,use_projection:true,
  gravity:Vec3::new(0.0,-9.8,0.0),solver_callback:None}}}
impl DeformableMultiBodyDynamicsWorld{
 pub fn new(constraint_solver_id:Option<u64>,
   deformable_body_solver_id:Option<u64>)->Self{
  Self{constraint_solver_id,deformable_body_solver_id,..Self::default()}}
 pub fn world_type(&self)->DynamicsWorldType{DynamicsWorldType::DeformableMultiBody}
 pub fn set_solver_callback(&mut self,cb:Option<u64>){self.solver_callback=cb;}
 pub fn draw_flags(&self)->i32{self.draw_flags}
 pub fn set_draw_flags(&mut self,f:i32){self.draw_flags=f;}
 pub fn set_implicit(&mut self,implicit:bool){self.implicit=implicit;}
 pub fn set_line_search(&mut self,line_search:bool){self.line_search=line_search;}
 pub fn set_use_projection(&mut self,use_projection:bool){
  self.use_projection=use_projection;}
 pub fn add_soft_body(&mut self,mut body:SoftBodyEntry,
   group:i32,mask:i32){
  body.collision_filter_group=group;body.collision_filter_mask=mask;
  if !self.soft_bodies.iter().any(|b|b.id==body.id){
   self.soft_bodies.push(body);}
  if !self.collision_objects.contains(&body.id){
   self.collision_objects.push(body.id);}}
 pub fn add_soft_body_default(&mut self,body:SoftBodyEntry){
  self.add_soft_body(body,DEFAULT_FILTER,ALL_FILTER);}
 pub fn remove_soft_body(&mut self,id:u64){
  self.soft_bodies.retain(|b|b.id!=id);
  self.forces.retain(|f|f.soft_body!=id);
  self.collision_objects.retain(|c|*c!=id);}
 pub fn remove_collision_object(&mut self,id:u64){
  self.collision_objects.retain(|c|*c!=id);
  if self.soft_bodies.iter().any(|b|b.id==id){self.remove_soft_body(id);}}
 pub fn add_force(&mut self,soft_body:u64,force_id:u64,force_type_code:i32){
  if !self.forces.iter().any(|f|f.soft_body==soft_body&&f.force_id==force_id){
   self.forces.push(ForceEntry{soft_body,force_id,force_type_code});}}
 pub fn remove_force(&mut self,soft_body:u64,force_id:u64){
  self.forces.retain(|f|!(f.soft_body==soft_body&&f.force_id==force_id));}
 pub fn remove_soft_body_force(&mut self,soft_body:u64){
  self.forces.retain(|f|f.soft_body!=soft_body);}
 pub fn forces_for(&self,soft_body:u64)->Vec<ForceEntry>{
  self.forces.iter().copied().filter(|f|f.soft_body==soft_body).collect()}
 pub fn clear_gravity(&mut self){
  self.gravity=Vec3::ZERO;
  for b in &mut self.soft_bodies{b.gravity_factor=0.0;}}
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;}
 /// Bodies whose filter group/mask admit each other.
 pub fn collision_pair_allowed(&self,a:u64,b:u64)->bool{
  let (Some(x),Some(y))=(self.soft_bodies.iter().find(|s|s.id==a),
   self.soft_bodies.iter().find(|s|s.id==b)) else{return false};
  x.collision_filter_group&y.collision_filter_mask!=0
   &&y.collision_filter_group&x.collision_filter_mask!=0}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn entry(id:u64)->SoftBodyEntry{SoftBodyEntry{id,
  collision_filter_group:DEFAULT_FILTER,collision_filter_mask:ALL_FILTER,
  gravity_factor:1.0,active:true,center:Vec3::ZERO,radius:1.0}}
 #[test] fn registry_and_forces(){
  let mut w=DeformableMultiBodyDynamicsWorld::new(Some(1),Some(2));
  w.add_soft_body_default(entry(10));
  w.add_soft_body(entry(11),2,1);
  assert!(w.collision_pair_allowed(10,11));
  w.add_force(10,100,1);w.add_force(10,101,2);w.add_force(10,100,1);
  assert_eq!(w.forces_for(10).len(),2);
  w.remove_force(10,100);assert_eq!(w.forces_for(10).len(),1);
  w.remove_soft_body(10);
  assert_eq!(w.forces_for(10).len(),0);
  assert!(!w.collision_objects.contains(&10));}
 #[test] fn switches_and_gravity(){
  let mut w=DeformableMultiBodyDynamicsWorld::default();
  w.add_soft_body_default(entry(1));
  w.set_implicit(false);w.set_line_search(false);w.set_use_projection(false);
  assert!(!w.implicit&&!w.line_search&&!w.use_projection);
  w.clear_gravity();
  assert_eq!(w.gravity,Vec3::ZERO);
  assert_eq!(w.soft_bodies[0].gravity_factor,0.0);
  assert_eq!(w.world_type(),DynamicsWorldType::DeformableMultiBody);}
}
