//! SoPlex LP solver adapter declaration (SoplexLp).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/soplex.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/soplex.h";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written-partial: forward-declared native soplex::SoPlex handle and solve/status bodies (in soplex.cc) omitted; full LpSolver declaration surface and model fields ported";
use std::collections::HashMap;
pub type Value=f64;
pub const INF:Value=f64::INFINITY;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Sense{Min,Max}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SolveExitStatus{Optimal,Infeasible,Unbounded,Error}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ProblemType{Optimal,Infeasible,Unbounded,Undefined}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VarStatus{Basic,AtLower,AtUpper,Free,Fixed}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MessageLevel{Nothing,Error,Warning,Normal,Verbose}
/// The LpSolver interface SoplexLp implements (lemon/lp_base.h surface
/// as used by this header): every `_`-prefixed virtual in the original.
pub trait LpSolver{
    fn solver_name(&self)->&'static str;
    fn add_col(&mut self)->usize;
    fn add_row(&mut self)->usize;
    fn add_row_expr(&mut self,l:Value,expr:&[(usize,Value)],u:Value)->usize;
    fn erase_col(&mut self,i:usize);
    fn erase_row(&mut self,i:usize);
    fn col_name(&self,c:usize)->&str;
    fn set_col_name(&mut self,c:usize,name:&str);
    fn col_by_name(&self,name:&str)->i64;
    fn row_name(&self,r:usize)->&str;
    fn set_row_name(&mut self,r:usize,name:&str);
    fn row_by_name(&self,name:&str)->i64;
    fn set_row_coeffs(&mut self,r:usize,expr:&[(usize,Value)]);
    fn row_coeffs(&self,r:usize)->Vec<(usize,Value)>;
    fn set_col_coeffs(&mut self,c:usize,expr:&[(usize,Value)]);
    fn col_coeffs(&self,c:usize)->Vec<(usize,Value)>;
    fn set_coeff(&mut self,r:usize,c:usize,v:Value);
    fn coeff(&self,r:usize,c:usize)->Value;
    fn set_col_lower(&mut self,i:usize,v:Value);
    fn col_lower(&self,i:usize)->Value;
    fn set_col_upper(&mut self,i:usize,v:Value);
    fn col_upper(&self,i:usize)->Value;
    fn set_row_lower(&mut self,i:usize,v:Value);
    fn row_lower(&self,i:usize)->Value;
    fn set_row_upper(&mut self,i:usize,v:Value);
    fn row_upper(&self,i:usize)->Value;
    fn set_obj_coeffs(&mut self,expr:&[(usize,Value)]);
    fn obj_coeffs(&self)->Vec<(usize,Value)>;
    fn set_obj_coeff(&mut self,i:usize,v:Value);
    fn obj_coeff(&self,i:usize)->Value;
    fn set_sense(&mut self,s:Sense);
    fn sense(&self)->Sense;
    fn solve(&mut self)->SolveExitStatus;
    fn primal(&self,i:usize)->Value;
    fn dual(&self,i:usize)->Value;
    fn primal_value(&self)->Value;
    fn primal_ray(&self,i:usize)->Value;
    fn dual_ray(&self,i:usize)->Value;
    fn col_status(&self,i:usize)->VarStatus;
    fn row_status(&self,i:usize)->VarStatus;
    fn primal_type(&self)->ProblemType;
    fn dual_type(&self)->ProblemType;
    fn clear(&mut self);
}
/// Declaration-side model: same fields the header holds (solver handle
/// replaced by the coefficient store, name vectors + reverse maps,
/// primal/dual temporals, message level).
#[derive(Clone,Debug)]
pub struct SoplexLp{
    pub coeffs:Vec<Vec<Value>>, pub col_lo:Vec<Value>, pub col_hi:Vec<Value>,
    pub row_lo:Vec<Value>, pub row_hi:Vec<Value>, pub obj:Vec<Value>,
    pub sense:Sense, pub col_names:Vec<String>, pub row_names:Vec<String>,
    col_ref:HashMap<String,usize>, row_ref:HashMap<String,usize>,
    pub message_level:MessageLevel,
}
impl Default for SoplexLp{fn default()->Self{Self::new()}}
impl SoplexLp{
    pub fn new()->Self{Self{coeffs:Vec::new(),col_lo:Vec::new(),col_hi:Vec::new(),
        row_lo:Vec::new(),row_hi:Vec::new(),obj:Vec::new(),sense:Sense::Min,
        col_names:Vec::new(),row_names:Vec::new(),col_ref:HashMap::new(),
        row_ref:HashMap::new(),message_level:MessageLevel::Nothing}}
    pub fn new_solver(&self)->Self{Self::new()}
    pub fn clone_solver(&self)->Self{self.clone()}
    pub fn col_count(&self)->usize{self.col_lo.len()}
    pub fn row_count(&self)->usize{self.row_lo.len()}
    pub fn set_message_level(&mut self,m:MessageLevel){self.message_level=m;}
    /// _applyMessageLevel: verbosity flag the native solver would get.
    pub fn applied_verbosity(&self)->i32{match self.message_level{
        MessageLevel::Nothing=>0,MessageLevel::Error=>1,MessageLevel::Warning=>2,
        MessageLevel::Normal=>3,MessageLevel::Verbose=>4}}
}
impl LpSolver for SoplexLp{
    fn solver_name(&self)->&'static str{"SoPlex"}
    fn add_col(&mut self)->usize{self.col_lo.push(-INF);self.col_hi.push(INF);
        self.obj.push(0.0);self.col_names.push(String::new());
        for r in &mut self.coeffs{r.push(0.0);} self.col_count()-1}
    fn add_row(&mut self)->usize{self.row_lo.push(-INF);self.row_hi.push(INF);
        self.row_names.push(String::new());
        self.coeffs.push(vec![0.0;self.col_count()]);self.row_count()-1}
    fn add_row_expr(&mut self,l:Value,expr:&[(usize,Value)],u:Value)->usize{
        let r=self.add_row();self.row_lo[r]=l;self.row_hi[r]=u;
        for &(c,v) in expr{self.coeffs[r][c]=v;} r}
    fn erase_col(&mut self,i:usize){self.col_ref.remove(&self.col_names[i].clone());
        self.col_lo.swap_remove(i);self.col_hi.swap_remove(i);self.obj.swap_remove(i);
        self.col_names.swap_remove(i);for r in &mut self.coeffs{r.swap_remove(i);}
        if i<self.col_count()&&!self.col_names[i].is_empty(){
            let n=self.col_names[i].clone();self.col_ref.insert(n,i);}}
    fn erase_row(&mut self,i:usize){self.row_ref.remove(&self.row_names[i].clone());
        self.row_lo.swap_remove(i);self.row_hi.swap_remove(i);
        self.row_names.swap_remove(i);self.coeffs.swap_remove(i);
        if i<self.row_count()&&!self.row_names[i].is_empty(){
            let n=self.row_names[i].clone();self.row_ref.insert(n,i);}}
    fn col_name(&self,c:usize)->&str{&self.col_names[c]}
    fn set_col_name(&mut self,c:usize,name:&str){
        self.col_ref.remove(&self.col_names[c].clone());
        self.col_names[c]=name.to_string();
        if !name.is_empty(){self.col_ref.insert(name.to_string(),c);}}
    fn col_by_name(&self,name:&str)->i64{self.col_ref.get(name).map(|&i|i as i64).unwrap_or(-1)}
    fn row_name(&self,r:usize)->&str{&self.row_names[r]}
    fn set_row_name(&mut self,r:usize,name:&str){
        self.row_ref.remove(&self.row_names[r].clone());
        self.row_names[r]=name.to_string();
        if !name.is_empty(){self.row_ref.insert(name.to_string(),r);}}
    fn row_by_name(&self,name:&str)->i64{self.row_ref.get(name).map(|&i|i as i64).unwrap_or(-1)}
    fn set_row_coeffs(&mut self,r:usize,expr:&[(usize,Value)]){
        for v in &mut self.coeffs[r]{*v=0.0;} for &(c,v) in expr{self.coeffs[r][c]=v;}}
    fn row_coeffs(&self,r:usize)->Vec<(usize,Value)>{
        self.coeffs[r].iter().enumerate().filter(|(_,v)|**v!=0.0).map(|(c,&v)|(c,v)).collect()}
    fn set_col_coeffs(&mut self,c:usize,expr:&[(usize,Value)]){
        for r in &mut self.coeffs{r[c]=0.0;} for &(r,v) in expr{self.coeffs[r][c]=v;}}
    fn col_coeffs(&self,c:usize)->Vec<(usize,Value)>{
        (0..self.row_count()).filter(|&r|self.coeffs[r][c]!=0.0).map(|r|(r,self.coeffs[r][c])).collect()}
    fn set_coeff(&mut self,r:usize,c:usize,v:Value){self.coeffs[r][c]=v;}
    fn coeff(&self,r:usize,c:usize)->Value{self.coeffs[r][c]}
    fn set_col_lower(&mut self,i:usize,v:Value){self.col_lo[i]=v;}
    fn col_lower(&self,i:usize)->Value{self.col_lo[i]}
    fn set_col_upper(&mut self,i:usize,v:Value){self.col_hi[i]=v;}
    fn col_upper(&self,i:usize)->Value{self.col_hi[i]}
    fn set_row_lower(&mut self,i:usize,v:Value){self.row_lo[i]=v;}
    fn row_lower(&self,i:usize)->Value{self.row_lo[i]}
    fn set_row_upper(&mut self,i:usize,v:Value){self.row_hi[i]=v;}
    fn row_upper(&self,i:usize)->Value{self.row_hi[i]}
    fn set_obj_coeffs(&mut self,expr:&[(usize,Value)]){
        for v in &mut self.obj{*v=0.0;} for &(c,v) in expr{self.obj[c]=v;}}
    fn obj_coeffs(&self)->Vec<(usize,Value)>{
        self.obj.iter().enumerate().filter(|(_,v)|**v!=0.0).map(|(c,&v)|(c,v)).collect()}
    fn set_obj_coeff(&mut self,i:usize,v:Value){self.obj[i]=v;}
    fn obj_coeff(&self,i:usize)->Value{self.obj[i]}
    fn set_sense(&mut self,s:Sense){self.sense=s;}
    fn sense(&self)->Sense{self.sense}
    fn solve(&mut self)->SolveExitStatus{SolveExitStatus::Error} // native call: see soplex.cc port
    fn primal(&self,_i:usize)->Value{0.0}
    fn dual(&self,_i:usize)->Value{0.0}
    fn primal_value(&self)->Value{0.0}
    fn primal_ray(&self,_i:usize)->Value{0.0}
    fn dual_ray(&self,_i:usize)->Value{0.0}
    fn col_status(&self,_i:usize)->VarStatus{VarStatus::Free}
    fn row_status(&self,_i:usize)->VarStatus{VarStatus::Free}
    fn primal_type(&self)->ProblemType{ProblemType::Undefined}
    fn dual_type(&self)->ProblemType{ProblemType::Undefined}
    fn clear(&mut self){*self=Self::new();}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn names(){let mut lp=SoplexLp::new();let c=lp.add_col();
  lp.set_col_name(c,"x");assert_eq!(lp.col_by_name("x"),0);
  assert_eq!(lp.solver_name(),"SoPlex");}}
