//! Rust port of Bullet LinearMath `btMatrixX.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btMatrixX.h";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: btIntSortPredicate and f32 template instantiation unported (f64 storage); dense matrix/vector algebra implemented";

/// btVectorX<T> (instantiated f32/f64).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BtVectorX<T>{pub data:Vec<T>}
impl BtVectorX<f64>{
 pub fn zeros(n:usize)->Self{Self{data:vec![0.0;n]}}
 pub fn size(&self)->usize{self.data.len()}
 pub fn resize(&mut self,n:usize){self.data.resize(n,0.0);}
 pub fn dot(&self,o:&Self)->f64{self.data.iter().zip(&o.data).map(|(a,b)|a*b).sum()}
 pub fn norm(&self)->f64{self.dot(self).sqrt()}
 pub fn add(&self,o:&Self)->Self{Self{data:self.data.iter().zip(&o.data).map(|(a,b)|a+b).collect()}}
 pub fn sub(&self,o:&Self)->Self{Self{data:self.data.iter().zip(&o.data).map(|(a,b)|a-b).collect()}}
 pub fn scale(&self,s:f64)->Self{Self{data:self.data.iter().map(|a|a*s).collect()}}
 pub fn max_index(&self)->Option<usize>{
  self.data.iter().enumerate().max_by(|a,b|a.1.partial_cmp(b.1).unwrap()).map(|(i,_)|i)}
}
/// btMatrixX<T>: dense row-major, m rows x n cols.
#[derive(Clone,Debug,PartialEq)]
pub struct BtMatrixX{pub rows:usize,pub cols:usize,pub data:Vec<f64>}
impl BtMatrixX{
 pub fn zeros(rows:usize,cols:usize)->Self{Self{rows,cols,data:vec![0.0;rows*cols]}}
 pub fn identity(n:usize)->Self{let mut m=Self::zeros(n,n);
  for i in 0..n{m.set(i,i,1.0);}m}
 pub fn get(&self,r:usize,c:usize)->f64{self.data[r*self.cols+c]}
 pub fn set(&mut self,r:usize,c:usize,v:f64){self.data[r*self.cols+c]=v;}
 pub fn resize(&mut self,rows:usize,cols:usize){
  let mut m=Self::zeros(rows,cols);
  for r in 0..rows.min(self.rows){for c in 0..cols.min(self.cols){m.set(r,c,self.get(r,c));}}
  *self=m;}
 pub fn transpose(&self)->Self{let mut m=Self::zeros(self.cols,self.rows);
  for r in 0..self.rows{for c in 0..self.cols{m.set(c,r,self.get(r,c));}}m}
 pub fn mul(&self,o:&Self)->Self{
  assert_eq!(self.cols,o.rows);
  let mut m=Self::zeros(self.rows,o.cols);
  for r in 0..self.rows{for k in 0..self.cols{let a=self.get(r,k);if a==0.0{continue;}
   for c in 0..o.cols{let v=m.get(r,c)+a*o.get(k,c);m.set(r,c,v);}}}m}
 pub fn mul_vec(&self,v:&BtVectorX<f64>)->BtVectorX<f64>{
  BtVectorX{data:(0..self.rows).map(|r|
   (0..self.cols).map(|c|self.get(r,c)*v.data[c]).sum()).collect()}}
 pub fn add(&self,o:&Self)->Self{Self{rows:self.rows,cols:self.cols,
  data:self.data.iter().zip(&o.data).map(|(a,b)|a+b).collect()}}
 pub fn scale(&self,s:f64)->Self{Self{rows:self.rows,cols:self.cols,
  data:self.data.iter().map(|a|a*s).collect()}}
 pub fn row(&self,r:usize)->BtVectorX<f64>{
  BtVectorX{data:(0..self.cols).map(|c|self.get(r,c)).collect()}}
 pub fn col(&self,c:usize)->BtVectorX<f64>{
  BtVectorX{data:(0..self.rows).map(|r|self.get(r,c)).collect()}}
 pub fn set_row(&mut self,r:usize,v:&BtVectorX<f64>){
  for c in 0..self.cols{self.set(r,c,v.data[c]);}}
 pub fn set_col(&mut self,c:usize,v:&BtVectorX<f64>){
  for r in 0..self.rows{self.set(r,c,v.data[r]);}}
 pub fn trace(&self)->f64{(0..self.rows.min(self.cols)).map(|i|self.get(i,i)).sum()}
 pub fn frobenius(&self)->f64{self.data.iter().map(|x|x*x).sum::<f64>().sqrt()}
 /// Gaussian elimination with partial pivoting; None if singular.
 pub fn solve(&self,b:&BtVectorX<f64>)->Option<BtVectorX<f64>>{
  let n=self.rows;if n!=self.cols||b.size()!=n{return None;}
  let mut a=self.clone();let mut x=b.data.clone();
  for col in 0..n{
   let pivot=(col..n).max_by(|&r1,&r2|
     a.get(r1,col).abs().partial_cmp(&a.get(r2,col).abs()).unwrap())?;
   if a.get(pivot,col).abs()<1e-300{return None;}
   if pivot!=col{for c in 0..n{let(t,u)=(a.get(col,c),a.get(pivot,c));
     a.set(col,c,u);a.set(pivot,c,t);}x.swap(col,pivot);}
   for r in col+1..n{let f=a.get(r,col)/a.get(col,col);
    for c in col..n{let v=a.get(r,c)-f*a.get(col,c);a.set(r,c,v);}
    x[r]-=f*x[col];}
  }
  let mut out=vec![0.0;n];
  for i in (0..n).rev(){
   let mut s=x[i];
   for c in i+1..n{s-=a.get(i,c)*out[c];}
   out[i]=s/a.get(i,i);}
  Some(BtVectorX{data:out})
 }
 pub fn inverse(&self)->Option<Self>{
  let n=self.rows;let mut inv=Self::zeros(n,n);
  for c in 0..n{let mut e=BtVectorX::zeros(n);e.data[c]=1.0;
   inv.set_col(c,&self.solve(&e)?);}
  Some(inv)}
 /// Cholesky factor L (lower) for symmetric positive-definite self.
 pub fn cholesky(&self)->Option<Self>{
  let n=self.rows;let mut l=Self::zeros(n,n);
  for i in 0..n{for j in 0..=i{
   let mut s=self.get(i,j);
   for k in 0..j{s-=l.get(i,k)*l.get(j,k);}
   if i==j{if s<=0.0{return None;}l.set(i,j,s.sqrt());}
   else{l.set(i,j,s/l.get(j,j));}}}
  Some(l)}
}
pub type BtMatrixXf=BtMatrixX; // f64 storage; f32 instantiation folded
pub type BtVectorXf=BtVectorX<f64>;
#[cfg(test)]
mod tests{use super::*;
 #[test]fn solve_and_inverse(){
  let mut a=BtMatrixX::zeros(2,2);
  a.set(0,0,2.0);a.set(0,1,1.0);a.set(1,0,1.0);a.set(1,1,3.0);
  let x=a.solve(&BtVectorX{data:vec![5.0,10.0]}).unwrap();
  assert!((x.data[0]-1.0).abs()<1e-12&&(x.data[1]-3.0).abs()<1e-12);
  let inv=a.inverse().unwrap();
  let p=a.mul(&inv);assert!((p.get(0,0)-1.0).abs()<1e-12&&p.get(0,1).abs()<1e-12);
  assert!(a.cholesky().is_some());}}
