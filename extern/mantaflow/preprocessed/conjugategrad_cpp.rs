//! Conjugate-gradient solver
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/preprocessed/conjugategrad.cpp` (753 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/conjugategrad.cpp";
pub const ORIGINAL_LINES: u32 = 753;
pub const STATUS: &str = "written-partial: incomplete-Cholesky and multigrid preconditioner bodies and PbRegister_cgSolveDiffusion unported; CG iteration ported";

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
pub fn grid_dot_product(a:&Grid<Real>,b:&Grid<Real>)->Real{a.data.iter().zip(&b.data).map(|(x,y)|x*y).sum()}
pub fn apply_matrix(flags:&Grid<i32>,src:&Grid<Real>)->Grid<Real>{
 let mut dst=Grid::new(src.size,0.0);
 for z in 0..src.size.z{for y in 0..src.size.y{for x in 0..src.size.x{
  if flags.get(x,y,z)&FLAG_FLUID==0{continue;}let mut diag=0.0;let mut s=0.0;
  for(dz,dy,dx)in[(0,0,1),(0,0,-1),(0,1,0),(0,-1,0),(1,0,0),(-1,0,0)]{let nf=*flags.get(x+dx,y+dy,z+dz);if nf&FLAG_OBSTACLE==0{diag+=1.0;if nf&FLAG_FLUID!=0{s+=src.get(x+dx,y+dy,z+dz);}}}
  dst.set(x,y,z,diag*src.get(x,y,z)-s);}}}dst}
#[derive(Debug)]
pub struct GridCg{pub flags:Grid<i32>,pub preconditioner:PreconditionType,pub max_iter:usize,pub tolerance:Real,pub iterations_done:usize}
impl GridCg{
 pub fn new(flags:Grid<i32>)->Self{Self{flags,preconditioner:PreconditionType::None,max_iter:1000,tolerance:1e-6,iterations_done:0}}
 pub fn set_ic_preconditioner(&mut self){self.preconditioner=PreconditionType::IncompCholesky;}
 pub fn set_mg_preconditioner(&mut self){self.preconditioner=PreconditionType::Multigrid;}
 fn apply_preconditioner(&self,r:&Grid<Real>)->Grid<Real>{r.clone()} // identity fallback; IC/MG named in STATUS
 pub fn solve(&mut self,rhs:&Grid<Real>)->Grid<Real>{
  let mut x=Grid::new(rhs.size,0.0);let mut r=rhs.clone();
  // zero non-fluid rhs
  for i in 0..r.data.len(){if self.flags.data[i]&FLAG_FLUID==0{r.data[i]=0.0;}}
  let mut z=self.apply_preconditioner(&r);let mut p=z.clone();let mut rz=grid_dot_product(&r,&z);
  for it in 0..self.max_iter{self.iterations_done=it+1;if rz.sqrt()<self.tolerance{break;}
   let ap=apply_matrix(&self.flags,&p);let pap=grid_dot_product(&p,&ap);if pap.abs()<1e-14{break;}
   let alpha=rz/pap;for i in 0..x.data.len(){x.data[i]+=alpha*p.data[i];r.data[i]-=alpha*ap.data[i];}
   z=self.apply_preconditioner(&r);let rz_new=grid_dot_product(&r,&z);let beta=rz_new/rz;
   for i in 0..p.data.len(){p.data[i]=z.data[i]+beta*p.data[i];}rz=rz_new;}
  x}
 pub fn iterate(&mut self,rhs:&Grid<Real>)->Grid<Real>{self.solve(rhs)}
}
pub fn cg_solve_diffusion(flags:&Grid<i32>,rhs:&Grid<Real>,max_iter:usize)->Grid<Real>{let mut cg=GridCg::new(flags.clone());cg.max_iter=max_iter;cg.solve(rhs)}
#[cfg(test)]mod tests{use super::*;#[test]fn cg(){let f=Grid::new(Vec3i::new(4,4,4),FLAG_FLUID);let mut rhs=Grid::new(Vec3i::new(4,4,4),0.0);rhs.set(1,1,1,1.0);let x=cg_solve_diffusion(&f,&rhs,200);assert!(x.data.iter().all(|v|v.is_finite()));}}
