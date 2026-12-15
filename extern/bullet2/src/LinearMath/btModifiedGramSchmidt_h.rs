//! Rust port of Bullet LinearMath `btModifiedGramSchmidt.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btModifiedGramSchmidt.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written";

/// Vector type usable by Modified Gram-Schmidt (btReducedVector in
/// the original instantiation; dense Vec<f64> here).
pub trait GramVector:Clone{
 fn dot(&self,o:&Self)->f64;
 fn axpy(&mut self,alpha:f64,x:&Self); // self += alpha*x
 fn scale(&mut self,s:f64);
 fn norm(&self)->f64{self.dot(self).sqrt()}
}
impl GramVector for Vec<f64>{
 fn dot(&self,o:&Self)->f64{self.iter().zip(o).map(|(a,b)|a*b).sum()}
 fn axpy(&mut self,alpha:f64,x:&Self){
  for (a,b) in self.iter_mut().zip(x){*a+=alpha*b;}}
 fn scale(&mut self,s:f64){for a in self.iter_mut(){*a*=s;}}
}
/// btModifiedGramSchmidt: orthonormalize columns in place, tracking
/// the upper-triangular R of the QR factorization A = Q R.
pub struct BtModifiedGramSchmidt<V:GramVector>{
 pub q:Vec<V>,pub r:Vec<Vec<f64>>}
impl<V:GramVector> BtModifiedGramSchmidt<V>{
 pub fn new(columns:Vec<V>)->Self{
  let n=columns.len();
  let mut q=columns;let mut r=vec![vec![0.0;n];n];
  for i in 0..n{
   r[i][i]=q[i].norm();
   if r[i][i]>0.0{let inv=1.0/r[i][i];q[i].scale(inv);}
   for j in i+1..n{
    r[i][j]=q[i].dot(&q[j].clone());
    let (qi,qj)=split_two(&mut q,i,j);
    qj.axpy(-r[i][j],qi);
   }
  }
  Self{q,r}}
 pub fn is_orthonormal(&self,tol:f64)->bool{
  for i in 0..self.q.len(){for j in 0..self.q.len(){
   let expect=if i==j{1.0}else{0.0};
   if self.r[i][i]==0.0&&i==j{continue;}
   if (self.q[i].dot(&self.q[j])-expect).abs()>tol{return false;}}}
  true}
 /// Solve A x = b via Q^T b and back-substitution on R.
 pub fn solve(&self,b:&V)->Option<Vec<f64>>{
  let n=self.q.len();
  let mut y:Vec<f64>=self.q.iter().map(|qi|qi.dot(b)).collect();
  for i in (0..n).rev(){
   if self.r[i][i].abs()<1e-300{return None;}
   for j in i+1..n{y[i]-=self.r[i][j]*y[j];}
   y[i]/=self.r[i][i];}
  Some(y)}
}
fn split_two<V>(v:&mut [V],i:usize,j:usize)->(&V,&mut V){
 assert!(i<j);let (lo,hi)=v.split_at_mut(j);(&lo[i],&mut hi[0])}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn orthonormal_and_solve(){
  let a=vec![vec![1.0,1.0],vec![1.0,-1.0]]; // columns
  let gs=BtModifiedGramSchmidt::new(a);
  assert!(gs.is_orthonormal(1e-12));
  // A x = b with A columns above, x=(2,1) -> b=(3,1)... A=[[1,1],[1,-1]]
  let x=gs.solve(&vec![3.0,1.0]).unwrap();
  assert!((x[0]-2.0).abs()<1e-12&&(x[1]-1.0).abs()<1e-12);}}
