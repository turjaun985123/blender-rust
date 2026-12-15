//! Mixed-integer program: optimal integer solution value and solver status.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/mip_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/mip_test.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written-partial: CPLEX/GLPK/CBC MIP solver backends omitted; MIP model, integer solving by enumeration, status and clone ported";
#[derive(Clone,Copy,Debug,PartialEq)]pub enum MipType{Undefined,Infeasible,Optimal,Unbounded}
#[derive(Clone,Debug,Default)]
pub struct Mip{pub obj:Vec<f64>,pub integer:Vec<bool>,pub maximize:bool,
 pub rows:Vec<(Vec<f64>,f64,f64)>,pub lo:Vec<f64>,pub hi:Vec<f64>}
impl Mip{
 pub fn add_col(&mut self,obj:f64,integer:bool,lo:f64,hi:f64)->usize{
  self.obj.push(obj);self.integer.push(integer);self.lo.push(lo);self.hi.push(hi);
  self.obj.len()-1}
 pub fn add_row(&mut self,c:Vec<f64>,lo:f64,hi:f64){self.rows.push((c,lo,hi));}
 /// Enumerate integer assignments within bounds (test-sized problems).
 pub fn solve(&self)->(MipType,f64,Vec<f64>){
  let n=self.obj.len();let mut best:Option<(f64,Vec<f64>)>=None;
  let ranges:Vec<Vec<f64>>=(0..n).map(|i|{
   let mut v=Vec::new();let mut x=self.lo[i].ceil();
   while x<=self.hi[i]+1e-9{v.push(x);x+=1.0;}v}).collect();
  let mut idx=vec![0usize;n];
  loop{let sol:Vec<f64>=(0..n).map(|i|ranges[i][idx[i]]).collect();
   if self.rows.iter().all(|(c,lo,hi)|{let v:f64=c.iter().zip(&sol)
      .map(|(a,b)|a*b).sum();v>=lo-1e-9&&v<=hi+1e-9}){
    let v:f64=self.obj.iter().zip(&sol).map(|(a,b)|a*b).sum();
    if best.as_ref().map_or(true,|(bv,_)|if self.maximize{v>*bv}else{v<*bv}){
     best=Some((v,sol));}}
   let mut i=0;loop{if i==n{break;}
    idx[i]+=1;if idx[i]<ranges[i].len(){break;}idx[i]=0;i+=1;}
   if i==n{break;}}
  match best{Some((v,s))=>(MipType::Optimal,v,s),
   None=>(MipType::Infeasible,f64::NAN,vec![])}}}
pub fn solve_and_check(mip:&Mip,expected:f64)->bool{
 let (t,v,_)=mip.solve();t==MipType::Optimal&&(v-expected).abs()<1e-3}
pub fn a_test()->bool{
 let mut mip=Mip::default();mip.maximize=true;
 mip.add_col(3.0,true,0.0,10.0);mip.add_col(2.0,true,0.0,10.0);
 mip.add_row(vec![2.0,1.0],f64::NEG_INFINITY,10.0);
 mip.add_row(vec![1.0,2.0],f64::NEG_INFINITY,10.0);
 // optimum x=y=... integer: (3,3) -> 15 with rows 9,9; (4,2)->16 rows 10,8
 solve_and_check(&mip,16.0)}
pub fn clone_test()->bool{let mut mip=Mip::default();
 mip.add_col(1.0,true,0.0,5.0);let c=mip.clone();
 c.obj.len()==1&&c.integer[0]}
pub fn main()->i32{if a_test()&&clone_test(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn mip(){assert_eq!(main(),0);}}
