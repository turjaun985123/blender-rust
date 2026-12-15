//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableGravityForce.h` (Blender upstream 7d892b4e).
//! Gravity as a Lagrangian force: per-node mass times gravity, scaled per body.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableGravityForce.h";
pub const ORIGINAL_LINES: u32 = 105;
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

/// Node data the gravity force reads.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GravityNode{pub position:Vec3,pub inv_mass:Scalar,pub body:usize}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GravityBody{pub gravity_factor:Scalar}
#[derive(Clone,Debug)]
pub struct DeformableGravityForce{
 pub gravity:Vec3,
 pub bodies:Vec<GravityBody>,
 pub nodes:Vec<GravityNode>,
}
impl DeformableGravityForce{
 pub fn new(gravity:Vec3)->Self{Self{gravity,bodies:Vec::new(),nodes:Vec::new()}}
 pub fn num_nodes(&self)->usize{self.nodes.len()}
 fn mass(&self,n:&GravityNode)->Scalar{if n.inv_mass==0.0{0.0}else{1.0/n.inv_mass}}
 /// addScaledGravityForce: scale * g * mass * body gravity factor.
 pub fn add_scaled_gravity_force(&self,scale:Scalar,force:&mut [Vec3]){
  for (i,n) in self.nodes.iter().enumerate(){
   if i>=force.len(){break;}
   let factor=self.bodies.get(n.body).map(|b|b.gravity_factor).unwrap_or(1.0);
   force[i]+=self.gravity*(scale*self.mass(n)*factor);}}
 /// Gravity is explicit-only: elastic and damping parts vanish, so all
 /// differentials and the damping diagonal are zero (original no-ops).
 pub fn add_scaled_forces(&self,scale:Scalar,force:&mut [Vec3]){self.add_scaled_gravity_force(scale,force);}
 pub fn add_scaled_explicit_force(&self,scale:Scalar,force:&mut [Vec3]){self.add_scaled_gravity_force(scale,force);}
 pub fn add_scaled_damping_force(&self,_scale:Scalar,_force:&mut [Vec3]){}
 pub fn add_scaled_elastic_force_differential(&self,_scale:Scalar,_dx:&[Vec3],_df:&mut [Vec3]){}
 pub fn add_scaled_damping_force_differential(&self,_scale:Scalar,_dv:&[Vec3],_df:&mut [Vec3]){}
 pub fn build_damping_force_differential_diagonal(&self,_scale:Scalar,_diag:&mut [Vec3]){}
 pub fn force_type_code(&self)->i32{1} // BT_GRAVITY_FORCE
 /// Potential energy: -sum(mass * g . x * factor); dt unused, as upstream.
 pub fn total_energy(&self,_dt:Scalar)->f64{
  self.nodes.iter().map(|n|{
   let factor=self.bodies.get(n.body).map(|b|b.gravity_factor).unwrap_or(1.0);
   -self.mass(n)*self.gravity.dot(n.position)*factor}).sum()}
 /// Acceleration a free node feels (zero for pinned nodes).
 pub fn acceleration(&self,node:usize)->Vec3{
  match self.nodes.get(node){Some(n) if n.inv_mass!=0.0=>
   self.gravity*self.bodies.get(n.body).map(|b|b.gravity_factor).unwrap_or(1.0),
   _=>Vec3::ZERO}}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->DeformableGravityForce{
  let mut f=DeformableGravityForce::new(Vec3::new(0.0,-10.0,0.0));
  f.bodies.push(GravityBody{gravity_factor:1.0});
  f.bodies.push(GravityBody{gravity_factor:0.5});
  f.nodes.push(GravityNode{position:Vec3::new(0.0,2.0,0.0),inv_mass:0.5,body:0});
  f.nodes.push(GravityNode{position:Vec3::ZERO,inv_mass:0.0,body:0});
  f.nodes.push(GravityNode{position:Vec3::ZERO,inv_mass:1.0,body:1});f}
 #[test] fn force_is_mass_times_gravity(){
  let f=fixture();let mut force=vec![Vec3::ZERO;3];
  f.add_scaled_forces(1.0,&mut force);
  assert_eq!(force[0],Vec3::new(0.0,-20.0,0.0)); // mass 2
  assert_eq!(force[1],Vec3::ZERO);               // pinned
  assert_eq!(force[2],Vec3::new(0.0,-5.0,0.0));  // half gravity factor
  assert_eq!(f.total_energy(0.016),40.0);}
 #[test] fn differentials_vanish(){
  let f=fixture();let mut df=vec![Vec3::ZERO;3];
  f.add_scaled_elastic_force_differential(1.0,&[Vec3::new(1.0,0.0,0.0);3],&mut df);
  assert!(df.iter().all(|v|*v==Vec3::ZERO));}
}
