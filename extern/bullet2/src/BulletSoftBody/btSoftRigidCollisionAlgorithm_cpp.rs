//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftRigidCollisionAlgorithm.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftRigidCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written-partial: btSoftBody::defaultCollisionHandler internals omitted; SDF contact generation, manifold caching and conservative-advancement TOI implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BodyKind{Soft,Rigid}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactPoint{pub point:Vec3,pub normal:Vec3,pub depth:f64,pub node:usize}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PersistentManifold{pub body_a:u64,pub body_b:u64,pub points:Vec<ContactPoint>}
impl PersistentManifold{
 pub fn add_point(&mut self,p:ContactPoint){
  // Keep the deepest point per node, mirroring manifold point caching.
  if let Some(old)=self.points.iter_mut().find(|q|q.node==p.node){
   if p.depth>old.depth{*old=p;}return;}
  self.points.push(p);}
 pub fn deepest(&self)->Option<ContactPoint>{
  self.points.iter().copied().max_by(|a,b|a.depth.total_cmp(&b.depth))}}
/// Collision algorithm instance created by the dispatcher's CreateFunc.
#[derive(Clone,Debug)]
pub struct Algorithm{pub soft_body:u64,pub other_body:u64,pub other_kind:BodyKind,
 pub manifold:Option<PersistentManifold>,pub margin:f64}
impl Algorithm{
 pub fn new(soft_body:u64,other_body:u64,other_kind:BodyKind)->Self{
  Self{soft_body,other_body,other_kind,manifold:None,margin:0.0}}
 /// CreateFunc contract: only KIND pairings produce an algorithm.
 pub fn create(a:u64,a_kind:BodyKind,b:u64,b_kind:BodyKind)->Option<Self>{
  match (a_kind,b_kind){
   (BodyKind::Soft,BodyKind::Rigid)=>Some(Self::new(a,b,b_kind)),
   (BodyKind::Rigid,BodyKind::Soft)=>Some(Self::new(b,a,a_kind)),
   _=>None}}
 /// Process node samples against a signed-distance field of the other body.
 /// Negative distance (inside, beyond margin) becomes a contact pushed
 /// into the manifold; returns the number of contacts generated.
 pub fn process_collision<F:Fn(Vec3)->(f64,Vec3)>(
   &mut self,nodes:&[Vec3],sdf:F)->usize{
  let (soft_id,other_id)=(self.soft_body,self.other_body);
  let manifold=self.manifold.get_or_insert_with(||PersistentManifold{
   body_a:soft_id,body_b:other_id,points:Vec::new()});
  let mut made=0;
  for (i,&p) in nodes.iter().enumerate(){
   let (dist,normal)=sdf(p);
   if dist<self.margin{manifold.add_point(ContactPoint{
    point:p-normal*dist,normal,depth:self.margin-dist,node:i});made+=1;}}
  made}
 pub fn all_contact_manifolds(&self)->Vec<&PersistentManifold>{
  self.manifold.iter().collect()}
 /// Earliest time of impact of a moving node against the SDF, by
 /// conservative advancement; 1.0 when no impact within the step.
 pub fn calculate_time_of_impact<F:Fn(Vec3)->(f64,Vec3)>(
   &self,from:Vec3,velocity:Vec3,dt:f64,sdf:F)->f64{
  let speed=velocity.length();if speed<1e-12||dt<=0.0{return 1.0;}
  let mut t=0.0;
  for _ in 0..32{
   let (dist,_)=sdf(from+velocity*(t*dt));
   if dist<=self.margin{return t;}
   t+=dist/(speed*dt);
   if t>=1.0{return 1.0;}}
  1.0}
}
#[cfg(test)] mod tests{use super::*;
 fn sphere(c:Vec3,r:f64)->impl Fn(Vec3)->(f64,Vec3){
  move|p|{let d=p-c;(d.length()-r,d.normalized())}}
 #[test] fn create_pairing(){assert!(Algorithm::create(1,BodyKind::Soft,2,BodyKind::Rigid).is_some());
  assert!(Algorithm::create(1,BodyKind::Rigid,2,BodyKind::Rigid).is_none());}
 #[test] fn contacts_and_toi(){let mut a=Algorithm::create(1,BodyKind::Soft,2,BodyKind::Rigid).unwrap();
  let sdf=sphere(Vec3::ZERO,1.0);
  assert_eq!(a.process_collision(&[Vec3::new(0.5,0.0,0.0),Vec3::new(2.0,0.0,0.0)],&sdf),1);
  assert_eq!(a.all_contact_manifolds()[0].points.len(),1);
  let toi=a.calculate_time_of_impact(Vec3::new(3.0,0.0,0.0),Vec3::new(-4.0,0.0,0.0),1.0,&sdf);
  assert!((toi-0.5).abs()<0.01,"toi {toi}");}}
