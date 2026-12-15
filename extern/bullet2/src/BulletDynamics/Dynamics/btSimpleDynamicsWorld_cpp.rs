//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btSimpleDynamicsWorld.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btSimpleDynamicsWorld.cpp";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written-partial: collision dispatch/broadphase pair handling and debug draw omitted; stepping order (predict, collide hook, integrate, actions, motion-state sync) implemented";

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
pub struct Body{pub id:u64,pub pos:Vec3,pub vel:Vec3,pub force:Vec3,pub inv_mass:Scalar,
 pub gravity:Vec3,pub active:bool,pub kinematic:bool,pub island:i32}
impl Body{pub fn new(id:u64,pos:Vec3,mass:Scalar)->Self{Self{id,pos,vel:Vec3::ZERO,
 force:Vec3::ZERO,inv_mass:if mass>0.0{1.0/mass}else{0.0},gravity:Vec3::ZERO,
 active:true,kinematic:false,island:-1}}
 pub fn is_static(&self)->bool{self.inv_mass==0.0}}

/// btSimpleDynamicsWorld implementation: predict unconstrained motion,
/// (collision detection is the caller's hook), integrate transforms,
/// update actions, synchronize motion states.
pub struct SimpleWorld{
 pub gravity:Vec3,pub bodies:Vec<Body>,pub action_ids:Vec<u64>,
 pub solver_id:Option<u64>,pub synchronized:Vec<(u64,Vec3)>}
impl Default for SimpleWorld{fn default()->Self{Self::new()}}
impl SimpleWorld{
 pub fn new()->Self{Self{gravity:Vec3::new(0.0,-10.0,0.0),bodies:Vec::new(),
  action_ids:Vec::new(),solver_id:None,synchronized:Vec::new()}}
 pub fn set_gravity(&mut self,g:Vec3){self.gravity=g;
  for b in&mut self.bodies{b.gravity=g;}}
 pub fn gravity(&self)->Vec3{self.gravity}
 pub fn add_rigid_body(&mut self,mut b:Body){b.gravity=self.gravity;
  if !self.bodies.iter().any(|x|x.id==b.id){self.bodies.push(b);}}
 pub fn remove_rigid_body(&mut self,id:u64){self.bodies.retain(|b|b.id!=id);}
 pub fn remove_collision_object(&mut self,id:u64){self.remove_rigid_body(id);}
 pub fn add_action(&mut self,id:u64){if !self.action_ids.contains(&id){self.action_ids.push(id);}}
 pub fn remove_action(&mut self,id:u64){self.action_ids.retain(|a|*a!=id);}
 pub fn set_constraint_solver(&mut self,id:Option<u64>){self.solver_id=id;}
 pub fn clear_forces(&mut self){for b in&mut self.bodies{b.force=Vec3::ZERO;}}
 /// predictUnconstraintMotion: apply gravity+forces to velocities.
 pub fn predict_unconstraint_motion(&mut self,dt:Scalar){
  for b in&mut self.bodies{
   if b.is_static()||b.kinematic||!b.active{continue;}
   b.vel+=(b.gravity+b.force*b.inv_mass)*dt;}}
 /// integrateTransforms: advance positions by velocity.
 pub fn integrate_transforms(&mut self,dt:Scalar){
  for b in&mut self.bodies{
   if b.is_static()||b.kinematic{continue;}
   b.pos+=b.vel*dt;}}
 /// updateAabbs placeholder: returns (min,max) over body positions.
 pub fn update_aabbs(&self)->Option<(Vec3,Vec3)>{
  let mut it=self.bodies.iter();let first=it.next()?;
  let (mut lo,mut hi)=(first.pos,first.pos);
  for b in it{lo=Vec3::new(lo.x.min(b.pos.x),lo.y.min(b.pos.y),lo.z.min(b.pos.z));
   hi=Vec3::new(hi.x.max(b.pos.x),hi.y.max(b.pos.y),hi.z.max(b.pos.z));}
  Some((lo,hi))}
 pub fn synchronize_motion_states(&mut self){
  self.synchronized=self.bodies.iter().map(|b|(b.id,b.pos)).collect();}
 /// stepSimulation: one fixed step; `collide` runs between predict and
 /// integrate (the original performs collision detection there), `actions`
 /// receives each action id after integration.
 pub fn step_simulation(&mut self,dt:Scalar,collide:&mut dyn FnMut(&mut Vec<Body>),
   actions:&mut dyn FnMut(u64,Scalar))->i32{
  self.predict_unconstraint_motion(dt);
  collide(&mut self.bodies);
  self.integrate_transforms(dt);
  for id in self.action_ids.clone(){actions(id,dt);}
  self.synchronize_motion_states();
  self.clear_forces();
  1}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn step_falls(){let mut w=SimpleWorld::new();
  w.add_rigid_body(Body::new(1,Vec3::ZERO,1.0));
  let n=w.step_simulation(0.1,&mut|_|{},&mut|_,_|{});
  assert_eq!(n,1);assert!((w.bodies[0].vel.y+1.0).abs()<1e-9);
  assert!((w.bodies[0].pos.y+0.1).abs()<1e-9);
  assert_eq!(w.synchronized.len(),1);}
 #[test] fn static_ignores_gravity(){let mut w=SimpleWorld::new();
  w.add_rigid_body(Body::new(1,Vec3::ZERO,0.0));
  w.step_simulation(1.0,&mut|_|{},&mut|_,_|{});
  assert_eq!(w.bodies[0].pos,Vec3::ZERO);}}
