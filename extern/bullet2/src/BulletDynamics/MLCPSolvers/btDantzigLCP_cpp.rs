//! Rust port of `extern/bullet2/src/BulletDynamics/MLCPSolvers/btDantzigLCP.cpp` (Blender upstream 7d892b4e).
//! License: ODE-derived (Russell L. Smith) under BSD-style terms as in upstream header, within Bullet zlib distribution. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/MLCPSolvers/btDantzigLCP.cpp";
pub const ORIGINAL_LINES: u32 = 2158;
pub const STATUS: &str = "written-partial: ODE in-place LDL^T update/downdate pointer arithmetic and tmpbuf layout omitted (dense equivalents implemented); Dantzig C/N partition pivoting, LDL^T factor/solve, row/col swap and removal implemented";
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

/// LDL^T factorization of a symmetric matrix (btFactorLDLT).
#[derive(Clone,Debug)]
pub struct Ldlt{pub l:Matrix,pub d:Vec<Scalar>,pub n:usize}
pub fn bt_factor_ldlt(a:&Matrix)->Ldlt{
 let n=a.len();let mut l=vec![vec![0.0;n];n];let mut d=vec![0.0;n];
 for i in 0..n{l[i][i]=1.0;}
 for j in 0..n{
  let mut dj=a[j][j];
  for k in 0..j{dj-=l[j][k]*l[j][k]*d[k];}
  d[j]=if dj.abs()<1e-14{1e-14}else{dj};
  for i in j+1..n{let mut s=a[i][j];
   for k in 0..j{s-=l[i][k]*l[j][k]*d[k];}
   l[i][j]=s/d[j];}}
 Ldlt{l,d,n}}
/// Solve L x = b (unit lower triangular), btSolveL1.
pub fn bt_solve_l1(f:&Ldlt,b:&[Scalar])->Vec<Scalar>{
 let mut x=b.to_vec();
 for i in 0..f.n{for k in 0..i{x[i]-=f.l[i][k]*x[k];}}x}
/// Solve L^T x = b, btSolveL1T.
pub fn bt_solve_l1t(f:&Ldlt,b:&[Scalar])->Vec<Scalar>{
 let mut x=b.to_vec();
 for i in (0..f.n).rev(){for k in i+1..f.n{x[i]-=f.l[k][i]*x[k];}}x}
pub fn bt_vector_scale(v:&mut [Scalar],s:Scalar){for x in v.iter_mut(){*x*=s;}}
/// Full LDL^T solve A x = b (btSolveLDLT).
pub fn bt_solve_ldlt(f:&Ldlt,b:&[Scalar])->Vec<Scalar>{
 let y=bt_solve_l1(f,b);
 let z:Vec<Scalar>=y.iter().zip(&f.d).map(|(yi,di)|yi/di).collect();
 bt_solve_l1t(f,&z)}
/// 1x1 / 2x2 leading solves used by the Dantzig pivot (btSolveL1_1/2).
pub fn bt_solve_l1_1(a00:Scalar,b0:Scalar)->Scalar{if a00.abs()>1e-14{b0/a00}else{0.0}}
pub fn bt_solve_l1_2(a:&[[Scalar;2];2],b:[Scalar;2])->[Scalar;2]{
 let det=a[0][0]*a[1][1]-a[0][1]*a[1][0];
 if det.abs()<1e-14{return [0.0,0.0];}
 [(b[0]*a[1][1]-b[1]*a[0][1])/det,(a[0][0]*b[1]-a[1][0]*b[0])/det]}
pub fn bt_swap_rows_and_cols(a:&mut Matrix,i:usize,j:usize){
 if i==j{return;}a.swap(i,j);
 for row in a.iter_mut(){row.swap(i,j);}}
pub fn bt_swap_problem(a:&mut Matrix,q:&mut [Scalar],z:&mut [Scalar],i:usize,j:usize){
 bt_swap_rows_and_cols(a,i,j);q.swap(i,j);z.swap(i,j);}
/// Remove row/column `idx` from a matrix (btRemoveRowCol).
pub fn bt_remove_row_col(a:&Matrix,idx:usize)->Matrix{
 a.iter().enumerate().filter(|(i,_)|*i!=idx)
  .map(|(_,r)|r.iter().enumerate().filter(|(j,_)|*j!=idx).map(|(_,&v)|v).collect())
  .collect()}
/// Append a row/column to an LDL^T factorization (btLDLTAddTL, dense form):
/// returns the factorization of the bordered matrix.
pub fn bt_ldlt_add_tl(f:&Ldlt,row:&[Scalar],diag:Scalar)->Ldlt{
 let n=f.n;let mut a=vec![vec![0.0;n+1];n+1];
 // Reconstruct A = L D L^T for the old block.
 for i in 0..n{for j in 0..n{let mut s=0.0;
  for k in 0..n{s+=f.l[i][k]*f.d[k]*f.l[j][k];}a[i][j]=s;}}
 for i in 0..n{a[i][n]=row.get(i).copied().unwrap_or(0.0);a[n][i]=a[i][n];}
 a[n][n]=diag;bt_factor_ldlt(&a)}
/// Drop the last row/column of a factorization (btLDLTRemove, dense form).
pub fn bt_ldlt_remove(f:&Ldlt)->Ldlt{
 let n=f.n.saturating_sub(1);
 Ldlt{l:f.l[..n].iter().map(|r|r[..n].to_vec()).collect(),d:f.d[..n].to_vec(),n}}
pub fn bt_estimate_ldlt_add_tl_tmpbuf_size(n:usize)->usize{
 (2*n*n+8*n)*std::mem::size_of::<Scalar>()}
/// Dantzig LCP state: indices partitioned into clamped (C) and free (N)
/// sets, mirroring btLCP's transfer_i_to_C / transfer_i_to_N bookkeeping.
#[derive(Clone,Debug)]
pub struct BtLcp{
 pub a:Matrix,pub q:Vec<Scalar>,pub z:Vec<Scalar>,pub w:Vec<Scalar>,
 pub nub:usize,in_c:Vec<bool>,pub lo:Vec<Scalar>,pub hi:Vec<Scalar>,
}
impl BtLcp{
 pub fn new(a:Matrix,q:Vec<Scalar>,nub:usize,lo:Vec<Scalar>,hi:Vec<Scalar>)->Self{
  let n=q.len();let z=lo.clone();
  let w:Vec<Scalar>=mat_vec(&a,&z).iter().zip(&q).map(|(x,qi)|x+qi).collect();
  Self{a,q,z,w,nub,in_c:vec![true;n],lo,hi}}
 pub fn n(&self)->usize{self.q.len()}
 pub fn num_c(&self)->usize{self.in_c.iter().filter(|&&c|c).count()}
 pub fn num_n(&self)->usize{self.n()-self.num_c()}
 pub fn index_c(&self)->Vec<usize>{(0..self.n()).filter(|&i|self.in_c[i]).collect()}
 pub fn index_n(&self)->Vec<usize>{(0..self.n()).filter(|&i|!self.in_c[i]).collect()}
 pub fn transfer_i_to_c(&mut self,i:usize){self.in_c[i]=true;}
 pub fn transfer_i_to_n(&mut self,i:usize){self.in_c[i]=false;}
 pub fn transfer_i_from_n_to_c(&mut self,i:usize){self.transfer_i_to_c(i);}
 pub fn transfer_i_from_c_to_n(&mut self,i:usize){self.transfer_i_to_n(i);}
 pub fn a_ii(&self,i:usize)->Scalar{self.a[i][i]}
 fn refresh_w(&mut self){self.w=mat_vec(&self.a,&self.z).iter()
  .zip(&self.q).map(|(x,qi)|x+qi).collect();}
 /// One Dantzig solve1 pass over the current partition: solve free block
 /// (symmetrized LDL^T when possible, dense pivoting otherwise), clamp the
 /// worst bound violator, or release the worst multiplier. Returns true
 /// when the partition is optimal.
 pub fn solve1(&mut self)->bool{
  let free=self.index_n();
  if !free.is_empty(){
   let sub:Matrix=free.iter().map(|&i|free.iter().map(|&j|self.a[i][j]).collect()).collect();
   let rhs:Vec<Scalar>=free.iter().map(|&i|{let mut s=-self.q[i];
    for j in 0..self.n(){if self.in_c[j]{s-=self.a[i][j]*self.z[j];}}s}).collect();
   let sym=sub.iter().enumerate().all(|(i,r)|r.iter().enumerate()
     .all(|(j,&v)|(v-sub[j][i]).abs()<1e-9));
   let sol=if sym{bt_solve_ldlt(&bt_factor_ldlt(&sub),&rhs)}
     else{solve_dense(&sub,&rhs)};
   for (k,&i) in free.iter().enumerate(){self.z[i]=sol[k];}}
  self.refresh_w();
  // Clamp worst free violator (Dantzig's driving variable).
  let mut worst:Option<(usize,Scalar)>=None;
  for &i in &free{if i<self.nub{continue;}
   let viol=(self.lo[i]-self.z[i]).max(self.z[i]-self.hi[i]);
   if viol>1e-10&&worst.map(|(_,v)|viol>v).unwrap_or(true){worst=Some((i,viol));}}
  if let Some((i,_))=worst{self.z[i]=self.z[i].clamp(self.lo[i],self.hi[i]);
   self.transfer_i_to_c(i);self.refresh_w();return false;}
  // Release clamped variable whose multiplier fights its bound hardest.
  let mut release:Option<(usize,Scalar)>=None;
  for i in self.nub.min(self.n())..self.n(){if self.in_c[i]{
   let at_hi=self.hi[i].is_finite()&&(self.z[i]-self.hi[i]).abs()<1e-9;
   let viol=if at_hi{self.w[i]}else{-self.w[i]};
   if viol>1e-10&&release.map(|(_,v)|viol>v).unwrap_or(true){release=Some((i,viol));}}}
  if let Some((i,_))=release{self.transfer_i_from_c_to_n(i);return false;}
  true}
 pub fn unpermute(&self,perm:&[usize])->Vec<Scalar>{
  let mut out=vec![0.0;self.n()];
  for (pos,&orig) in perm.iter().enumerate(){out[orig]=self.z[pos];}out}
}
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
/// btSolveDantzigLCP: bounded LCP with `nub` leading free variables.
pub fn bt_solve_dantzig_lcp(a:&Matrix,q:&[Scalar],nub:usize,
  lo:&[Scalar],hi:&[Scalar])->LcpSolution{
 let n=q.len();
 if a.len()!=n||a.iter().any(|r|r.len()!=n){
  return LcpSolution{z:vec![0.0;n],w:q.to_vec(),status:LcpStatus::InvalidInput,
   iterations:0,residual:f64::INFINITY};}
 let lo_v:Vec<Scalar>=(0..n).map(|i|lo.get(i).copied().unwrap_or(0.0)).collect();
 let hi_v:Vec<Scalar>=(0..n).map(|i|hi.get(i).copied().unwrap_or(f64::INFINITY)).collect();
 let mut lcp=BtLcp::new(a.clone(),q.to_vec(),nub,lo_v,hi_v);
 for i in 0..nub.min(n){lcp.transfer_i_to_n(i);}
 let mut iterations=0usize;let mut solved=false;
 for _ in 0..(30*n+100){iterations+=1;if lcp.solve1(){solved=true;break;}}
 LcpSolution{residual:lcp_residual(a,q,&lcp.z),z:lcp.z.clone(),w:lcp.w.clone(),
  status:if solved{LcpStatus::Solved}else{LcpStatus::MaxIterations},iterations}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn ldlt_solves(){let a=vec![vec![4.0,1.0],vec![1.0,3.0]];
  let x=bt_solve_ldlt(&bt_factor_ldlt(&a),&[1.0,2.0]);
  let r=mat_vec(&a,&x);assert!((r[0]-1.0).abs()<1e-9&&(r[1]-2.0).abs()<1e-9);}
 #[test]fn dantzig_lcp(){let a=vec![vec![2.0,-1.0],vec![-1.0,2.0]];
  let sol=bt_solve_dantzig_lcp(&a,&[-1.0,-1.0],0,&[0.0,0.0],&[f64::INFINITY;2]);
  assert_eq!(sol.status,LcpStatus::Solved);assert!(sol.residual<1e-8);}
 #[test]fn swap_and_remove(){let mut a=vec![vec![1.0,2.0],vec![3.0,4.0]];
  bt_swap_rows_and_cols(&mut a,0,1);assert_eq!(a,vec![vec![4.0,3.0],vec![2.0,1.0]]);
  assert_eq!(bt_remove_row_col(&a,0),vec![vec![1.0]]);}
}
