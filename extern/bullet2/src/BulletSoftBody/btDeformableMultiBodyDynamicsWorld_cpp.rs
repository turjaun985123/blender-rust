//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyDynamicsWorld.cpp` (Blender upstream 7d892b4e).
//! World stepping: predict, collide, solve deformable+rigid constraints, integrate.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableMultiBodyDynamicsWorld.cpp";
pub const ORIGINAL_LINES: u32 = 814;
pub const STATUS: &str = "written-partial: btMultiBodyDynamicsWorld rigid stepping, broadphase/dispatcher collision detection, island solver callbacks and debug-draw rendering omitted (hooks supplied by caller); substepping, step ordering, activation, repulsion/geometric collision helpers, constraint sort, gravity, force/body management and ray tests implemented";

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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct NodeState{pub x:Vec3,pub v:Vec3,pub inv_mass:Scalar,pub active:bool}
#[derive(Clone,Debug,Default)]
pub struct WorldStepper{
 pub soft_bodies:Vec<SoftBodyEntry>,
 pub forces:Vec<ForceEntry>,
 pub collision_objects:Vec<u64>,
 pub gravity:Vec3,pub internal_time:Scalar,
 pub implicit:bool,pub line_search:bool,pub use_projection:bool,
 pub ccd_iterations:usize,pub draw_flags:i32,
 pub before_callbacks:Vec<u64>,pub after_callbacks:Vec<u64>,
 pub local_time:Scalar}
impl WorldStepper{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-9.8,0.0),implicit:true,
  line_search:true,use_projection:true,ccd_iterations:1,..Self::default()}}
 /// stepSimulation: fixed-substep accumulator, returns substeps run.
 pub fn step_simulation(&mut self,time_step:Scalar,max_sub_steps:usize,
   fixed_time_step:Scalar,
   single_step:&mut dyn FnMut(&mut Self,Scalar))->usize{
  if max_sub_steps==0{
   single_step(self,time_step);
   self.internal_time+=time_step;return 1;}
  self.local_time+=time_step;
  let mut steps=0;
  while self.local_time>=fixed_time_step&&steps<max_sub_steps{
   single_step(self,fixed_time_step);
   self.internal_time+=fixed_time_step;
   self.local_time-=fixed_time_step;steps+=1;}
  if steps==max_sub_steps{self.local_time=0.0;} // drop backlog, as upstream
  steps}
 /// internalSingleStepSimulation ordering (hooks do the heavy lifting):
 /// callbacks, predict, collision detection, constraint setup/sort,
 /// solve, position correction, integrate, activation, callbacks.
 pub fn internal_single_step(&mut self,time_step:Scalar,
   hooks:&mut dyn FnMut(&mut Self,&str,Scalar)){
  for phase in ["before_callbacks","predict","collision_detection",
    "setup_constraints","sort_constraints","solve_constraints",
    "position_correction","integrate_transforms","update_activation",
    "after_callbacks"]{
   hooks(self,phase,time_step);}}
 pub fn predict_unconstraint_motion(&self,nodes:&mut [NodeState],dt:Scalar){
  for n in nodes.iter_mut(){
   if n.active&&n.inv_mass>0.0{n.x+=n.v*dt;}}}
 pub fn apply_rigid_body_gravity(&self,velocities:&mut [Vec3],
   inv_masses:&[Scalar],dt:Scalar){
  for (v,im) in velocities.iter_mut().zip(inv_masses){
   if *im>0.0{*v+=self.gravity*dt;}}}
 pub fn clear_gravity(&mut self){
  self.gravity=Vec3::ZERO;
  for b in &mut self.soft_bodies{b.gravity_factor=0.0;}}
 /// updateActivationState: sleep nodes slower than threshold.
 pub fn update_activation_state(&self,nodes:&mut [NodeState],
   linear_threshold:Scalar)->usize{
  let mut slept=0;
  for n in nodes.iter_mut(){
   let was=n.active;
   n.active=n.v.length2()>linear_threshold*linear_threshold;
   if was&&!n.active{slept+=1;}}
  slept}
 /// integrateTransforms for nodes: x += v*dt (split velocity folded by caller).
 pub fn integrate_transforms(&self,nodes:&mut [NodeState],dt:Scalar){
  for n in nodes.iter_mut(){if n.inv_mass>0.0{n.x+=n.v*dt;}}}
 /// positionCorrection: Baumgarte-style push along stored corrections.
 pub fn position_correction(&self,nodes:&mut [NodeState],
   corrections:&[Vec3],erp:Scalar){
  for (n,c) in nodes.iter_mut().zip(corrections){
   if n.inv_mass>0.0{n.x+=*c*erp;}}}
 /// applyRepulsionForce: short-range node-node repulsion within radius.
 pub fn apply_repulsion_force(&self,nodes:&[NodeState],radius:Scalar,
   strength:Scalar,force:&mut [Vec3]){
  for i in 0..nodes.len(){
   for j in i+1..nodes.len(){
    let d=nodes[i].x-nodes[j].x;let dist=d.length();
    if dist>1e-9&&dist<radius{
     let f=d.normalized()*(strength*(1.0-dist/radius));
     force[i]+=f;force[j]-=f;}}}}
 /// performGeometricCollisions: push nodes out of a ground plane y>=h.
 pub fn perform_geometric_collisions(&self,nodes:&mut [NodeState],
   plane_normal:Vec3,plane_offset:Scalar)->usize{
  let n=plane_normal.normalized();let mut hits=0;
  for node in nodes.iter_mut(){
   let dist=node.x.dot(n)-plane_offset;
   if dist<0.0{
    node.x-=n*dist;hits+=1;
    let vn=node.v.dot(n);
    if vn<0.0{node.v-=n*vn;}}}
  hits}
 /// sortConstraints: stable order by penetration, deepest first.
 pub fn sort_constraints(&self,penetrations:&[Scalar])->Vec<usize>{
  let mut order:Vec<usize>=(0..penetrations.len()).collect();
  order.sort_by(|a,b|penetrations[*b].partial_cmp(&penetrations[*a])
   .unwrap_or(std::cmp::Ordering::Equal));
  order}
 pub fn add_soft_body(&mut self,body:SoftBodyEntry){
  if !self.soft_bodies.iter().any(|b|b.id==body.id){
   self.soft_bodies.push(body);}
  if !self.collision_objects.contains(&body.id){
   self.collision_objects.push(body.id);}}
 pub fn remove_soft_body(&mut self,id:u64){
  self.soft_bodies.retain(|b|b.id!=id);
  self.forces.retain(|f|f.soft_body!=id);
  self.collision_objects.retain(|c|*c!=id);}
 pub fn remove_collision_object(&mut self,id:u64){
  self.collision_objects.retain(|c|*c!=id);
  self.soft_bodies.retain(|b|b.id!=id);
  self.forces.retain(|f|f.soft_body!=id);}
 pub fn add_force(&mut self,soft_body:u64,force_id:u64,code:i32){
  if !self.forces.iter().any(|f|f.soft_body==soft_body&&f.force_id==force_id){
   self.forces.push(ForceEntry{soft_body,force_id,force_type_code:code});}}
 pub fn remove_force(&mut self,soft_body:u64,force_id:u64){
  self.forces.retain(|f|!(f.soft_body==soft_body&&f.force_id==force_id));}
 pub fn remove_soft_body_force(&mut self,soft_body:u64){
  self.forces.retain(|f|f.soft_body!=soft_body);}
 /// rayTest against soft-body bounding spheres (broadphase stand-in);
 /// closest hit wins, fraction in [0,1] along from->to.
 pub fn ray_test(&self,from:Vec3,to:Vec3)->Option<RayHit>{
  let dir=to-from;let len2=dir.length2();
  if len2<=0.0{return None;}
  let mut best:Option<RayHit>=None;
  for b in &self.soft_bodies{
   let oc=from-b.center;
   let tca=-oc.dot(dir)/len2;
   let d2=oc.length2()-tca*tca*len2;
   let r2=b.radius*b.radius;
   if d2>r2{continue;}
   let thc=(r2-d2).sqrt()/len2.sqrt();
   let mut t=tca-thc;
   if t<0.0{t=tca+thc;}
   if !(0.0..=1.0).contains(&t){continue;}
   let point=from+dir*t;
   let hit=RayHit{body:b.id,fraction:t,point,
    normal:(point-b.center).normalized()};
   if best.map(|h|t<h.fraction).unwrap_or(true){best=Some(hit);}}
  best}
 /// debugDrawWorld summary: counts a debug drawer would emit.
 pub fn debug_draw_counts(&self)->(usize,usize){
  (self.soft_bodies.len(),self.collision_objects.len())}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn entry(id:u64,center:Vec3)->SoftBodyEntry{SoftBodyEntry{id,
  collision_filter_group:1,collision_filter_mask:-1,gravity_factor:1.0,
  active:true,center,radius:1.0}}
 #[test] fn substep_accumulator(){
  let mut w=WorldStepper::new();
  let mut count=0;
  let steps=w.step_simulation(1.0/30.0,10,1.0/60.0,
   &mut |_,_|{count+=1;});
  assert_eq!(steps,2);assert_eq!(count,2);
  let steps=w.step_simulation(1.0,2,1.0/60.0,&mut |_,_|{count+=1;});
  assert_eq!(steps,2);assert_eq!(w.local_time,0.0);}
 #[test] fn step_phase_order(){
  let mut w=WorldStepper::new();
  let mut phases=Vec::new();
  w.internal_single_step(0.016,&mut |_,phase,_|{phases.push(phase.to_string());});
  assert_eq!(phases.first().map(|s|s.as_str()),Some("before_callbacks"));
  assert_eq!(phases.last().map(|s|s.as_str()),Some("after_callbacks"));
  assert!(phases.iter().position(|p|p=="solve_constraints").unwrap()
   <phases.iter().position(|p|p=="integrate_transforms").unwrap());}
 #[test] fn plane_collision_and_activation(){
  let w=WorldStepper::new();
  let mut nodes=vec![NodeState{x:Vec3::new(0.0,-0.5,0.0),
   v:Vec3::new(0.0,-1.0,0.0),inv_mass:1.0,active:true}];
  assert_eq!(w.perform_geometric_collisions(
   &mut nodes,Vec3::new(0.0,1.0,0.0),0.0),1);
  assert_eq!(nodes[0].x.y,0.0);assert_eq!(nodes[0].v.y,0.0);
  assert_eq!(w.update_activation_state(&mut nodes,0.1),1);}
 #[test] fn ray_test_closest(){
  let mut w=WorldStepper::new();
  w.add_soft_body(entry(1,Vec3::new(5.0,0.0,0.0)));
  w.add_soft_body(entry(2,Vec3::new(3.0,0.0,0.0)));
  let hit=w.ray_test(Vec3::ZERO,Vec3::new(10.0,0.0,0.0)).unwrap();
  assert_eq!(hit.body,2);
  assert!((hit.fraction-0.2).abs()<1e-9);
  assert!(w.ray_test(Vec3::ZERO,Vec3::new(0.0,10.0,0.0)).is_none());}
 #[test] fn repulsion_and_sort(){
  let w=WorldStepper::new();
  let nodes=vec![
   NodeState{x:Vec3::ZERO,v:Vec3::ZERO,inv_mass:1.0,active:true},
   NodeState{x:Vec3::new(0.5,0.0,0.0),v:Vec3::ZERO,inv_mass:1.0,active:true}];
  let mut force=vec![Vec3::ZERO;2];
  w.apply_repulsion_force(&nodes,1.0,2.0,&mut force);
  assert!(force[0].x<0.0&&force[1].x>0.0);
  assert_eq!(w.sort_constraints(&[0.1,0.5,0.3]),vec![1,2,0]);}
}
