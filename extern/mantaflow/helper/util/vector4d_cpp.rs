//! Vector4D isValid/toString specializations
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/vector4d.cpp` (50 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/vector4d.cpp";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vector4D{pub x:Real,pub y:Real,pub z:Real,pub t:Real}
pub type Vec4=Vector4D;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Vec4i{pub x:i32,pub y:i32,pub z:i32,pub t:i32}
impl Vector4D{
 pub fn new(x:Real,y:Real,z:Real,t:Real)->Self{Self{x,y,z,t}}
 pub fn splat(v:Real)->Self{Self::new(v,v,v,v)}
 pub fn dot(self,o:Self)->Real{self.x*o.x+self.y*o.y+self.z*o.z+self.t*o.t}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x,0.0)}
 pub fn norm_square(self)->Real{self.dot(self)} pub fn norm(self)->Real{self.norm_square().sqrt()}
 pub fn get_normalized(self)->Self{let n=self.norm();if n==0.0{Self::default()}else{self*(1.0/n)}}
 pub fn normalize(&mut self)->Real{let n=self.norm();if n!=0.0{*self=*self*(1.0/n);}n}
 pub fn is_valid(self)->bool{[self.x,self.y,self.z,self.t].iter().all(|v|v.is_finite())}
 pub fn to_string(&self)->String{format!("({},{},{},{})",self.x,self.y,self.z,self.t)}
 pub fn get(&self,i:usize)->Real{match i{0=>self.x,1=>self.y,2=>self.z,_=>self.t}}
}
impl std::ops::Add for Vector4D{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z,self.t+o.t)}}
impl std::ops::Sub for Vector4D{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z,self.t-o.t)}}
impl std::ops::Mul for Vector4D{type Output=Self;fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z,self.t*o.t)}}
impl std::ops::Mul<Real> for Vector4D{type Output=Self;fn mul(self,s:Real)->Self{Self::new(self.x*s,self.y*s,self.z*s,self.t*s)}}
impl std::ops::Div<Real> for Vector4D{type Output=Self;fn div(self,s:Real)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vector4D{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
pub fn dot(a:Vector4D,b:Vector4D)->Real{a.dot(b)} pub fn cross(a:Vector4D,b:Vector4D)->Vector4D{a.cross(b)}
pub fn norm(v:Vector4D)->Real{v.norm()} pub fn norm_square(v:Vector4D)->Real{v.norm_square()}
pub fn to_vec4(v:Real)->Vec4{Vec4::splat(v)} pub fn to_vec4i(v:i32)->Vec4i{Vec4i{x:v,y:v,z:v,t:v}}
pub fn clamp_vec4(a:Vec4,b:Vec4,c:Vec4)->Vec4{Vec4::new(a.x.clamp(b.x,c.x),a.y.clamp(b.y,c.y),a.z.clamp(b.z,c.z),a.t.clamp(b.t,c.t))}
pub fn safe_divide_vec4(a:Vec4,b:Vec4)->Vec4{let d=|x:Real,y:Real|if y==0.0{0.0}else{x/y};Vec4::new(d(a.x,b.x),d(a.y,b.y),d(a.z,b.z),d(a.t,b.t))}
pub fn nmod_vec4(a:Vec4,b:Vec4)->Vec4{let m=|x:Real,y:Real|if y==0.0{x}else{x-y*(x/y).floor()};Vec4::new(m(a.x,b.x),m(a.y,b.y),m(a.z,b.z),m(a.t,b.t))}

pub fn is_valid(v:Vector4D)->bool{v.is_valid()}
pub fn to_string(v:&Vector4D)->String{v.to_string()}
pub fn to_string_i(v:&Vec4i)->String{format!("({},{},{},{})",v.x,v.y,v.z,v.t)}
#[cfg(test)]mod tests{use super::*;#[test]fn s(){assert!(is_valid(Vec4::splat(1.)));assert_eq!(to_string_i(&to_vec4i(2)),"(2,2,2,2)");}}
