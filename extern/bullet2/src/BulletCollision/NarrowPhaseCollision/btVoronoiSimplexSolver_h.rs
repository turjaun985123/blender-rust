//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btVoronoiSimplexSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btVoronoiSimplexSolver.h";
pub const ORIGINAL_LINES: u32 = 173;
pub const STATUS: &str = "written-partial: closest() here is nearest-vertex only; full Voronoi region reduction lives in the _cpp module";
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

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SimplexVertex{pub w:Vec3,pub p:Vec3,pub q:Vec3}
/// btVoronoiSimplexSolver state: up to 4 vertices, barycentric weights of
/// the closest point, cached closest point and its squared length.
#[derive(Clone,Debug,PartialEq)]
pub struct VoronoiSimplexSolver{pub vertices:Vec<SimplexVertex>,
 pub barycentric:Vec<Scalar>,pub cached_v:Vec3,pub cached_valid:bool,
 pub needs_update:bool,pub last_w:Vec3}
impl Default for VoronoiSimplexSolver{fn default()->Self{Self::new()}}
impl VoronoiSimplexSolver{
 pub fn new()->Self{Self{vertices:Vec::new(),barycentric:Vec::new(),
  cached_v:Vec3::ZERO,cached_valid:false,needs_update:false,last_w:Vec3::ZERO}}
 pub fn reset(&mut self){self.vertices.clear();self.barycentric.clear();
  self.cached_valid=false;self.needs_update=false;}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn empty_simplex(&self)->bool{self.vertices.is_empty()}
 pub fn full_simplex(&self)->bool{self.vertices.len()>=4}
 pub fn max_vertex(&self)->Scalar{self.vertices.iter()
  .map(|v|v.w.length2()).fold(0.0,Scalar::max).sqrt()}
 pub fn in_simplex(&self,w:Vec3)->bool{
  self.vertices.iter().any(|v|(v.w-w).length2()<1e-10)}
 pub fn add_vertex(&mut self,w:Vec3,p:Vec3,q:Vec3){
  self.last_w=w;
  if self.vertices.len()<4{self.vertices.push(SimplexVertex{w,p,q});
   self.needs_update=true;self.cached_valid=false;}}
 pub fn compute_points(&self,p1:&mut Vec3,p2:&mut Vec3){
  let mut a=Vec3::ZERO;let mut b=Vec3::ZERO;
  for (v,&w) in self.vertices.iter().zip(&self.barycentric){a+=v.p*w;b+=v.q*w;}
  *p1=a;*p2=b;}
 pub fn closest(&mut self,v:&mut Vec3)->bool{
  if self.vertices.is_empty(){*v=Vec3::ZERO;return false;}
  // Declaration-level closest: nearest vertex (full Voronoi reduction
  // is in the _cpp module).
  let mut best=0;let mut bd=Scalar::INFINITY;
  for (i,vt) in self.vertices.iter().enumerate(){
   if vt.w.length2()<bd{bd=vt.w.length2();best=i;}}
  self.barycentric=vec![0.0;self.vertices.len()];self.barycentric[best]=1.0;
  *v=self.vertices[best].w;self.cached_v=*v;self.cached_valid=true;true}
 pub fn backup_closest(&mut self,v:&mut Vec3){let _=self.closest(v);}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn state_transitions(){let mut s=VoronoiSimplexSolver::new();
  assert!(s.empty_simplex());
  s.add_vertex(Vec3::new(1.0,0.0,0.0),Vec3::ZERO,Vec3::ZERO);
  assert_eq!(s.num_vertices(),1);assert!(s.in_simplex(Vec3::new(1.0,0.0,0.0)));
  s.reset();assert!(s.empty_simplex());}}
