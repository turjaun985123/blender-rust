//! Rust port of `extern/bullet2/src/BulletDynamics/MLCPSolvers/btDantzigLCP.h` (Blender upstream 7d892b4e).
//! License: ODE-derived (Russell L. Smith) under BSD-style terms as in upstream header, within Bullet zlib distribution. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/MLCPSolvers/btDantzigLCP.h";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";
pub type Scalar=f64;
pub type Matrix=Vec<Vec<Scalar>>;
pub fn mat_vec(a:&Matrix,x:&[Scalar])->Vec<Scalar>{
 a.iter().map(|r|r.iter().zip(x).map(|(ai,xi)|ai*xi).sum()).collect()}
pub fn dot(a:&[Scalar],b:&[Scalar])->Scalar{a.iter().zip(b).map(|(x,y)|x*y).sum()}
pub fn norm_inf(a:&[Scalar])->Scalar{a.iter().fold(0.0,|m,&v|m.max(v.abs()))}
/// Complementarity residual: w = A z + q, want z>=0, w>=0, z.w=0.
pub fn lcp_residual(a:&Matrix,q:&[Scalar],z:&[Scalar])->Scalar{
 let w=mat_vec(a,z);let mut r=0.0f64;
 for i in 0..z.len(){let wi=w[i]+q[i];
  r=r.max((-z[i]).max(0.0)).max((-wi).max(0.0)).max((z[i]*wi).abs());}r}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LcpStatus{Solved,MaxIterations,Degenerate,InvalidInput}
#[derive(Clone,Debug)]
pub struct LcpSolution{pub z:Vec<Scalar>,pub w:Vec<Scalar>,pub status:LcpStatus,
 pub iterations:usize,pub residual:Scalar}

/// Scratch buffers sized once and reused (btDantzigScratchMemory).
#[derive(Clone,Debug,Default)]
pub struct DantzigScratchMemory{
 pub a:Matrix,pub l:Matrix,pub d:Vec<Scalar>,pub x:Vec<Scalar>,
 pub w:Vec<Scalar>,pub index:Vec<usize>,pub tmp:Vec<Scalar>,pub capacity:usize}
impl DantzigScratchMemory{
 pub fn new(n:usize)->Self{let mut s=Self::default();s.resize(n);s}
 pub fn resize(&mut self,n:usize){if n<=self.capacity{return;}
  self.a=vec![vec![0.0;n];n];self.l=vec![vec![0.0;n];n];
  self.d=vec![0.0;n];self.x=vec![0.0;n];self.w=vec![0.0;n];
  self.index=(0..n).collect();self.tmp=vec![0.0;n];self.capacity=n;}
 /// Bytes the upstream tmpbuf sizing routine would request for n, nub.
 pub fn estimate_tmpbuf_size(n:usize,nub:usize)->usize{
  // A (n x n) + L (n x n) scalars, plus O(n) vectors and index arrays.
  (2*n*n+8*n+nub)*std::mem::size_of::<Scalar>()}
}
pub fn bt_estimate_ldlt_add_tl_tmpbuf_size(n:usize)->usize{
 DantzigScratchMemory::estimate_tmpbuf_size(n,0)}
/// Solve LCP(A,q) with optional known-unbounded (nub) leading variables:
/// first `nub` variables are free (equality rows), the rest are z>=0.
/// Active-set / Dantzig-style pivoting on the clamped set.
pub fn bt_solve_dantzig_lcp(a:&Matrix,q:&[Scalar],nub:usize,
  lo:&[Scalar],hi:&[Scalar],scratch:&mut DantzigScratchMemory)->LcpSolution{
 let n=q.len();
 if a.len()!=n||a.iter().any(|r|r.len()!=n){
  return LcpSolution{z:vec![0.0;n],w:q.to_vec(),status:LcpStatus::InvalidInput,
   iterations:0,residual:f64::INFINITY};}
 scratch.resize(n);
 let lo_v:Vec<Scalar>=(0..n).map(|i|lo.get(i).copied().unwrap_or(0.0)).collect();
 let hi_v:Vec<Scalar>=(0..n).map(|i|hi.get(i).copied().unwrap_or(f64::INFINITY)).collect();
 // Shift to z' = z - lo so lower bound is 0; q' = q + A lo.
 let alo=mat_vec(a,&lo_v);
 let qp:Vec<Scalar>=q.iter().zip(&alo).map(|(qi,ai)|qi+ai).collect();
 let span:Vec<Scalar>=hi_v.iter().zip(&lo_v).map(|(h,l)|h-l).collect();
 let mut z=vec![0.0;n];
 let mut clamped=vec![true;n]; // clamped at lower bound (or free if nub)
 for i in 0..nub.min(n){clamped[i]=false;}
 let mut iterations=0usize;
 for _ in 0..(20*n+50){
  iterations+=1;
  // Solve equality system for free variables: A_ff z_f = -q_f - A_fc z_c.
  let free:Vec<usize>=(0..n).filter(|&i|!clamped[i]).collect();
  if !free.is_empty(){
   let sub:Matrix=free.iter().map(|&i|free.iter().map(|&j|a[i][j]).collect()).collect();
   let rhs:Vec<Scalar>=free.iter().map(|&i|{
    let mut s=-qp[i];
    for j in 0..n{if clamped[j]{s-=a[i][j]*z[j];}}s}).collect();
   let sol=solve_dense(&sub,&rhs);
   for (k,&i) in free.iter().enumerate(){z[i]=sol[k];}}
  // Most-violated bound among free variables -> clamp it (Dantzig pivot).
  let mut worst:Option<(usize,Scalar)>=None;
  for &i in &free{if i<nub{continue;}
   let viol=(-z[i]).max(z[i]-span[i]);
   if viol>1e-10&&worst.map(|(_,v)|viol>v).unwrap_or(true){worst=Some((i,viol));}}
  if let Some((i,_))=worst{z[i]=z[i].clamp(0.0,span[i].max(0.0));clamped[i]=true;continue;}
  // Check multipliers of clamped variables; release the worst offender.
  let w:Vec<Scalar>=mat_vec(a,&z).iter().zip(&qp).map(|(ai,qi)|ai+qi).collect();
  let mut release:Option<(usize,Scalar)>=None;
  for i in nub.min(n)..n{if clamped[i]{
   let at_hi=span[i].is_finite()&&(z[i]-span[i]).abs()<1e-9;
   let viol=if at_hi{w[i]}else{-w[i]};
   if viol>1e-10&&release.map(|(_,v)|viol>v).unwrap_or(true){release=Some((i,viol));}}}
  if let Some((i,_))=release{clamped[i]=false;continue;}
  let z_out:Vec<Scalar>=z.iter().zip(&lo_v).map(|(zi,l)|zi+l).collect();
  let w_out:Vec<Scalar>=mat_vec(a,&z_out).iter().zip(q).map(|(ai,qi)|ai+qi).collect();
  return LcpSolution{residual:lcp_residual(a,q,&z_out),z:z_out,w:w_out,
   status:LcpStatus::Solved,iterations};}
 let z_out:Vec<Scalar>=z.iter().zip(&lo_v).map(|(zi,l)|zi+l).collect();
 let w_out:Vec<Scalar>=mat_vec(a,&z_out).iter().zip(q).map(|(ai,qi)|ai+qi).collect();
 LcpSolution{residual:lcp_residual(a,q,&z_out),z:z_out,w:w_out,
  status:LcpStatus::MaxIterations,iterations}}
/// Dense solve with partial pivoting; singular pivots are regularized.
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
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_lcp(){let a=vec![vec![1.0,0.0],vec![0.0,1.0]];
  let mut s=DantzigScratchMemory::new(2);
  let sol=bt_solve_dantzig_lcp(&a,&[-1.0,2.0],0,&[0.0,0.0],&[f64::INFINITY;2],&mut s);
  assert_eq!(sol.status,LcpStatus::Solved);
  assert!((sol.z[0]-1.0).abs()<1e-9&&sol.z[1].abs()<1e-9);}
 #[test]fn bounded_lcp(){let a=vec![vec![2.0,1.0],vec![1.0,2.0]];
  let mut s=DantzigScratchMemory::default();
  let sol=bt_solve_dantzig_lcp(&a,&[-3.0,-3.0],0,&[0.0,0.0],&[0.5,10.0],&mut s);
  assert!(sol.z[0]<=0.5+1e-9&&sol.residual<1e-6);}
}
