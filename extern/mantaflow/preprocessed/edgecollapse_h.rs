//! Edge-collapse declarations
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/preprocessed/edgecollapse.h` (51 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/edgecollapse.h";
pub const ORIGINAL_LINES: u32 = 51;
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
pub struct Mesh{pub nodes:Vec<Vec3>,pub tris:Vec<[i32;3]>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Corner{pub tri:i32,pub corner:i32}
impl Mesh{
 pub fn node(&self,c:Corner)->Option<Vec3>{self.tris.get(c.tri as usize).and_then(|t|t.get(c.corner as usize)).and_then(|&n|self.nodes.get(n as usize)).copied()}
 pub fn neighbours(&self,node:i32)->Vec<i32>{let mut v=vec![];for t in &self.tris{if t.contains(&node){for&n in t{if n!=node&&!v.contains(&n){v.push(n);}}}}v}
}

use std::collections::BTreeMap;
pub type CollapseEdgeFn=fn(&mut Mesh,i32,i32,Vec3,Vec3,&mut Vec<i32>,&mut BTreeMap<i32,bool>,&mut i32,bool);
pub type ModifiedButterflyFn=fn(&Mesh,Corner,Corner,Vec3)->Vec3;
#[cfg(test)]mod tests{use super::*;#[test]fn mesh(){let m=Mesh{nodes:vec![Vec3::default()],tris:vec![[0,0,0]]};assert!(m.node(Corner{tri:0,corner:0}).is_some());}}
