//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btContactProcessingStructs.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btContactProcessingStructs.h";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}

/// GIM_CONTACT: point, normal, penetration depth, feature ids.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimContact{pub point:Vec3,pub normal:Vec3,pub depth:Scalar,
 pub distance:Scalar,pub feature1:i32,pub feature2:i32}
impl GimContact{pub fn new(point:Vec3,normal:Vec3,depth:Scalar)->Self{
  Self{point,normal:normal.normalized(),depth,distance:-depth,feature1:-1,feature2:-1}}
 pub fn with_features(mut self,f1:i32,f2:i32)->Self{self.feature1=f1;self.feature2=f2;self}
 pub fn flipped(self)->Self{Self{normal:-self.normal,feature1:self.feature2,
  feature2:self.feature1,..self}}
 pub fn is_penetrating(self)->bool{self.depth>0.0}}

/// Ordering key used when merging: deepest first.
pub fn contact_depth_cmp(a:&GimContact,b:&GimContact)->std::cmp::Ordering{
 b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn flip(){let c=GimContact::new(Vec3::ZERO,Vec3::new(0.0,2.0,0.0),0.5)
  .with_features(1,2);assert_eq!(c.normal.y,1.0);assert_eq!(c.flipped().feature1,2);}}
