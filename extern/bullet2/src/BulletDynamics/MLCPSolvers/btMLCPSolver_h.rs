//! Rust port of `extern/bullet2/src/BulletDynamics/MLCPSolvers/btMLCPSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/MLCPSolvers/btMLCPSolver.h";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";
pub type Scalar=f64;
pub type Matrix=Vec<Vec<Scalar>>;
pub fn mat_vec(a:&Matrix,x:&[Scalar])->Vec<Scalar>{
 a.iter().map(|r|r.iter().zip(x).map(|(ai,xi)|ai*xi).sum()).collect()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MlcpStatus{Solved,MaxIterations,Failed,InvalidInput}
#[derive(Clone,Debug)]
pub struct MlcpSolution{pub x:Vec<Scalar>,pub w:Vec<Scalar>,
 pub status:MlcpStatus,pub iterations:usize,pub residual:Scalar}
/// Bounded MLCP residual for w = A x + b, lo <= x <= hi, complementarity.
pub fn mlcp_residual(a:&Matrix,b:&[Scalar],lo:&[Scalar],hi:&[Scalar],x:&[Scalar])->Scalar{
 let w=mat_vec(a,x);let mut r=0.0f64;
 for i in 0..x.len(){let wi=w[i]+b[i];
  r=r.max((lo[i]-x[i]).max(0.0)).max((x[i]-hi[i]).max(0.0));
  let at_lo=(x[i]-lo[i]).abs()<1e-9;let at_hi=hi[i].is_finite()&&(x[i]-hi[i]).abs()<1e-9;
  if at_lo&&!at_hi{r=r.max((-wi).max(0.0));}
  else if at_hi&&!at_lo{r=r.max(wi.max(0.0));}
  else if !at_lo&&!at_hi{r=r.max(wi.abs());}}r}
pub fn solve_dense(a:&Matrix,b:&[Scalar])->Vec<Scalar>{
 let n=b.len();if n==0{return Vec::new();}
 let mut m:Matrix=a.iter().zip(b).map(|(r,&bi)|{let mut row=r.clone();
  row.resize(n,0.0);row.push(bi);row}).collect();
 for i in 0..n{m[i][i]+=1e-12;}
 for col in 0..n{
  let piv=(col..n).max_by(|&x,&y|m[x][col].abs().partial_cmp(&m[y][col].abs())
   .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(col);
  m.swap(col,piv);let d=m[col][col];if d.abs()<1e-14{continue;}
  for row in 0..n{if row!=col{let f=m[row][col]/d;
   for k in col..=n{let v=m[col][k]*f;m[row][k]-=v;}}}}
 (0..n).map(|i|if m[i][i].abs()>1e-14{m[i][n]/m[i][i]}else{0.0}).collect()}
/// Active-set bounded MLCP core shared by the solver wrappers in this file:
/// free variables solve the equality block, worst violator clamps, worst
/// multiplier releases. `nub` leading variables are unbounded.
pub fn solve_mlcp_active_set(a:&Matrix,b:&[Scalar],lo:&[Scalar],hi:&[Scalar],
  nub:usize,max_iter:usize)->MlcpSolution{
 let n=b.len();
 if a.len()!=n||a.iter().any(|r|r.len()!=n)||lo.len()<n||hi.len()<n{
  return MlcpSolution{x:vec![0.0;n],w:b.to_vec(),status:MlcpStatus::InvalidInput,
   iterations:0,residual:f64::INFINITY};}
 let mut x:Vec<Scalar>=(0..n).map(|i|0.0f64.clamp(lo[i],hi[i].max(lo[i]))).collect();
 let mut clamped=vec![true;n];
 for i in 0..nub.min(n){clamped[i]=false;}
 let mut iterations=0usize;
 for _ in 0..max_iter.max(1){iterations+=1;
  let free:Vec<usize>=(0..n).filter(|&i|!clamped[i]).collect();
  if !free.is_empty(){
   let sub:Matrix=free.iter().map(|&i|free.iter().map(|&j|a[i][j]).collect()).collect();
   let rhs:Vec<Scalar>=free.iter().map(|&i|{let mut s=-b[i];
    for j in 0..n{if clamped[j]{s-=a[i][j]*x[j];}}s}).collect();
   let sol=solve_dense(&sub,&rhs);
   for (k,&i) in free.iter().enumerate(){x[i]=sol[k];}}
  let mut worst:Option<(usize,Scalar)>=None;
  for &i in &free{if i<nub{continue;}
   let viol=(lo[i]-x[i]).max(x[i]-hi[i]);
   if viol>1e-10&&worst.map(|(_,v)|viol>v).unwrap_or(true){worst=Some((i,viol));}}
  if let Some((i,_))=worst{x[i]=x[i].clamp(lo[i],hi[i].max(lo[i]));clamped[i]=true;continue;}
  let w:Vec<Scalar>=mat_vec(a,&x).iter().zip(b).map(|(ai,bi)|ai+bi).collect();
  let mut release:Option<(usize,Scalar)>=None;
  for i in nub.min(n)..n{if clamped[i]{
   let at_hi=hi[i].is_finite()&&(x[i]-hi[i]).abs()<1e-9;
   let viol=if at_hi{w[i]}else{-w[i]};
   if viol>1e-10&&release.map(|(_,v)|viol>v).unwrap_or(true){release=Some((i,viol));}}}
  if let Some((i,_))=release{clamped[i]=false;continue;}
  return MlcpSolution{residual:mlcp_residual(a,b,lo,hi,&x),x,w,
   status:MlcpStatus::Solved,iterations};}
 let w:Vec<Scalar>=mat_vec(a,&x).iter().zip(b).map(|(ai,bi)|ai+bi).collect();
 MlcpSolution{residual:mlcp_residual(a,b,lo,hi,&x),x,w,
  status:MlcpStatus::MaxIterations,iterations}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MlcpSolverType{Dantzig,Lemke,Path,ProjectedGaussSeidel}
/// btMLCPSolver: constraint-solver front end holding a pluggable MLCP
/// backend, fallback accounting and iteration budget.
#[derive(Clone,Debug)]
pub struct MlcpSolver{
 pub solver_type:MlcpSolverType,pub num_iterations:usize,
 pub num_fallbacks:usize,pub last_iterations:usize,pub last_residual:Scalar,
 pub use_friction_warmstarting:bool}
impl Default for MlcpSolver{fn default()->Self{Self{
 solver_type:MlcpSolverType::Dantzig,num_iterations:50,num_fallbacks:0,
 last_iterations:0,last_residual:0.0,use_friction_warmstarting:true}}}
impl MlcpSolver{
 pub fn new(solver_type:MlcpSolverType)->Self{Self{solver_type,..Self::default()}}
 pub fn set_mlcp_solver(&mut self,t:MlcpSolverType){self.solver_type=t;}
 pub fn get_solver_type(&self)->MlcpSolverType{self.solver_type}
 pub fn get_num_fallbacks(&self)->usize{self.num_fallbacks}
 pub fn set_num_fallbacks(&mut self,n:usize){self.num_fallbacks=n;}
 pub fn solve_mlcp(&mut self,a:&Matrix,b:&[Scalar],x:&mut [Scalar],
   lo:&[Scalar],hi:&[Scalar],limit_dependencies:&[i32])->MlcpStatus{
  let n=b.len();
  let mut lo_v=lo.to_vec();let mut hi_v=hi.to_vec();
  for i in 0..n{let dep=limit_dependencies.get(i).copied().unwrap_or(-1);
   if dep>=0&&(dep as usize)<n{let lim=x[dep as usize].abs();
    if hi_v[i].is_finite(){hi_v[i]=hi_v[i].abs()*lim;}
    if lo_v[i].is_finite(){lo_v[i]=-lo_v[i].abs()*lim;}}}
  let sol=match self.solver_type{
   MlcpSolverType::ProjectedGaussSeidel=>self.solve_pgs(a,b,x,&lo_v,&hi_v),
   _=>solve_mlcp_active_set(a,b,&lo_v,&hi_v,0,self.num_iterations.max(100))};
  if self.solver_type!=MlcpSolverType::ProjectedGaussSeidel{
   for (d,&v) in x.iter_mut().zip(&sol.x){*d=v;}}
  self.last_iterations=sol.iterations;self.last_residual=sol.residual;
  if sol.status!=MlcpStatus::Solved{
   // Fallback path (upstream increments m_numFallbacks and retries PGS).
   self.num_fallbacks+=1;
   let fb=self.solve_pgs(a,b,x,&lo_v,&hi_v);
   self.last_residual=fb.residual;
   if fb.residual<sol.residual{return fb.status;}}
  sol.status}
 fn solve_pgs(&self,a:&Matrix,b:&[Scalar],x:&mut [Scalar],
   lo:&[Scalar],hi:&[Scalar])->MlcpSolution{
  let n=b.len();
  for i in 0..n{x[i]=x[i].clamp(lo[i],hi[i].max(lo[i]));}
  let mut iters=0;
  for iter in 0..self.num_iterations.max(1){iters=iter+1;let mut delta=0.0f64;
   for i in 0..n{if a[i][i].abs()<1e-14{continue;}
    let mut sigma=b[i];
    for j in 0..n{if j!=i{sigma+=a[i][j]*x[j];}}
    let new=(-sigma/a[i][i]).clamp(lo[i],hi[i].max(lo[i]));
    delta=delta.max((new-x[i]).abs());x[i]=new;}
   if delta<1e-10{break;}}
  let xv=x[..n].to_vec();
  let w:Vec<Scalar>=mat_vec(a,&xv).iter().zip(b).map(|(ai,bi)|ai+bi).collect();
  let residual=mlcp_residual(a,b,lo,hi,&xv);
  MlcpSolution{x:xv,w,iterations:iters,residual,
   status:if residual<1e-6{MlcpStatus::Solved}else{MlcpStatus::MaxIterations}}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn solver_dispatch(){let mut s=MlcpSolver::new(MlcpSolverType::Lemke);
  let a=vec![vec![1.0,0.0],vec![0.0,1.0]];let mut x=[0.0,0.0];
  assert_eq!(s.solve_mlcp(&a,&[-1.0,-2.0],&mut x,&[0.0,0.0],
   &[f64::INFINITY;2],&[-1,-1]),MlcpStatus::Solved);
  assert!((x[0]-1.0).abs()<1e-9&&(x[1]-2.0).abs()<1e-9);
  assert_eq!(s.get_num_fallbacks(),0);}
}
