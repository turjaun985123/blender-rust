//! Conjugate-gradient interface and matrix apply
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/preprocessed/conjugategrad.h` (810 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/conjugategrad.h";
pub const ORIGINAL_LINES: u32 = 810;
pub const STATUS: &str = "written-partial: preprocessor KernelBase scaffolding and viscosity ApplyMatrix variants unported; Laplace apply ported";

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

#[derive(Clone,Debug)]
pub struct Grid<T:Clone>{pub size:Vec3i,pub data:Vec<T>}
impl<T:Clone>Grid<T>{
 pub fn new(size:Vec3i,init:T)->Self{Self{size,data:vec![init;(size.x.max(0)*size.y.max(0)*size.z.max(0))as usize]}}
 pub fn index(&self,x:i32,y:i32,z:i32)->usize{let cx=x.clamp(0,(self.size.x-1).max(0));let cy=y.clamp(0,(self.size.y-1).max(0));let cz=z.clamp(0,(self.size.z-1).max(0));((cz*self.size.y+cy)*self.size.x+cx)as usize}
 pub fn get(&self,x:i32,y:i32,z:i32)->&T{&self.data[self.index(x,y,z)]}
 pub fn set(&mut self,x:i32,y:i32,z:i32,v:T){let i=self.index(x,y,z);self.data[i]=v;}
}
pub const FLAG_FLUID:i32=1;pub const FLAG_OBSTACLE:i32=2;pub const FLAG_EMPTY:i32=4;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PreconditionType{None,IncompCholesky,ModifiedIncompCholesky,Multigrid}
pub trait GridCgInterface{fn solve(&mut self,rhs:&Grid<Real>)->Grid<Real>;fn set_preconditioner(&mut self,p:PreconditionType);}
/// dst = A src for pressure Poisson: diag from fluid neighbours, -1 off-diag.
pub fn apply_matrix_template(flags:&Grid<i32>,src:&Grid<Real>,diag_scale:Real)->Grid<Real>{
 let mut dst=Grid::new(src.size,0.0);
 for z in 0..src.size.z{for y in 0..src.size.y{for x in 0..src.size.x{
  if flags.get(x,y,z)&FLAG_FLUID==0{continue;}
  let mut diag=0.0;let mut s=0.0;
  for(dz,dy,dx)in[(0,0,1),(0,0,-1),(0,1,0),(0,-1,0),(1,0,0),(-1,0,0)]{
   let nf=*flags.get(x+dx,y+dy,z+dz);
   if nf&FLAG_OBSTACLE==0{diag+=1.0;if nf&FLAG_FLUID!=0{s+=src.get(x+dx,y+dy,z+dz);}}}
  dst.set(x,y,z,diag*diag_scale*src.get(x,y,z)-s);}}}dst}
pub fn apply_matrix(flags:&Grid<i32>,src:&Grid<Real>)->Grid<Real>{apply_matrix_template(flags,src,1.0)}
pub fn apply_matrix_2d(flags:&Grid<i32>,src:&Grid<Real>)->Grid<Real>{apply_matrix_template(flags,src,1.0)}
pub fn make_laplace_matrix(flags:&Grid<i32>)->Vec<(usize,usize,Real)>{
 let mut entries=vec![];let idx=|x:i32,y:i32,z:i32|flags.index(x,y,z);
 for z in 0..flags.size.z{for y in 0..flags.size.y{for x in 0..flags.size.x{
  if flags.get(x,y,z)&FLAG_FLUID==0{continue;}let mut diag=0.0;
  for(dz,dy,dx)in[(0,0,1),(0,0,-1),(0,1,0),(0,-1,0),(1,0,0),(-1,0,0)]{let nf=*flags.get(x+dx,y+dy,z+dz);if nf&FLAG_OBSTACLE==0{diag+=1.0;if nf&FLAG_FLUID!=0{entries.push((idx(x,y,z),idx(x+dx,y+dy,z+dz),-1.0));}}}
  entries.push((idx(x,y,z),idx(x,y,z),diag));}}}entries}
#[cfg(test)]mod tests{use super::*;#[test]fn apply(){let f=Grid::new(Vec3i::new(3,3,3),FLAG_FLUID);let s=Grid::new(Vec3i::new(3,3,3),1.0);assert_eq!(*apply_matrix(&f,&s).get(1,1,1),0.0);}}
