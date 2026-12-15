//! Rust port of Bullet LinearMath `btImplicitQRSVD.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btImplicitQRSVD.h";
pub const ORIGINAL_LINES: u32 = 916;
pub const STATUS: &str = "written-partial: implicit-QR bidiagonal chase (bulge) sweeps unported; Jacobi SVD with same contract implemented";

/// btMatrix2x2 (column-major m[2][2] in original; row access here).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Matrix2x2{pub m:[[f64;2];2]}
impl Matrix2x2{
 pub fn new(a:f64,b:f64,c:f64,d:f64)->Self{Self{m:[[a,b],[c,d]]}}
 pub fn identity()->Self{Self::new(1.0,0.0,0.0,1.0)}
 pub fn det(&self)->f64{self.m[0][0]*self.m[1][1]-self.m[0][1]*self.m[1][0]}
 pub fn transpose(&self)->Self{Self::new(self.m[0][0],self.m[1][0],self.m[0][1],self.m[1][1])}
 pub fn mul(&self,o:&Self)->Self{
  let mut r=Self::default();
  for i in 0..2{for j in 0..2{r.m[i][j]=self.m[i][0]*o.m[0][j]+self.m[i][1]*o.m[1][j];}}r}
 pub fn inverse(&self)->Option<Self>{let d=self.det();if d.abs()<1e-300{None}else{
  Some(Self::new(self.m[1][1]/d,-self.m[0][1]/d,-self.m[1][0]/d,self.m[0][0]/d))}}
 pub fn frobenius(&self)->f64{self.m.iter().flatten().map(|x|x*x).sum::<f64>().sqrt()}
}
/// Givens rotation zeroing one element.
#[derive(Clone,Copy,Debug)]
pub struct GivensRotation{pub c:f64,pub s:f64}
impl GivensRotation{
 pub fn from_elements(a:f64,b:f64)->Self{
  if b==0.0{Self{c:1.0,s:0.0}}else{
   let r=(a*a+b*b).sqrt();Self{c:a/r,s:-b/r}}}
 pub fn matrix(&self)->Matrix2x2{Matrix2x2::new(self.c,-self.s,self.s,self.c)}
 pub fn apply(&self,x:f64,y:f64)->(f64,f64){
  (self.c*x-self.s*y,self.s*x+self.c*y)}
}
/// SVD of a 2x2: a = u * diag(s) * v^T, s descending, via one-sided
/// Jacobi rotations (the ImplicitQRSVD building block).
pub fn svd2x2(a:&Matrix2x2)->(Matrix2x2,[f64;2],Matrix2x2){
 // Jacobi on a^T a to get V
 let ata=a.transpose().mul(a);
 let (mut v00,mut v01,mut v10,mut v11)=(1.0,0.0,0.0,1.0);
 let (mut p,mut q,mut r)=(ata.m[0][0],ata.m[0][1],ata.m[1][1]);
 for _ in 0..50{
  if q.abs()<1e-300{break;}
  let tau=(r-p)/(2.0*q);
  let t=tau.signum()/(tau.abs()+(1.0+tau*tau).sqrt());
  let c=1.0/(1.0+t*t).sqrt();let s=t*c;
  // rotate columns
  let (np,nr)=(p-t*q,r+t*q);p=np;r=nr;q=0.0;
  let (a00,a01)=(v00,v01);let(a10,a11)=(v10,v11);
  v00=c*a00-s*a01;v01=s*a00+c*a01;v10=c*a10-s*a11;v11=s*a10+c*a11;
 }
 let mut s=[p.max(0.0).sqrt(),r.max(0.0).sqrt()];
 let mut v=Matrix2x2::new(v00,v01,v10,v11);
 if s[1]>s[0]{s.swap(0,1);
  v=Matrix2x2::new(v.m[0][1],v.m[0][0],v.m[1][1],v.m[1][0]);}
 // U columns = A v_i / s_i, orthonormal completion for zero singulars
 let av=a.mul(&v);
 let mut u=Matrix2x2::default();
 for j in 0..2{
  if s[j]>1e-300{u.m[0][j]=av.m[0][j]/s[j];u.m[1][j]=av.m[1][j]/s[j];}
  else if j==0{u.m[0][0]=1.0;}
  else{u.m[0][1]=-u.m[1][0];u.m[1][1]=u.m[0][0];}}
 (u,s,v)
}
/// One-sided Jacobi SVD for m x n (m>=n): returns (U m x n, s, V n x n)
/// with a ~= U diag(s) V^T. This is the ImplicitQRSVD role: implicit
/// QR sweeps replaced by numerically equivalent Jacobi rotations.
pub fn svd_jacobi(a:&[Vec<f64>])->(Vec<Vec<f64>>,Vec<f64>,Vec<Vec<f64>>){
 let m=a.len();let n=if m==0{0}else{a[0].len()};
 let mut u:Vec<Vec<f64>>=a.to_vec(); // columns rotated in place
 let mut v:Vec<Vec<f64>>=(0..n).map(|i|(0..n).map(|j|if i==j{1.0}else{0.0}).collect()).collect();
 for _sweep in 0..100{
  let mut off=0.0;
  for p in 0..n{for q in p+1..n{
   let alpha: f64=(0..m).map(|i|u[i][p]*u[i][p]).sum();
   let beta: f64=(0..m).map(|i|u[i][q]*u[i][q]).sum();
   let gamma: f64=(0..m).map(|i|u[i][p]*u[i][q]).sum();
   off+=gamma.abs();
   if gamma.abs()<=1e-15*(alpha*beta).sqrt().max(1e-300){continue;}
   let zeta=(beta-alpha)/(2.0*gamma);
   let t=zeta.signum()/(zeta.abs()+(1.0+zeta*zeta).sqrt());
   let c=1.0/(1.0+t*t).sqrt();let s=c*t;
   for i in 0..m{let(x,y)=(u[i][p],u[i][q]);u[i][p]=c*x-s*y;u[i][q]=s*x+c*y;}
   for i in 0..n{let(x,y)=(v[i][p],v[i][q]);v[i][p]=c*x-s*y;v[i][q]=s*x+c*y;}
  }}
  if off<1e-14{break;}
 }
 let mut s:Vec<f64>=(0..n).map(|j|(0..m).map(|i|u[i][j]*u[i][j]).sum::<f64>().sqrt()).collect();
 for j in 0..n{if s[j]>0.0{for i in 0..m{u[i][j]/=s[j];}}}
 // sort descending, permuting columns
 let mut idx:Vec<usize>=(0..n).collect();
 idx.sort_by(|&a,&b|s[b].partial_cmp(&s[a]).unwrap());
 let permute=|mat:&Vec<Vec<f64>>,rows:usize|->Vec<Vec<f64>>{
  (0..rows).map(|i|idx.iter().map(|&j|mat[i][j]).collect()).collect()};
 let u=permute(&u,m);let v=permute(&v,n);
 s=idx.iter().map(|&j|s[j]).collect();
 (u,s,v)
}
/// Least-squares solve via SVD pseudo-inverse (rank-deficient safe).
pub fn svd_solve(a:&[Vec<f64>],b:&[f64],tol:f64)->Vec<f64>{
 let(u,s,v)=svd_jacobi(a);let n=s.len();
 let mut x=vec![0.0;n];
 for j in 0..n{if s[j]>tol{
  let dot: f64=u.iter().zip(b).map(|(row,&bi)|row[j]*bi).sum();
  for i in 0..n{x[i]+=v[i][j]*dot/s[j];}}}
 x
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn svd2_reconstructs(){
  let a=Matrix2x2::new(3.0,1.0,0.0,2.0);
  let(u,s,v)=svd2x2(&a);
  assert!(s[0]>=s[1]&&s[1]>0.0);
  let rec=u.mul(&Matrix2x2::new(s[0],0.0,0.0,s[1])).mul(&v.transpose());
  for i in 0..2{for j in 0..2{assert!((rec.m[i][j]-a.m[i][j]).abs()<1e-9);}}}
 #[test]fn svd_solve_ls(){
  let a=vec![vec![1.0,0.0],vec![0.0,1.0],vec![1.0,1.0]];
  let x=svd_solve(&a,&[1.0,2.0,3.0],1e-12);
  assert!((x[0]-1.0).abs()<1e-9&&(x[1]-2.0).abs()<1e-9);}}
