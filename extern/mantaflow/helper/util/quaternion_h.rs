//! Quaternion
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/quaternion.h` (103 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/quaternion.h";
pub const ORIGINAL_LINES: u32 = 103;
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

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Quaternion{pub x:Real,pub y:Real,pub z:Real,pub w:Real}
impl Quaternion{
 pub fn new(x:Real,y:Real,z:Real,w:Real)->Self{Self{x,y,z,w}}
 pub fn from_imag_real(i:Vec3,r:Real)->Self{Self::new(i.x,i.y,i.z,r)}
 pub fn identity()->Self{Self::new(0.,0.,0.,1.)}
 pub fn inverse(self)->Self{let mag=1.0/(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w);Self::new(-self.x*mag,-self.y*mag,-self.z*mag,self.w*mag)}
 pub fn imag(self)->Vec3{Vec3::new(self.x,self.y,self.z)}
 pub fn norm(self)->Real{(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt()}
 pub fn normalized(self)->Self{self*(1.0/self.norm())}
 pub fn rotate(self,v:Vec3)->Vec3{(self*Quaternion::from_imag_real(v,0.0)*self.inverse()).imag()}
}
impl std::ops::Mul for Quaternion{type Output=Self;fn mul(self,q:Self)->Self{Self::new(q.w*self.x+q.x*self.w+q.y*self.z-q.z*self.y,q.w*self.y+q.y*self.w+q.z*self.x-q.x*self.z,q.w*self.z+q.z*self.w+q.x*self.y-q.y*self.x,q.w*self.w-q.x*self.x-q.y*self.y-q.z*self.z)}}
impl std::ops::Mul<Real> for Quaternion{type Output=Self;fn mul(self,a:Real)->Self{Self::new(self.x*a,self.y*a,self.z*a,self.w*a)}}
#[cfg(test)]mod tests{use super::*;#[test]fn q(){let s=(std::f32::consts::FRAC_PI_4).sin();let q=Quaternion::new(0.,0.,s,s);let v=q.rotate(Vec3::new(1.,0.,0.));assert!(v.y>0.99);}}
