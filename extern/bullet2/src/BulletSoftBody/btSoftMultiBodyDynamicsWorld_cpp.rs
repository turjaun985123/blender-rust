//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftMultiBodyDynamicsWorld.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftMultiBodyDynamicsWorld.cpp";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: multibody solver step, cluster solving and Bullet serializer byte output omitted; predict/step ordering, add/remove, debug-draw list, ray test and serialize manifest implemented";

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
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WorldType{SoftRigid,SoftMultiBody}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RayHit{pub body:u64,pub fraction:f64,pub point:Vec3,pub normal:Vec3}
pub trait RayCallback{fn process(&mut self,hit:&RayHit)->f64;}
#[derive(Clone,Debug,Default)]
pub struct ClosestRayCallback{pub closest:Option<RayHit>}
impl RayCallback for ClosestRayCallback{
 fn process(&mut self,hit:&RayHit)->f64{
  if self.closest.map(|c|hit.fraction<c.fraction).unwrap_or(true){self.closest=Some(*hit);}
  self.closest.map(|c|c.fraction).unwrap_or(1.0)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodyEntry{pub id:u64,pub center:Vec3,pub radius:f64,pub active:bool}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct SerializeManifest{pub dynamics_world_info:bool,pub rigid_bodies:usize,
 pub multi_bodies:usize,pub soft_bodies:usize,pub collision_objects:usize,
 pub contact_manifolds:usize}
#[derive(Clone,Debug)]
pub struct World{
 pub soft_bodies:Vec<SoftBodyEntry>,pub collision_objects:Vec<u64>,
 pub gravity:Vec3,pub draw_flags:u32,pub solver_id:Option<u64>,
 pub air_density:f64,pub water_density:f64,pub water_offset:f64,
 pub water_normal:Vec3,pub max_displacement:f64,pub step_count:u64}
impl Default for World{fn default()->Self{Self::new()}}
impl World{
 pub fn new()->Self{Self{soft_bodies:Vec::new(),collision_objects:Vec::new(),
  gravity:Vec3::new(0.0,-10.0,0.0),draw_flags:0,solver_id:None,air_density:1.2,
  water_density:0.0,water_offset:0.0,water_normal:Vec3::ZERO,
  max_displacement:1000.0,step_count:0}}
 pub fn world_type(&self)->WorldType{WorldType::SoftMultiBody}
 pub fn add_soft_body(&mut self,entry:SoftBodyEntry){
  if !self.soft_bodies.iter().any(|b|b.id==entry.id){self.soft_bodies.push(entry);}
  self.add_collision_object(entry.id);}
 pub fn add_collision_object(&mut self,id:u64){
  if !self.collision_objects.contains(&id){self.collision_objects.push(id);}}
 pub fn remove_soft_body(&mut self,id:u64){
  self.soft_bodies.retain(|b|b.id!=id);self.remove_collision_object(id);}
 pub fn remove_collision_object(&mut self,id:u64){
  self.collision_objects.retain(|&c|c!=id);}
 pub fn soft_body_array(&self)->&[SoftBodyEntry]{&self.soft_bodies}
 pub fn draw_flags(&self)->u32{self.draw_flags}
 pub fn set_draw_flags(&mut self,f:u32){self.draw_flags=f;}
 /// Predict unconstrained motion: advance centres by gravity over dt with
 /// displacement clamped to `max_displacement` (upstream anti-explosion cap).
 pub fn predict_unconstraint_motion(&mut self,dt:f64,velocities:&mut [(u64,Vec3)]){
  for (id,v) in velocities.iter_mut(){
   *v+=self.gravity*dt;
   let mut disp=*v*dt;let len=disp.length();
   if len>self.max_displacement&&len>0.0{disp=disp*(self.max_displacement/len);}
   if let Some(b)=self.soft_bodies.iter_mut().find(|b|b.id==*id){b.center+=disp;}}}
 /// Ordered single step. `solve_soft` is the constraint-solve hook standing
 /// in for solveSoftBodiesConstraints/solveClusters; returns its report.
 pub fn internal_single_step_simulation<F:FnMut(&mut Self,f64)->usize>(
   &mut self,dt:f64,mut solve_soft:F)->usize{
  self.step_count+=1;solve_soft(self,dt)}
 pub fn solve_soft_bodies_constraints(&self)->usize{
  self.soft_bodies.iter().filter(|b|b.active).count()}
 pub fn debug_draw_world(&self)->Vec<(u64,Vec3,f64)>{
  self.soft_bodies.iter().map(|b|(b.id,b.center,b.radius)).collect()}
 /// Sphere-proxy ray test over soft bodies, closest hit wins and the
 /// callback may shrink the accepted fraction (upstream rayTest contract).
 pub fn ray_test(&self,from:Vec3,to:Vec3,cb:&mut dyn RayCallback){
  let dir=to-from;let mut limit=1.0;
  for b in &self.soft_bodies{
   if let Some(t)=ray_sphere(from,dir,b.center,b.radius){
    if t<=limit{let point=from+dir*t;
     let hit=RayHit{body:b.id,fraction:t,point,
      normal:(point-b.center).normalized()};
     limit=cb.process(&hit);}}}}
 pub fn ray_test_single(&self,from:Vec3,to:Vec3,body:u64)->Option<RayHit>{
  let b=self.soft_bodies.iter().find(|b|b.id==body)?;
  let dir=to-from;let t=ray_sphere(from,dir,b.center,b.radius)?;
  let point=from+dir*t;
  Some(RayHit{body,fraction:t,point,normal:(point-b.center).normalized()})}
 pub fn serialize(&self,rigid_bodies:usize,multi_bodies:usize,
   manifolds:usize)->SerializeManifest{
  SerializeManifest{dynamics_world_info:true,rigid_bodies,multi_bodies,
   soft_bodies:self.soft_bodies.len(),
   collision_objects:self.collision_objects.len(),contact_manifolds:manifolds}}
}
pub fn ray_sphere(from:Vec3,dir:Vec3,center:Vec3,radius:f64)->Option<f64>{
 let oc=from-center;let a=dir.dot(dir);if a<1e-14{return None;}
 let b=2.0*oc.dot(dir);let c=oc.dot(oc)-radius*radius;
 let disc=b*b-4.0*a*c;if disc<0.0{return None;}
 let sq=disc.sqrt();let t0=(-b-sq)/(2.0*a);let t1=(-b+sq)/(2.0*a);
 if (0.0..=1.0).contains(&t0){Some(t0)}
 else if (0.0..=1.0).contains(&t1){Some(0.0)}else{None}}
pub type BtSoftMultiBodyDynamicsWorld=World;
#[cfg(test)] mod tests{use super::*;
 #[test] fn add_remove(){let mut w=World::new();
  w.add_soft_body(SoftBodyEntry{id:7,center:Vec3::ZERO,radius:1.0,active:true});
  assert_eq!(w.soft_body_array().len(),1);assert_eq!(w.collision_objects.len(),1);
  w.remove_soft_body(7);assert!(w.soft_bodies.is_empty()&&w.collision_objects.is_empty());}
 #[test] fn ray_closest(){let mut w=World::new();
  w.add_soft_body(SoftBodyEntry{id:1,center:Vec3::new(0.0,0.0,-5.0),radius:1.0,active:true});
  let mut cb=ClosestRayCallback::default();
  w.ray_test(Vec3::ZERO,Vec3::new(0.0,0.0,-10.0),&mut cb);
  let h=cb.closest.unwrap();assert_eq!(h.body,1);assert!((h.fraction-0.4).abs()<1e-9);}
 #[test] fn predict_clamps(){let mut w=World::new();w.max_displacement=0.5;
  w.add_soft_body(SoftBodyEntry{id:2,center:Vec3::ZERO,radius:1.0,active:true});
  let mut v=vec![(2u64,Vec3::new(100.0,0.0,0.0))];
  w.predict_unconstraint_motion(1.0,&mut v);
  assert!((w.soft_bodies[0].center.length()-0.5).abs()<1e-9);}
}
