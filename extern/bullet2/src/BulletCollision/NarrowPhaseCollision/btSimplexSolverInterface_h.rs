//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSimplexSolverInterface.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSimplexSolverInterface.h";
pub const ORIGINAL_LINES: u32 = 58;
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
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}

/// btSimplexSolverInterface: the contract GJK/convex-cast code uses to
/// maintain a simplex of Minkowski-difference support points and query
/// its closest point to the origin.
pub trait SimplexSolver{
 fn reset(&mut self);
 /// Add a support pair: w = p - q is the Minkowski point.
 fn add_vertex(&mut self,w:Vec3,p:Vec3,q:Vec3);
 /// Closest point on the simplex to the origin.
 fn closest(&mut self,v:&mut Vec3)->bool;
 fn max_vertex(&self)->Scalar;
 fn full_simplex(&self)->bool;
 fn num_vertices(&self)->usize;
 fn in_simplex(&self,w:Vec3)->bool;
 /// Barycentric weights of the closest point, and the witness points
 /// on each shape reconstructed from them.
 fn compute_points(&self,p1:&mut Vec3,p2:&mut Vec3);
 fn backup_closest(&mut self,v:&mut Vec3);
 fn empty_simplex(&self)->bool{self.num_vertices()==0}
 fn backup_closest_if_needed(&mut self,v:&mut Vec3){
  if self.empty_simplex()||self.full_simplex(){self.backup_closest(v);}}}
/// One stored simplex vertex with its witness points.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SimplexVertex{pub w:Vec3,pub p:Vec3,pub q:Vec3}
/// Shared witness reconstruction from barycentric weights.
pub fn witness_points(vertices:&[SimplexVertex],weights:&[Scalar])->(Vec3,Vec3){
 let mut p=Vec3::ZERO;let mut q=Vec3::ZERO;
 for (v,&w) in vertices.iter().zip(weights){p+=v.p*w;q+=v.q*w;}
 (p,q)}
/// Normalised barycentric weights (guards a zero sum).
pub fn normalise_weights(weights:&mut [Scalar]){
 let sum:Scalar=weights.iter().sum();
 if sum.abs()>1e-12{for w in weights.iter_mut(){*w/=sum;}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn witness(){let vs=[SimplexVertex{w:Vec3::ZERO,p:Vec3::new(2.0,0.0,0.0),
   q:Vec3::new(0.0,2.0,0.0)}];
  let (p,q)=witness_points(&vs,&[1.0]);
  assert_eq!(p.x,2.0);assert_eq!(q.y,2.0);}
 #[test]fn normalise(){let mut w=[1.0,3.0];normalise_weights(&mut w);
  assert!((w[1]-0.75).abs()<1e-12);}}
