//! Rust port of Bullet LinearMath `btPolarDecomposition.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btPolarDecomposition.cpp";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub m:[[f64;3];3]}
impl Mat3{
 pub fn identity()->Self{Self{m:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}
 pub fn transpose(&self)->Self{let mut r=Self::identity();
  for i in 0..3{for j in 0..3{r.m[i][j]=self.m[j][i];}}r}
 pub fn mul(&self,o:&Self)->Self{let mut r=Self{m:[[0.0;3];3]};
  for i in 0..3{for k in 0..3{for j in 0..3{r.m[i][j]+=self.m[i][k]*o.m[k][j];}}}r}
 pub fn add(&self,o:&Self)->Self{let mut r=*self;
  for i in 0..3{for j in 0..3{r.m[i][j]+=o.m[i][j];}}r}
 pub fn scale(&self,s:f64)->Self{let mut r=*self;
  for i in 0..3{for j in 0..3{r.m[i][j]*=s;}}r}
 pub fn det(&self)->f64{
  self.m[0][0]*(self.m[1][1]*self.m[2][2]-self.m[1][2]*self.m[2][1])
 -self.m[0][1]*(self.m[1][0]*self.m[2][2]-self.m[1][2]*self.m[2][0])
 +self.m[0][2]*(self.m[1][0]*self.m[2][1]-self.m[1][1]*self.m[2][0])}
 pub fn inverse(&self)->Option<Self>{
  let d=self.det();if d.abs()<1e-300{return None;}
  let mut r=Self{m:[[0.0;3];3]};
  for i in 0..3{for j in 0..3{
   let rows:[usize;2]=match i{0=>[1,2],1=>[0,2],_=>[0,1]};
   let cols:[usize;2]=match j{0=>[1,2],1=>[0,2],_=>[0,1]};
   let minor=self.m[rows[0]][cols[0]]*self.m[rows[1]][cols[1]]
            -self.m[rows[0]][cols[1]]*self.m[rows[1]][cols[0]];
   let sign=if(i+j)%2==0{1.0}else{-1.0};
   r.m[j][i]=sign*minor/d;}}
  Some(r)}
 pub fn frobenius(&self)->f64{
  self.m.iter().flatten().map(|x|x*x).sum::<f64>().sqrt()}
 pub fn sub_norm(&self,o:&Self)->f64{
  let mut s=0.0;for i in 0..3{for j in 0..3{let d=self.m[i][j]-o.m[i][j];s+=d*d;}}s.sqrt()}
}
pub const DEFAULT_TOLERANCE:f64=0.0001;
pub const DEFAULT_MAX_ITERATIONS:u32=16;
#[derive(Clone,Copy,Debug)]
pub struct BtPolarDecomposition{pub tolerance:f64,pub max_iterations:u32}
impl Default for BtPolarDecomposition{
 fn default()->Self{Self{tolerance:DEFAULT_TOLERANCE,max_iterations:DEFAULT_MAX_ITERATIONS}}}
impl BtPolarDecomposition{
 pub fn new(tolerance:f64,max_iterations:u32)->Self{Self{tolerance,max_iterations}}
 pub fn max_iterations(&self)->u32{self.max_iterations}
 /// Newton iteration U <- (U + U^-T)/2 (scaled variant for speed of
 /// convergence, as in the original). Returns iterations used;
 /// == max_iterations signals non-convergence. A = U * H.
 pub fn decompose(&self,a:&Mat3)->(u32,Mat3,Mat3){
  let mut u=*a;
  let mut iter=0;
  while iter<self.max_iterations{
   iter+=1;
   let inv_t=match u.inverse(){Some(m)=>m.transpose(),None=>break};
   // determinant scaling gamma = (det(U^-T)/det(U))^(1/6)-style guard
   let det_u=u.det();let det_it=inv_t.det();
   let gamma=if det_u>0.0&&det_it>0.0{
     (det_it/det_u).powf(1.0/6.0)}else{1.0};
   let next=u.scale(gamma).add(&inv_t.scale(1.0/gamma)).scale(0.5);
   let change=next.sub_norm(&u);
   u=next;
   if change<self.tolerance{break;}
  }
  let h=u.transpose().mul(a);
  // symmetrize H against roundoff
  let h=h.add(&h.transpose()).scale(0.5);
  (iter,u,h)
 }
}
pub fn polar_decompose(a:&Mat3)->(u32,Mat3,Mat3){
 BtPolarDecomposition::default().decompose(a)}

#[cfg(test)]
mod tests{use super::*;
 #[test]fn rotation_times_stretch(){
  // A = R(90deg z) * diag(2,1,1)
  let a=Mat3{m:[[0.0,-1.0,0.0],[2.0,0.0,0.0],[0.0,0.0,1.0]]};
  let(it,u,h)=polar_decompose(&a);
  assert!(it<DEFAULT_MAX_ITERATIONS);
  let rec=u.mul(&h);assert!(rec.sub_norm(&a)<1e-3,"{:?}",rec);
  // U orthogonal
  let utu=u.transpose().mul(&u);
  assert!(utu.sub_norm(&Mat3::identity())<1e-3);}}
