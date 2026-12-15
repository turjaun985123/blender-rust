//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyDynamicsWorld.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyDynamicsWorld.cpp";
pub const ORIGINAL_LINES: u32 = 876;
pub const STATUS: &str = "written-partial: Featherstone ABA dynamics, collision dispatch and analytics omitted; predict/integrate, island assignment, activation, constraint bookkeeping and step pipeline implemented";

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

/// Rigid body record stepped alongside multi-bodies.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidRecord{pub id:u64,pub pos:Vec3,pub vel:Vec3,pub inv_mass:Scalar,
 pub island:i32,pub active:bool,pub sleep_timer:Scalar}
/// Contact/constraint link between two island participants (ids encode
/// rigid bodies directly and multi-bodies with the high bit set).
pub fn multi_body_key(id:u64)->u64{id|(1u64<<63)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IslandLink{pub a:u64,pub b:u64}
/// The world step pipeline, in the original order:
/// predictUnconstraintMotion -> collision (hook) -> buildIslands ->
/// solveConstraints (hook) -> integrateTransforms -> updateActivationState.
pub struct WorldStepper{
 pub gravity:Vec3,pub rigids:Vec<RigidRecord>,pub multi_bodies:Vec<MultiBodyState>,
 pub links:Vec<IslandLink>,pub local_time:Scalar}
impl WorldStepper{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),rigids:Vec::new(),
  multi_bodies:Vec::new(),links:Vec::new(),local_time:0.0}}
 /// predictUnconstraintMotion / predictMultiBodyTransforms.
 pub fn predict_unconstraint_motion(&mut self,dt:Scalar){
  for r in&mut self.rigids{
   if r.inv_mass>0.0&&r.active{r.vel+=self.gravity*dt;}}
  for mb in&mut self.multi_bodies{
   if !mb.fixed_base&&mb.active{mb.base_lin_vel+=self.gravity*dt;}
   mb.forward_kinematics();}}
 /// buildIslands / calculateSimulationIslands: union-find over rigids and
 /// multi-bodies joined by contact/constraint links; static rigids and
 /// fixed-base multi-bodies do not merge islands.
 pub fn build_islands(&mut self)->usize{
  let mut keys:Vec<u64>=self.rigids.iter().map(|r|r.id).collect();
  keys.extend(self.multi_bodies.iter().map(|m|multi_body_key(m.id)));
  let n=keys.len();let mut parent:Vec<usize>=(0..n).collect();
  fn find(p:&mut [usize],mut x:usize)->usize{
   while p[x]!=x{p[x]=p[p[x]];x=p[x];}x}
  let movable=|k:u64,rigids:&[RigidRecord],mbs:&[MultiBodyState]|->bool{
   if k>>63==1{mbs.iter().find(|m|m.id==k&!(1u64<<63)).map(|m|!m.fixed_base).unwrap_or(false)}
   else{rigids.iter().find(|r|r.id==k).map(|r|r.inv_mass>0.0).unwrap_or(false)}};
  for link in self.links.clone(){
   if let(Some(a),Some(b))=(keys.iter().position(|k|*k==link.a),
                            keys.iter().position(|k|*k==link.b)){
    if movable(link.a,&self.rigids,&self.multi_bodies)
       &&movable(link.b,&self.rigids,&self.multi_bodies){
     let (ra,rb)=(find(&mut parent,a),find(&mut parent,b));
     if ra!=rb{parent[rb]=ra;}}}}
  let mut roots:Vec<usize>=Vec::new();
  for i in 0..n{let root=find(&mut parent,i);
   let island=match roots.iter().position(|r|*r==root){
    Some(p)=>p as i32,None=>{roots.push(root);(roots.len()-1) as i32}};
   if i<self.rigids.len(){self.rigids[i].island=island;}
   else{self.multi_bodies[i-self.rigids.len()].island=island;}}
  roots.len()}
 /// integrateTransforms / integrateMultiBodyTransforms.
 pub fn integrate_transforms(&mut self,dt:Scalar){
  for r in&mut self.rigids{if r.inv_mass>0.0{r.pos+=r.vel*dt;}}
  for mb in&mut self.multi_bodies{
   if !mb.fixed_base{
    mb.base_pos+=mb.base_lin_vel*dt;
    mb.base_quat=mb.base_quat.integrate(mb.base_ang_vel,dt);}
   for i in 0..mb.joint_pos.len(){mb.joint_pos[i]+=mb.joint_vel[i]*dt;}
   mb.forward_kinematics();}}
 /// updateActivationState: sleep slow rigids after a deactivation delay.
 pub fn update_activation_state(&mut self,dt:Scalar){
  for r in&mut self.rigids{
   if r.inv_mass==0.0{continue;}
   if r.vel.length2()<0.64{r.sleep_timer+=dt;
    if r.sleep_timer>2.0{r.active=false;}}
   else{r.sleep_timer=0.0;r.active=true;}}}
 pub fn solve_external_forces(&mut self,dt:Scalar){
  // Gravity is applied in predict; joint torques integrate joint velocities
  // with unit joint inertia (full ABA is the omitted Featherstone core).
  for mb in&mut self.multi_bodies{
   for i in 0..mb.joint_vel.len(){mb.joint_vel[i]+=mb.applied_joint_torque[i]*dt;}}}
 pub fn clear_forces(&mut self){
  for mb in&mut self.multi_bodies{mb.clear_forces();}}
 /// One internal step; `collide_and_solve` receives the island count and runs
 /// between island building and integration, as solveConstraints does.
 pub fn internal_step(&mut self,dt:Scalar,
   collide_and_solve:&mut dyn FnMut(&mut Self,usize)){
  self.local_time+=dt;
  self.predict_unconstraint_motion(dt);
  let islands=self.build_islands();
  collide_and_solve(self,islands);
  self.solve_external_forces(dt);
  self.integrate_transforms(dt);
  self.update_activation_state(dt);
  self.clear_forces();}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn step_and_islands(){let mut w=WorldStepper::new();
  w.rigids.push(RigidRecord{id:1,pos:Vec3::ZERO,vel:Vec3::ZERO,inv_mass:1.0,
   island:-1,active:true,sleep_timer:0.0});
  let mut mb=MultiBodyState::new(2,1.0,false);
  mb.add_link(-1,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0));
  w.multi_bodies.push(mb);
  w.links.push(IslandLink{a:1,b:multi_body_key(2)});
  let mut seen=0usize;
  w.internal_step(0.1,&mut|_,n|seen=n);
  assert_eq!(seen,1);
  assert_eq!(w.rigids[0].island,w.multi_bodies[0].island);
  assert!((w.rigids[0].vel.y+1.0).abs()<1e-9);
  assert!(w.multi_bodies[0].base_pos.y<0.0);}
 #[test] fn fixed_base_does_not_merge(){let mut w=WorldStepper::new();
  w.rigids.push(RigidRecord{id:1,pos:Vec3::ZERO,vel:Vec3::ZERO,inv_mass:1.0,
   island:-1,active:true,sleep_timer:0.0});
  w.multi_bodies.push(MultiBodyState::new(2,0.0,true));
  w.links.push(IslandLink{a:1,b:multi_body_key(2)});
  assert_eq!(w.build_islands(),2);}}
