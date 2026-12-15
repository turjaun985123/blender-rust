//! GJK collision description parameters
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btGjkCollisionDescription.h";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";
pub type Scalar = f32;

#[derive(Clone,Copy,Debug)] pub struct BtGjkCollisionDescription{
 pub maximum_distance_squared:Scalar,pub maximum_iterations:i32,pub margin_a:Scalar,pub margin_b:Scalar,pub use_margin:bool}
impl Default for BtGjkCollisionDescription{fn default()->Self{Self{maximum_distance_squared:1e30,maximum_iterations:128,margin_a:0.0,margin_b:0.0,use_margin:true}}}
impl BtGjkCollisionDescription{
 pub fn new(max_dist_sq:Scalar,max_iter:i32)->Self{Self{maximum_distance_squared:max_dist_sq,maximum_iterations:max_iter,..Default::default()}}
 pub fn with_margins(mut self,a:Scalar,b:Scalar)->Self{self.margin_a=a;self.margin_b=b;self}
 pub fn total_margin(&self)->Scalar{if self.use_margin{self.margin_a+self.margin_b}else{0.0}}
 pub fn within_range(&self,distance:Scalar)->bool{distance*distance<=self.maximum_distance_squared}}
#[cfg(test)] mod tests{use super::*;#[test]fn desc(){let d=BtGjkCollisionDescription::default().with_margins(0.01,0.02);assert!((d.total_margin()-0.03).abs()<1e-9);}}
