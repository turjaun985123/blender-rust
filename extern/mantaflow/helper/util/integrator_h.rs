//! Euler/RK2/RK4 point-set integration
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/integrator.h` (79 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/integrator.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written";

pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Real,pub y:Real,pub z:Real}
impl Vec3{
 pub fn new(x:Real,y:Real,z:Real)->Self{Self{x,y,z}}
 pub fn splat(v:Real)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Real{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm_square(self)->Real{self.dot(self)}
 pub fn norm(self)->Real{self.norm_square().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n==0.0{Self::default()}else{self*(1.0/n)}}
 pub fn is_valid(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
 pub fn get(&self,i:usize)->Real{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Real> for Vec3{type Output=Self;fn mul(self,s:Real)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Real> for Vec3{type Output=Self;fn div(self,s:Real)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Vec3i{pub x:i32,pub y:i32,pub z:i32}
impl Vec3i{pub fn new(x:i32,y:i32,z:i32)->Self{Self{x,y,z}}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum IntegrationMode{IntEuler=0,IntRK2=1,IntRK4=2}
impl IntegrationMode{pub fn from_int(v:i32)->Result<Self,String>{match v{0=>Ok(Self::IntEuler),1=>Ok(Self::IntRK2),2=>Ok(Self::IntRK4),_=>Err("unknown integration type".into())}}}
/// `velocity` is re-evaluated after each stage position update, mirroring VelKernel::run().
pub fn integrate_point_set<F:FnMut(&[Vec3])->Vec<Vec3>>(pos:&mut Vec<Vec3>,mode:IntegrationMode,mut velocity:F){
 let x0=pos.clone();let u=velocity(pos);
 match mode{
  IntegrationMode::IntEuler=>{for i in 0..pos.len(){pos[i]=x0[i]+u[i];}}
  IntegrationMode::IntRK2=>{for i in 0..pos.len(){pos[i]=x0[i]+u[i]*0.5;}let u2=velocity(pos);for i in 0..pos.len(){pos[i]=x0[i]+u2[i];}}
  IntegrationMode::IntRK4=>{
   for i in 0..pos.len(){pos[i]=x0[i]+u[i]*0.5;}let u2=velocity(pos);
   for i in 0..pos.len(){pos[i]=x0[i]+u2[i]*0.5;}let u3=velocity(pos);
   for i in 0..pos.len(){pos[i]=x0[i]+u3[i];}let u4=velocity(pos);
   for i in 0..pos.len(){pos[i]=x0[i]+(u[i]+u2[i]*2.0+u3[i]*2.0+u4[i])*(1.0/6.0);}}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn rk(){let mut p=vec![Vec3::default()];integrate_point_set(&mut p,IntegrationMode::IntRK4,|x|vec![Vec3::new(1.,x[0].x,0.)]);assert!(p[0].x>0.99);}}
