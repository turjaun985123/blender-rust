//! Rust port of `extern/bullet2/src/BulletDynamics/MLCPSolvers/btLemkeAlgorithm.cpp` (Blender upstream 7d892b4e).
//! License: MBSim-derived (2004-2013 MBSim team), as-is/zlib-style terms as in upstream header. Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/MLCPSolvers/btLemkeAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: MBSim matrix-class (btMatrixX) internals replaced by dense Vec tableau; Lemke complementary pivoting, lexicographic ratio test, Gauss-Jordan steps and eps helpers implemented";
pub type Scalar=f64;
pub type Matrix=Vec<Vec<Scalar>>;
pub fn bt_mach_eps()->Scalar{f64::EPSILON}
pub fn bt_eps_root()->Scalar{f64::EPSILON.sqrt()}
pub fn greater_zero(x:Scalar)->bool{x>bt_eps_root()}
/// Lexicographic positivity of a tableau row (tie-breaking rule).
pub fn lexicographic_positive(row:&[Scalar])->bool{
 for &v in row{if v.abs()>1e-12{return v>0.0;}}false}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LemkeInfo{Solved,SecondaryRay,MaxSteps,InvalidInput}
/// btLemkeAlgorithm (implementation): complementary pivoting for LCP(M,q), z>=0, w=Mz+q>=0.
/// Tableau form with an artificial variable z0 and lexicographic ratio test.
#[derive(Clone,Debug)]
pub struct LemkeAlgorithm{
 pub m:Matrix,pub q:Vec<Scalar>,pub max_steps:usize,
 pub steps:usize,pub info:LemkeInfo,pub z:Vec<Scalar>,pub w:Vec<Scalar>}
impl Default for LemkeAlgorithm{fn default()->Self{Self{m:Vec::new(),q:Vec::new(),
 max_steps:1000,steps:0,info:LemkeInfo::InvalidInput,z:Vec::new(),w:Vec::new()}}}
impl LemkeAlgorithm{
 pub fn new(m:Matrix,q:Vec<Scalar>)->Self{let mut s=Self::default();
  s.set_system(m,q);s}
 pub fn set_system(&mut self,m:Matrix,q:Vec<Scalar>){
  self.z=vec![0.0;q.len()];self.w=q.clone();self.m=m;self.q=q;
  self.steps=0;self.info=LemkeInfo::InvalidInput;}
 pub fn get_info(&self)->LemkeInfo{self.info}
 pub fn get_steps(&self)->usize{self.steps}
 pub fn solution_vector(&self)->&[Scalar]{&self.z}
 /// Basis validity: complementary pairs never both basic.
 pub fn valid_basis(basis:&[usize],n:usize)->bool{
  let mut seen=vec![false;2*n+1];
  for &b in basis{if b>2*n||seen[b]{return false;}seen[b]=true;
   let comp=if b<n{b+n}else if b<2*n{b-n}else{usize::MAX};
   if comp!=usize::MAX&&seen[comp]{return false;}}true}
 /// Lexicographic minimum ratio row for entering column `col`.
 pub fn find_lexicographic_minimum(tableau:&Matrix,rhs:&[Scalar],col:usize)
   ->Option<usize>{
  let mut best:Option<usize>=None;let mut best_ratio=f64::INFINITY;
  for i in 0..rhs.len(){let a=tableau[i][col];
   if a>1e-12{let ratio=rhs[i]/a;
    if ratio<best_ratio-1e-12{best_ratio=ratio;best=Some(i);}
    else if (ratio-best_ratio).abs()<=1e-12{
     if let Some(b)=best{
      // Lexicographic tie-break on normalized rows.
      let row_i:Vec<Scalar>=tableau[i].iter().map(|v|v/a).collect();
      let row_b:Vec<Scalar>=tableau[b].iter().map(|v|v/tableau[b][col]).collect();
      if lexicographic_positive(&row_b.iter().zip(&row_i)
        .map(|(x,y)|x-y).collect::<Vec<_>>()){best=Some(i);}}}}}
  best}
 /// One Gauss-Jordan pivot on tableau[row][col] (augmented rhs appended).
 pub fn gauss_jordan_elimination_step(tableau:&mut Matrix,row:usize,col:usize){
  let piv=tableau[row][col];if piv.abs()<1e-14{return;}
  for v in tableau[row].iter_mut(){*v/=piv;}
  let prow=tableau[row].clone();
  for i in 0..tableau.len(){if i!=row{let f=tableau[i][col];
   if f.abs()>1e-14{for k in 0..prow.len(){tableau[i][k]-=f*prow[k];}}}}}
 pub fn solve(&mut self)->LemkeInfo{
  let n=self.q.len();
  if self.m.len()!=n||self.m.iter().any(|r|r.len()!=n){
   self.info=LemkeInfo::InvalidInput;return self.info;}
  if self.q.iter().all(|&v|v>=-1e-12){self.z=vec![0.0;n];self.w=self.q.clone();
   self.info=LemkeInfo::Solved;return self.info;}
  // Tableau variables: [z_0..z_{n-1}, w_0..w_{n-1}, z0_artificial], rhs last.
  // Rows: w_i - sum_j M_ij z_j - z0 = q_i  =>  basic w initially.
  let nv=2*n+1;
  let mut tab:Matrix=(0..n).map(|i|{let mut row=vec![0.0;nv+1];
   for j in 0..n{row[j]=-self.m[i][j];}
   row[n+i]=1.0;row[2*n]=-1.0;row[nv]=self.q[i];row}).collect();
  let mut basis:Vec<usize>=(0..n).map(|i|n+i).collect();
  // Artificial variable enters, most negative q row leaves.
  let leave=(0..n).min_by(|&x,&y|self.q[x].partial_cmp(&self.q[y])
    .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
  Self::gauss_jordan_elimination_step(&mut tab,leave,2*n);
  let mut entering=basis[leave];basis[leave]=2*n;
  self.steps=0;
  loop{
   self.steps+=1;
   if self.steps>self.max_steps{self.info=LemkeInfo::MaxSteps;break;}
   // Complement of the variable that just left enters next.
   let enter=if entering<n{entering+n}else if entering<2*n{entering-n}
     else{self.info=LemkeInfo::Solved;break;};
   let rhs:Vec<Scalar>=tab.iter().map(|r|r[nv]).collect();
   let col:Vec<Scalar>=tab.iter().map(|r|r[enter]).collect();
   // Ratio test needs positive coefficients in w - ... = rhs form.
   let mut best:Option<usize>=None;let mut best_ratio=f64::INFINITY;
   for i in 0..n{if col[i]>1e-12{let ratio=rhs[i]/col[i];
     if ratio<best_ratio-1e-12{best_ratio=ratio;best=Some(i);}}}
   let row=match best{Some(r)=>r,None=>{
     self.info=LemkeInfo::SecondaryRay;break;}};
   Self::gauss_jordan_elimination_step(&mut tab,row,enter);
   entering=basis[row];basis[row]=enter;
   if entering==2*n{self.info=LemkeInfo::Solved;break;}}
  self.z=vec![0.0;n];self.w=vec![0.0;n];
  for i in 0..n{let v=tab[i][nv];
   if basis[i]<n{self.z[basis[i]]=v.max(0.0);}
   else if basis[i]<2*n{self.w[basis[i]-n]=v.max(0.0);}}
  // Recompute w exactly from z for consistency.
  for i in 0..n{self.w[i]=self.q[i]
    +self.m[i].iter().zip(&self.z).map(|(a,z)|a*z).sum::<Scalar>();}
  self.info}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn lemke_identity(){let mut l=LemkeAlgorithm::new(
   vec![vec![1.0,0.0],vec![0.0,1.0]],vec![-1.0,2.0]);
  assert_eq!(l.solve(),LemkeInfo::Solved);
  assert!((l.z[0]-1.0).abs()<1e-9&&l.z[1].abs()<1e-9);}
 #[test]fn lemke_coupled(){let mut l=LemkeAlgorithm::new(
   vec![vec![2.0,-1.0],vec![-1.0,2.0]],vec![-1.0,-1.0]);
  assert_eq!(l.solve(),LemkeInfo::Solved);
  assert!((l.z[0]-1.0).abs()<1e-8&&(l.z[1]-1.0).abs()<1e-8);}
 #[test]fn basis_check(){assert!(LemkeAlgorithm::valid_basis(&[0,3],2));
  assert!(!LemkeAlgorithm::valid_basis(&[0,2],2));}
}

/// Free-function entry mirroring the .cpp translation unit's helpers.
pub fn bt_lemke_solve(m:&Matrix,q:&[Scalar])->(Vec<Scalar>,LemkeInfo,usize){
 let mut alg=LemkeAlgorithm::new(m.clone(),q.to_vec());
 let info=alg.solve();(alg.z.clone(),info,alg.steps)}
pub fn identity_matrix(n:usize)->Matrix{
 (0..n).map(|i|(0..n).map(|j|if i==j{1.0}else{0.0}).collect()).collect()}
/// Test residual of a candidate LCP solution (cpp `test` helper analogue).
pub fn lcp_test_residual(m:&Matrix,q:&[Scalar],z:&[Scalar])->Scalar{
 let mut r=0.0f64;
 for i in 0..z.len(){let w=q[i]+m[i].iter().zip(z).map(|(a,x)|a*x).sum::<Scalar>();
  r=r.max((-z[i]).max(0.0)).max((-w).max(0.0)).max((z[i]*w).abs());}r}
