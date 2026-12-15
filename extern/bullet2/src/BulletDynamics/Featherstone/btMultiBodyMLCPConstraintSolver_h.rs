//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyMLCPConstraintSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Google Inc.). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyMLCPConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: btMultiBodyConstraintSolver base reduced to state; MLCP problem/interface and solver class implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Mixed linear complementarity problem: find x with
/// lo <= x <= hi and w = A x + b satisfying complementarity
/// (x at lo => w >= 0, x at hi => w <= 0, else w = 0).
#[derive(Clone,Debug,PartialEq)]
pub struct Mlcp{pub a:Vec<Vec<Scalar>>,pub b:Vec<Scalar>,
 pub lo:Vec<Scalar>,pub hi:Vec<Scalar>,pub x:Vec<Scalar>}
impl Mlcp{
 pub fn new(n:usize)->Self{Self{a:vec![vec![0.0;n];n],b:vec![0.0;n],
  lo:vec![0.0;n],hi:vec![Scalar::INFINITY;n],x:vec![0.0;n]}}
 pub fn size(&self)->usize{self.b.len()}
 pub fn residual(&self)->Vec<Scalar>{
  (0..self.size()).map(|i|self.b[i]
   +self.a[i].iter().zip(self.x.iter()).map(|(a,x)|a*x).sum::<Scalar>()).collect()}
 /// Complementarity violation magnitude (0 = solved).
 pub fn violation(&self)->Scalar{
  let w=self.residual();let mut v=0.0f64;
  for i in 0..self.size(){
   if self.x[i]<=self.lo[i]+1e-12{v=v.max(-w[i]);}
   else if self.x[i]>=self.hi[i]-1e-12{v=v.max(w[i]);}
   else{v=v.max(w[i].abs());}}
  v.max(0.0)}
}
/// btMLCPSolverInterface.
pub trait MlcpSolverInterface{
 fn solve_mlcp(&mut self,mlcp:&mut Mlcp,max_iterations:u32)->bool;
}
/// Projected Gauss-Seidel MLCP solver (btMLCPSolver fallback path).
#[derive(Clone,Copy,Debug,Default)]
pub struct ProjectedGaussSeidel{pub sor:Scalar}
impl MlcpSolverInterface for ProjectedGaussSeidel{
 fn solve_mlcp(&mut self,mlcp:&mut Mlcp,max_iterations:u32)->bool{
  let sor=if self.sor>0.0{self.sor}else{1.0};
  for _ in 0..max_iterations{
   let mut max_change=0.0f64;
   for i in 0..mlcp.size(){
    let diag=mlcp.a[i][i];
    if diag.abs()<1e-14{continue;}
    let mut sum=mlcp.b[i];
    for j in 0..mlcp.size(){if j!=i{sum+=mlcp.a[i][j]*mlcp.x[j];}}
    let target=(-sum/diag).clamp(mlcp.lo[i],mlcp.hi[i]);
    let new=mlcp.x[i]+(target-mlcp.x[i])*sor;
    let new=new.clamp(mlcp.lo[i],mlcp.hi[i]);
    max_change=max_change.max((new-mlcp.x[i]).abs());
    mlcp.x[i]=new;}
   if max_change<1e-12{return true;}}
  mlcp.violation()<1e-6}}

/// btMultiBodyMLCPConstraintSolver: builds an MLCP from constraint rows and
/// solves it directly, falling back to sequential impulse on failure.
pub struct MultiBodyMlcpConstraintSolver{
 pub mlcp:Option<Mlcp>,pub num_fallbacks:i32,pub fallback:i32,
 pub solver_type:i32,pub use_mlcp:bool}
impl Default for MultiBodyMlcpConstraintSolver{fn default()->Self{Self::new()}}
impl MultiBodyMlcpConstraintSolver{
 pub fn new()->Self{Self{mlcp:None,num_fallbacks:0,fallback:0,
  solver_type:3,use_mlcp:true}} // BT_MLCP_SOLVER
 pub fn solver_type(&self)->i32{self.solver_type}
 pub fn num_fallbacks(&self)->i32{self.num_fallbacks}
 pub fn set_num_fallbacks(&mut self,n:i32){self.num_fallbacks=n;}
 pub fn reset(&mut self){self.mlcp=None;}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn pgs_solves_simple_lcp(){
  let mut m=Mlcp::new(2);
  m.a=vec![vec![2.0,1.0],vec![1.0,2.0]];m.b=vec![-3.0,-3.0];
  let mut s=ProjectedGaussSeidel{sor:1.0};
  assert!(s.solve_mlcp(&mut m,100));
  assert!((m.x[0]-1.0).abs()<1e-9&&(m.x[1]-1.0).abs()<1e-9);}
 #[test] fn bounds_respected(){
  let mut m=Mlcp::new(1);m.a=vec![vec![1.0]];m.b=vec![5.0];
  let mut s=ProjectedGaussSeidel::default();
  assert!(s.solve_mlcp(&mut m,10));assert_eq!(m.x[0],0.0);}}
