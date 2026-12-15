//! Rust equivalent of upstream `intern/cycles/util/math_quaternion.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_quaternion.h";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,Mul,Neg,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Quaternion{pub w:f32,pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn make_quaternion(w:f32,x:f32,y:f32,z:f32)->Quaternion{Quaternion{w,x,y,z}}
pub fn identity_quaternion()->Quaternion{make_quaternion(1.0,0.0,0.0,0.0)}
impl Neg for Quaternion{type Output=Self;fn neg(self)->Self{
 make_quaternion(-self.w,-self.x,-self.y,-self.z)}}
impl Mul<f32> for Quaternion{type Output=Self;fn mul(self,a:f32)->Self{
 make_quaternion(self.w*a,self.x*a,self.y*a,self.z*a)}}
impl Mul<Quaternion> for f32{type Output=Quaternion;
 fn mul(self,q:Quaternion)->Quaternion{q*self}}
impl Add for Quaternion{type Output=Self;fn add(self,o:Self)->Self{
 make_quaternion(self.w+o.w,self.x+o.x,self.y+o.y,self.z+o.z)}}
impl Sub for Quaternion{type Output=Self;fn sub(self,o:Self)->Self{
 make_quaternion(self.w-o.w,self.x-o.x,self.y-o.y,self.z-o.z)}}
impl AddAssign for Quaternion{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Quaternion{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn dot(a:Quaternion,b:Quaternion)->f32{
 a.w*b.w+a.x*b.x+a.y*b.y+a.z*b.z}
pub fn normalized(q:Quaternion)->Quaternion{let l=dot(q,q).sqrt();
 if l!=0.0{q*(1.0/l)}else{identity_quaternion()}}
pub fn lerp(q1:Quaternion,q2:Quaternion,t:f32)->Quaternion{
 let q2=if dot(q1,q2)>=0.0{q2}else{-q2};
 normalized(q1*(1.0-t)+q2*t)}
pub fn make_zero()->Quaternion{make_quaternion(0.0,0.0,0.0,0.0)}
pub fn make_float3(q:Quaternion)->Float3{Float3{x:q.w,y:q.x,z:q.y}}
pub fn make_float4(q:Quaternion)->Float4{Float4{x:q.w,y:q.x,z:q.y,w:q.z}}
pub fn mix(a:Quaternion,b:Quaternion,t:f32)->Quaternion{a+(b-a)*t}
pub fn copy_v4_qt(val:Quaternion)->[f32;4]{[val.w,val.x,val.y,val.z]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn lerp_identity(){let q=identity_quaternion();
  assert_eq!(lerp(q,q,0.5),q);assert_eq!(normalized(make_zero()),q);
  assert_eq!(copy_v4_qt(q),[1.0,0.0,0.0,0.0]);}}
