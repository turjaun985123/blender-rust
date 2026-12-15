//! SimpleImage 2D image
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/simpleimage.h` (205 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/simpleimage.h";
pub const ORIGINAL_LINES: u32 = 205;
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

#[derive(Clone,Debug,Default)]
pub struct SimpleImage{pub size:Vec3i,pub data:Vec<Vec3>,pub abort_on_error:bool}
impl SimpleImage{
 pub fn new()->Self{Self{size:Vec3i::new(-1,-1,0),data:vec![],abort_on_error:true}}
 pub fn init(&mut self,x:i32,y:i32){self.size=Vec3i::new(x,y,0);self.data=vec![Vec3::default();(x.max(0)*y.max(0))as usize];}
 pub fn reset(&mut self,val:Real){for p in &mut self.data{*p=Vec3::splat(val);}}
 pub fn check_index(&self,x:i32,y:i32)->bool{x>=0&&y>=0&&x<self.size.x&&y<self.size.y}
 pub fn get(&self,x:i32,y:i32)->Vec3{if self.check_index(x,y){self.data[(y*self.size.x+x)as usize]}else{Vec3::default()}}
 pub fn set(&mut self,x:i32,y:i32,v:Vec3){if self.check_index(x,y){let i=(y*self.size.x+x)as usize;self.data[i]=v;}}
 pub fn get_map(&self,x:i32,y:i32,z:i32,axis:i32)->Vec3{let(i,j)=match axis{0=>(y,z),1=>(x,z),_=>(x,y)};self.get(i,j)}
 pub fn add(&mut self,f:Vec3){for p in &mut self.data{*p=*p+f;}}
 pub fn multiply(&mut self,f:Real){for p in &mut self.data{*p=*p*f;}}
 pub fn map_range(&mut self,f:Real){for p in &mut self.data{*p=Vec3::new((p.x/f).clamp(0.,1.),(p.y/f).clamp(0.,1.),(p.z/f).clamp(0.,1.));}}
 pub fn to_string(&self)->String{let mut s=String::new();for j in 0..self.size.y{for i in 0..self.size.x{let p=self.get(i,j);s.push_str(&format!("({},{},{}) ",p.x,p.y,p.z));}s.push('\n');}s}
}
#[cfg(test)]mod tests{use super::*;#[test]fn img(){let mut i=SimpleImage::new();i.init(2,2);i.set(1,1,Vec3::splat(2.));i.multiply(0.5);assert_eq!(i.get(1,1).x,1.);}}
