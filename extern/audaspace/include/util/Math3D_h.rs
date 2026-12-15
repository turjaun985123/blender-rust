//! Rust port of `extern/audaspace/include/util/Math3D.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/Math3D.h";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written";

use std::ops::{Add,Sub,Mul,Neg};
#[derive(Clone,Copy,Debug,PartialEq,Default)] pub struct Vector3{pub x:f32,pub y:f32,pub z:f32}
impl Vector3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn get(&self,i:usize)->f32{[self.x,self.y,self.z][i.min(2)]}
 pub fn to_array(&self)->[f32;3]{[self.x,self.y,self.z]}
 pub fn length(&self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
 pub fn length_squared(&self)->f32{self.x*self.x+self.y*self.y+self.z*self.z}
 pub fn normalized(&self)->Self{let l=self.length();if l>0.0{*self*(1.0/l)}else{Self::default()}}
 pub fn dot(&self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(&self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn distance(&self,o:Self)->f32{(*self-o).length()}
 pub fn lerp(&self,o:Self,t:f32)->Self{*self+(o-*self)*t}}
impl Add for Vector3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl Sub for Vector3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl Mul<f32> for Vector3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl Neg for Vector3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quaternion{pub w:f32,pub x:f32,pub y:f32,pub z:f32}
impl Default for Quaternion{fn default()->Self{Self{w:1.0,x:0.0,y:0.0,z:0.0}}}
impl Quaternion{pub fn new(w:f32,x:f32,y:f32,z:f32)->Self{Self{w,x,y,z}}
 pub fn get(&self,i:usize)->f32{[self.w,self.x,self.y,self.z][i.min(3)]}
 pub fn to_array(&self)->[f32;4]{[self.w,self.x,self.y,self.z]}
 pub fn length(&self)->f32{(self.w*self.w+self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
 pub fn normalized(&self)->Self{let l=self.length();if l>0.0{Self::new(self.w/l,self.x/l,self.y/l,self.z/l)}else{Self::default()}}
 pub fn conjugate(&self)->Self{Self::new(self.w,-self.x,-self.y,-self.z)}
 pub fn inverse(&self)->Self{let n=self.length().powi(2);if n>0.0{let c=self.conjugate();
  Self::new(c.w/n,c.x/n,c.y/n,c.z/n)}else{Self::default()}}
 pub fn from_axis_angle(axis:Vector3,angle:f32)->Self{let a=axis.normalized();let s=(angle/2.0).sin();
  Self::new((angle/2.0).cos(),a.x*s,a.y*s,a.z*s)}
 pub fn rotate(&self,v:Vector3)->Vector3{let q=self.normalized();let u=Vector3::new(q.x,q.y,q.z);
  v+u.cross(u.cross(v)+v*q.w)*2.0}
 /// Forward (-Z rotated) direction.
 pub fn get_look_at(&self)->Vector3{self.rotate(Vector3::new(0.0,0.0,-1.0))}
 pub fn get_up(&self)->Vector3{self.rotate(Vector3::new(0.0,1.0,0.0))}
 pub fn slerp(&self,o:Self,t:f32)->Self{let a=self.normalized();let mut b=o.normalized();
  let mut dot=a.w*b.w+a.x*b.x+a.y*b.y+a.z*b.z;if dot<0.0{b=Self::new(-b.w,-b.x,-b.y,-b.z);dot=-dot;}
  if dot>0.9995{return Self::new(a.w+(b.w-a.w)*t,a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t,a.z+(b.z-a.z)*t).normalized();}
  let theta=dot.clamp(-1.0,1.0).acos();let s=theta.sin();
  let wa=((1.0-t)*theta).sin()/s;let wb=(t*theta).sin()/s;
  Self::new(a.w*wa+b.w*wb,a.x*wa+b.x*wb,a.y*wa+b.y*wb,a.z*wa+b.z*wb)}}
impl Mul for Quaternion{type Output=Self;fn mul(self,o:Self)->Self{Self::new(
 self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z,
 self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
 self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
 self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w)}}
#[cfg(test)] mod tests{use super::*;#[test] fn math(){let a=Vector3::new(1.0,0.0,0.0);
 assert_eq!(a.cross(Vector3::new(0.0,1.0,0.0)),Vector3::new(0.0,0.0,1.0));
 let q=Quaternion::from_axis_angle(Vector3::new(0.0,0.0,1.0),std::f32::consts::FRAC_PI_2);
 let r=q.rotate(a);assert!(r.x.abs()<1e-5&&(r.y-1.0).abs()<1e-5);
 assert_eq!(Quaternion::default().get_look_at(),Vector3::new(0.0,0.0,-1.0));
 assert!((q.slerp(Quaternion::default(),0.0).length()-1.0).abs()<1e-5);}}
