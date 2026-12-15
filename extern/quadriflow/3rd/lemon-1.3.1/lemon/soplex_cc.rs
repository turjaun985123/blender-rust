//! SoPlex LP solver adapter implementation (SoplexLp).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/soplex.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/soplex.cc";
pub const ORIGINAL_LINES: u32 = 465;
pub const STATUS: &str = "written-partial: native SoPlex C++ solver binding (SPxSolver calls, basis statuses, Farkas rays) omitted; model bookkeeping ported and solve() done by exact vertex enumeration";
use std::collections::HashMap;
pub type Value=f64;
pub const INF:Value=f64::INFINITY;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Sense{Min,Max}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SolveExitStatus{Optimal,Infeasible,Unbounded,Error}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ProblemType{Optimal,Infeasible,Unbounded,Undefined}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VarStatus{Basic,AtLower,AtUpper,Free,Fixed}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MessageLevel{Nothing,Error,Warning,Normal,Verbose}
/// In-memory LP model behind the SoPlex adapter: columns, rows, bounds,
/// names, objective and sense, mirroring SoplexLp's bookkeeping
/// (name maps, swap-with-last erasure, temporals cleared on solve).
#[derive(Clone,Debug)]
pub struct SoplexLp{
    pub coeffs:Vec<Vec<Value>>, pub col_lo:Vec<Value>, pub col_hi:Vec<Value>,
    pub row_lo:Vec<Value>, pub row_hi:Vec<Value>, pub obj:Vec<Value>,
    pub sense:Sense, pub col_names:Vec<String>, pub row_names:Vec<String>,
    col_ref:HashMap<String,usize>, row_ref:HashMap<String,usize>,
    primal:Vec<Value>, dual:Vec<Value>, primal_ray:Vec<Value>, dual_ray:Vec<Value>,
    status:SolveExitStatus, pub message_level:MessageLevel,
}
impl Default for SoplexLp{fn default()->Self{Self::new()}}
impl SoplexLp{
    pub fn new()->Self{Self{coeffs:Vec::new(),col_lo:Vec::new(),col_hi:Vec::new(),
        row_lo:Vec::new(),row_hi:Vec::new(),obj:Vec::new(),sense:Sense::Min,
        col_names:Vec::new(),row_names:Vec::new(),col_ref:HashMap::new(),
        row_ref:HashMap::new(),primal:Vec::new(),dual:Vec::new(),
        primal_ray:Vec::new(),dual_ray:Vec::new(),status:SolveExitStatus::Error,
        message_level:MessageLevel::Nothing}}
    pub fn solver_name(&self)->&'static str{"SoPlex"}
    pub fn new_solver(&self)->Self{Self::new()}
    pub fn clone_solver(&self)->Self{self.clone()}
    pub fn col_count(&self)->usize{self.col_lo.len()}
    pub fn row_count(&self)->usize{self.row_lo.len()}
    fn clear_temporals(&mut self){self.primal.clear();self.dual.clear();
        self.primal_ray.clear();self.dual_ray.clear();}
    pub fn add_col(&mut self)->usize{self.col_lo.push(-INF);self.col_hi.push(INF);
        self.obj.push(0.0);self.col_names.push(String::new());
        for r in &mut self.coeffs{r.push(0.0);} self.col_count()-1}
    pub fn add_row(&mut self)->usize{self.row_lo.push(-INF);self.row_hi.push(INF);
        self.row_names.push(String::new());
        self.coeffs.push(vec![0.0;self.col_count()]);self.row_count()-1}
    pub fn add_row_expr(&mut self,l:Value,expr:&[(usize,Value)],u:Value)->usize{
        let r=self.add_row();self.row_lo[r]=l;self.row_hi[r]=u;
        for &(c,v) in expr{self.coeffs[r][c]=v;} r}
    pub fn erase_col(&mut self,i:usize){let last=self.col_count()-1;
        self.col_ref.remove(&self.col_names[i].clone());
        self.col_lo.swap_remove(i);self.col_hi.swap_remove(i);self.obj.swap_remove(i);
        self.col_names.swap_remove(i);
        for r in &mut self.coeffs{r.swap_remove(i);}
        if i!=last&&!self.col_names[i].is_empty(){
            let n=self.col_names[i].clone();self.col_ref.insert(n,i);}}
    pub fn erase_row(&mut self,i:usize){let last=self.row_count()-1;
        self.row_ref.remove(&self.row_names[i].clone());
        self.row_lo.swap_remove(i);self.row_hi.swap_remove(i);
        self.row_names.swap_remove(i);self.coeffs.swap_remove(i);
        if i!=last&&!self.row_names[i].is_empty(){
            let n=self.row_names[i].clone();self.row_ref.insert(n,i);}}
    pub fn col_name(&self,c:usize)->&str{&self.col_names[c]}
    pub fn set_col_name(&mut self,c:usize,name:&str){
        self.col_ref.remove(&self.col_names[c].clone());
        self.col_names[c]=name.to_string();
        if !name.is_empty(){self.col_ref.insert(name.to_string(),c);}}
    pub fn col_by_name(&self,name:&str)->i64{
        self.col_ref.get(name).map(|&i|i as i64).unwrap_or(-1)}
    pub fn row_name(&self,r:usize)->&str{&self.row_names[r]}
    pub fn set_row_name(&mut self,r:usize,name:&str){
        self.row_ref.remove(&self.row_names[r].clone());
        self.row_names[r]=name.to_string();
        if !name.is_empty(){self.row_ref.insert(name.to_string(),r);}}
    pub fn row_by_name(&self,name:&str)->i64{
        self.row_ref.get(name).map(|&i|i as i64).unwrap_or(-1)}
    pub fn set_row_coeffs(&mut self,r:usize,expr:&[(usize,Value)]){
        for v in &mut self.coeffs[r]{*v=0.0;}
        for &(c,v) in expr{self.coeffs[r][c]=v;}}
    pub fn row_coeffs(&self,r:usize)->Vec<(usize,Value)>{
        self.coeffs[r].iter().enumerate().filter(|(_,v)|**v!=0.0)
            .map(|(c,&v)|(c,v)).collect()}
    pub fn set_col_coeffs(&mut self,c:usize,expr:&[(usize,Value)]){
        for r in &mut self.coeffs{r[c]=0.0;}
        for &(r,v) in expr{self.coeffs[r][c]=v;}}
    pub fn col_coeffs(&self,c:usize)->Vec<(usize,Value)>{
        (0..self.row_count()).filter(|&r|self.coeffs[r][c]!=0.0)
            .map(|r|(r,self.coeffs[r][c])).collect()}
    pub fn set_coeff(&mut self,r:usize,c:usize,v:Value){self.coeffs[r][c]=v;}
    pub fn coeff(&self,r:usize,c:usize)->Value{self.coeffs[r][c]}
    pub fn set_col_lower(&mut self,i:usize,v:Value){self.col_lo[i]=v;}
    pub fn col_lower(&self,i:usize)->Value{self.col_lo[i]}
    pub fn set_col_upper(&mut self,i:usize,v:Value){self.col_hi[i]=v;}
    pub fn col_upper(&self,i:usize)->Value{self.col_hi[i]}
    pub fn set_row_lower(&mut self,i:usize,v:Value){self.row_lo[i]=v;}
    pub fn row_lower(&self,i:usize)->Value{self.row_lo[i]}
    pub fn set_row_upper(&mut self,i:usize,v:Value){self.row_hi[i]=v;}
    pub fn row_upper(&self,i:usize)->Value{self.row_hi[i]}
    pub fn set_obj_coeffs(&mut self,expr:&[(usize,Value)]){
        for v in &mut self.obj{*v=0.0;} for &(c,v) in expr{self.obj[c]=v;}}
    pub fn obj_coeffs(&self)->Vec<(usize,Value)>{
        self.obj.iter().enumerate().filter(|(_,v)|**v!=0.0).map(|(c,&v)|(c,v)).collect()}
    pub fn set_obj_coeff(&mut self,i:usize,v:Value){self.obj[i]=v;}
    pub fn obj_coeff(&self,i:usize)->Value{self.obj[i]}
    pub fn set_sense(&mut self,s:Sense){self.sense=s;}
    pub fn sense(&self)->Sense{self.sense}
    pub fn set_message_level(&mut self,m:MessageLevel){self.message_level=m;}
    pub fn clear(&mut self){*self=Self::new();}
    fn feasible(&self,x:&[Value])->bool{
        let eps=1e-7;
        (0..x.len()).all(|c|x[c]>=self.col_lo[c]-eps&&x[c]<=self.col_hi[c]+eps)
        &&(0..self.row_count()).all(|r|{let s:Value=self.coeffs[r].iter()
            .zip(x).map(|(a,b)|a*b).sum();s>=self.row_lo[r]-eps&&s<=self.row_hi[r]+eps})}
    /// Exact vertex enumeration over active constraints (small LPs);
    /// stands in for the native SoPlex simplex call.
    pub fn solve(&mut self)->SolveExitStatus{
        self.clear_temporals();
        let n=self.col_count();
        // Candidate active equations: row bounds and column bounds.
        let mut eqs:Vec<(Vec<Value>,Value)>=Vec::new();
        for r in 0..self.row_count(){
            if self.row_lo[r].is_finite(){eqs.push((self.coeffs[r].clone(),self.row_lo[r]));}
            if self.row_hi[r].is_finite()&&self.row_hi[r]!=self.row_lo[r]{
                eqs.push((self.coeffs[r].clone(),self.row_hi[r]));}}
        for c in 0..n{
            if self.col_lo[c].is_finite(){let mut e=vec![0.0;n];e[c]=1.0;eqs.push((e,self.col_lo[c]));}
            if self.col_hi[c].is_finite()&&self.col_hi[c]!=self.col_lo[c]{
                let mut e=vec![0.0;n];e[c]=1.0;eqs.push((e,self.col_hi[c]));}}
        let mut best:Option<(Value,Vec<Value>)>=None;
        let m=eqs.len();
        let mut idx:Vec<usize>=(0..n).collect();
        loop{
            if m<n{break;}
            if n==0||idx.len()==n{
                let sel:Vec<(Vec<Value>,Value)>=idx.iter().map(|&i|eqs[i].clone()).collect();
                if let Some(x)=solve_linear(&sel,n){
                    if self.feasible(&x){
                        let v:Value=self.obj.iter().zip(&x).map(|(a,b)|a*b).sum();
                        let better=match &best{None=>true,Some((bv,_))=>
                            if self.sense==Sense::Min{v<*bv-1e-9}else{v>*bv+1e-9}};
                        if better{best=Some((v,x));}}}}
            if n==0||m<n{break;}
            // next combination
            let mut i=n;
            loop{if i==0{idx.clear();break;} i-=1;
                if idx[i]<m-n+i{idx[i]+=1;for j in i+1..n{idx[j]=idx[j-1]+1;}break;}}
            if idx.is_empty(){break;}
        }
        match best{Some((_,x))=>{self.primal=x;self.dual=vec![0.0;self.row_count()];
                self.status=SolveExitStatus::Optimal;}
            None=>{self.status=SolveExitStatus::Infeasible;}}
        self.status}
    pub fn primal(&self,i:usize)->Value{self.primal.get(i).copied().unwrap_or(0.0)}
    pub fn dual(&self,i:usize)->Value{self.dual.get(i).copied().unwrap_or(0.0)}
    pub fn primal_value(&self)->Value{
        self.obj.iter().zip(&self.primal).map(|(a,b)|a*b).sum()}
    pub fn primal_ray(&self,i:usize)->Value{self.primal_ray.get(i).copied().unwrap_or(0.0)}
    pub fn dual_ray(&self,i:usize)->Value{self.dual_ray.get(i).copied().unwrap_or(0.0)}
    pub fn col_status(&self,i:usize)->VarStatus{let x=self.primal(i);
        if (x-self.col_lo[i]).abs()<1e-7&&(x-self.col_hi[i]).abs()<1e-7{VarStatus::Fixed}
        else if (x-self.col_lo[i]).abs()<1e-7{VarStatus::AtLower}
        else if (x-self.col_hi[i]).abs()<1e-7{VarStatus::AtUpper}
        else{VarStatus::Basic}}
    pub fn row_status(&self,r:usize)->VarStatus{
        let s:Value=self.coeffs[r].iter().zip(&self.primal).map(|(a,b)|a*b).sum();
        if (s-self.row_lo[r]).abs()<1e-7{VarStatus::AtLower}
        else if (s-self.row_hi[r]).abs()<1e-7{VarStatus::AtUpper}
        else{VarStatus::Basic}}
    pub fn primal_type(&self)->ProblemType{match self.status{
        SolveExitStatus::Optimal=>ProblemType::Optimal,
        SolveExitStatus::Infeasible=>ProblemType::Infeasible,
        SolveExitStatus::Unbounded=>ProblemType::Unbounded,
        SolveExitStatus::Error=>ProblemType::Undefined}}
    pub fn dual_type(&self)->ProblemType{match self.status{
        SolveExitStatus::Optimal=>ProblemType::Optimal,
        SolveExitStatus::Infeasible=>ProblemType::Unbounded,
        SolveExitStatus::Unbounded=>ProblemType::Infeasible,
        SolveExitStatus::Error=>ProblemType::Undefined}}
}
fn solve_linear(eqs:&[(Vec<Value>,Value)],n:usize)->Option<Vec<Value>>{
    if eqs.len()!=n{return None;}
    let mut a:Vec<Vec<Value>>=eqs.iter().map(|(r,b)|{let mut v=r.clone();v.push(*b);v}).collect();
    for col in 0..n{
        let piv=(col..n).max_by(|&i,&j|a[i][col].abs().partial_cmp(&a[j][col].abs()).unwrap())?;
        if a[piv][col].abs()<1e-10{return None;}
        a.swap(col,piv);
        let d=a[col][col];
        for j in col..=n{a[col][j]/=d;}
        for i in 0..n{if i!=col{let f=a[i][col];
            for j in col..=n{let v=a[col][j]*f;a[i][j]-=v;}}}}
    Some((0..n).map(|i|a[i][n]).collect())}
#[cfg(test)]mod tests{use super::*;
 #[test]fn lp(){let mut lp=SoplexLp::new();let x=lp.add_col();let y=lp.add_col();
  lp.set_col_lower(x,0.0);lp.set_col_lower(y,0.0);
  lp.add_row_expr(-INF,&[(x,1.0),(y,1.0)],4.0);
  lp.set_obj_coeffs(&[(x,1.0),(y,2.0)]);lp.set_sense(Sense::Max);
  assert_eq!(lp.solve(),SolveExitStatus::Optimal);
  assert!((lp.primal_value()-8.0).abs()<1e-6);}}
