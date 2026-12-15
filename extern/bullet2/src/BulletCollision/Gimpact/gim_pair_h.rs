//! GImpact pair type
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_pair.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";
pub type Scalar = f32;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct GimPair<T>{pub first:T,pub second:T}
impl<T:Copy> GimPair<T>{
 pub fn new(first:T,second:T)->Self{Self{first,second}}
 pub fn swapped(self)->Self{Self{first:self.second,second:self.first}}
}
impl<T:Ord+Copy> GimPair<T>{
 pub fn ordered(a:T,b:T)->Self{if a<=b{Self::new(a,b)}else{Self::new(b,a)}}
 pub fn contains(&self,v:T)->bool{self.first==v||self.second==v}
 pub fn other(&self,v:T)->Option<T>{if self.first==v{Some(self.second)}else if self.second==v{Some(self.first)}else{None}}
}
pub type GimIndexPair=GimPair<u32>;
pub fn gim_make_pair<T>(a:T,b:T)->GimPair<T>{GimPair{first:a,second:b}}
#[cfg(test)] mod tests{use super::*;#[test]fn pair(){assert_eq!(GimPair::ordered(3,1).first,1);assert_eq!(GimPair::new(1,2).other(1),Some(2));}}
