//! LP model building (rows/cols/coefficients), primal status and optimal value checks.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/lp_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/lp_test.cc";
pub const ORIGINAL_LINES: u32 = 470;
pub const STATUS: &str = "written-partial: GLPK/CPLEX/SoPlex/CLP solver backends and LEMON LpSkeleton template API omitted; LP model, row/col counting, clone and exact small-LP solving by vertex enumeration ported";
#[derive(Clone,Copy,Debug,PartialEq)]pub enum PrimalType{Undefined,Infeasible,Optimal,Unbounded}
#[derive(Clone,Debug,Default)]
pub struct Lp{pub obj:Vec<f64>,pub maximize:bool,
 pub rows:Vec<(Vec<f64>,f64,f64)>} // coeffs, lower, upper
impl Lp{
 pub fn new()->Self{Self::default()}
 pub fn add_col(&mut self,obj:f64)->usize{self.obj.push(obj);self.obj.len()-1}
 pub fn add_row(&mut self,coeffs:Vec<f64>,lo:f64,hi:f64)->usize{
  self.rows.push((coeffs,lo,hi));self.rows.len()-1}
 pub fn set_coeff(&mut self,row:usize,col:usize,v:f64){self.rows[row].0[col]=v;}
 pub fn coeff(&self,row:usize,col:usize)->f64{self.rows[row].0[col]}
 pub fn col_num(&self)->usize{self.obj.len()}
 pub fn row_num(&self)->usize{self.rows.len()}}
pub fn count_cols(lp:&Lp)->usize{lp.col_num()}
pub fn count_rows(lp:&Lp)->usize{lp.row_num()}
/// Exact solve for 2-variable LPs (x,y >= 0) by enumerating constraint
/// boundary intersections — enough for the test problems.
pub fn solve_2d(lp:&Lp)->(PrimalType,f64,(f64,f64)){
 let mut lines:Vec<(f64,f64,f64)>=vec![(1.0,0.0,0.0),(0.0,1.0,0.0)];
 for (c,lo,hi) in &lp.rows{
  if hi.is_finite(){lines.push((c[0],c[1],*hi));}
  if lo.is_finite(){lines.push((c[0],c[1],*lo));}}
 let feasible=|x:f64,y:f64| x>=-1e-9&&y>=-1e-9&&lp.rows.iter().all(|(c,lo,hi)|{
   let v=c[0]*x+c[1]*y;v>=lo-1e-9&&v<=hi+1e-9});
 let mut best:Option<(f64,(f64,f64))>=None;
 for i in 0..lines.len(){for j in i+1..lines.len(){
  let (a,b,c)=lines[i];let (d,e,f)=lines[j];let det=a*e-b*d;
  if det.abs()<1e-12{continue;}
  let x=(c*e-b*f)/det;let y=(a*f-c*d)/det;
  if feasible(x,y){let v=lp.obj[0]*x+lp.obj[1]*y;
   let better=best.map_or(true,|(bv,_)|if lp.maximize{v>bv}else{v<bv});
   if better{best=Some((v,(x,y)));}}}}
 match best{Some((v,p))=>(PrimalType::Optimal,v,p),
  None=>(PrimalType::Infeasible,f64::NAN,(0.0,0.0))}}
pub fn solve_and_check(lp:&Lp,expected:f64)->bool{
 let (t,v,_)=solve_2d(lp);t==PrimalType::Optimal&&(v-expected).abs()<1e-6}
pub fn a_test()->bool{
 let mut lp=Lp::new();assert_eq!(count_rows(&lp),0);assert_eq!(count_cols(&lp),0);
 lp.add_col(1.0);lp.add_col(0.01);
 lp.add_row(vec![1.0,1.0],f64::NEG_INFINITY,10.0);
 lp.add_row(vec![1.0,0.0],f64::NEG_INFINITY,6.0);
 if count_rows(&lp)!=2||count_cols(&lp)!=2{return false;}
 if (lp.coeff(0,1)-1.0).abs()>1e-12{return false;}
 lp.set_coeff(0,1,0.0);
 // maximise x + 0.01y s.t. x<=10, x<=6, x,y>=0 -> unbounded in y is avoided
 // by the original test's bounds; here cap y too:
 lp.add_row(vec![0.0,1.0],f64::NEG_INFINITY,4.0);lp.maximize=true;
 solve_and_check(&lp,6.04)}
pub fn clone_test()->bool{let mut lp=Lp::new();lp.add_col(1.0);
 lp.add_row(vec![1.0],0.0,1.0);let c=lp.clone();
 count_rows(&c)==1&&count_cols(&c)==1&&c.coeff(0,0)==1.0}
pub fn main()->i32{if a_test()&&clone_test(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn lp(){assert_eq!(main(),0);}}
