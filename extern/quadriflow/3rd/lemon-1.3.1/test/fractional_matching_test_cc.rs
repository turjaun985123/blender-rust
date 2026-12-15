//! Fractional matching tests: max, weighted, perfect variants.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/fractional_matching_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/fractional_matching_test.cc";
pub const ORIGINAL_LINES: u32 = 527;
pub const STATUS: &str = "written-partial: LEMON MaxFractionalMatching traits/duals and large-graph algorithm omitted; exact LP vertex enumeration for max/weighted/perfect fractional matching ported";
/// Fractional matching (lemon/fractional_matching.h): values in [0,1]
/// per edge, node sums <= 1 (= 1 for perfect). Solved exactly here by
/// LP vertex enumeration over the matching polytope constraints.
#[derive(Clone,Debug)]
pub struct FractionalMatching{
    pub node_num:usize,pub edges:Vec<(usize,usize)>,pub weight:Vec<f64>,
    pub value:Vec<f64>,pub perfect:bool}
impl FractionalMatching{
    pub fn new(node_num:usize,edges:Vec<(usize,usize)>,weight:Vec<f64>,
               perfect:bool)->Self{
        let m=edges.len();
        Self{node_num,edges,weight,value:vec![0.0;m],perfect}}
    fn feasible(&self,x:&[f64])->bool{
        let eps=1e-7;
        if x.iter().any(|&v|v<-eps||v>1.0+eps){return false;}
        let mut sum=vec![0.0;self.node_num];
        for (e,&(u,v)) in self.edges.iter().enumerate(){
            sum[u]+=x[e];sum[v]+=x[e];}
        sum.iter().all(|&s|if self.perfect{(s-1.0).abs()<=1e-6}
            else{s<=1.0+eps})}
    pub fn run(&mut self)->bool{
        let m=self.edges.len();
        // active-set candidates: x_e=0, x_e=1, node sum=1
        let mut eqs:Vec<(Vec<f64>,f64)>=Vec::new();
        for e in 0..m{
            let mut r=vec![0.0;m];r[e]=1.0;eqs.push((r.clone(),0.0));
            eqs.push((r,1.0));}
        for n in 0..self.node_num{
            let mut r=vec![0.0;m];
            for (e,&(u,v)) in self.edges.iter().enumerate(){
                if u==n||v==n{r[e]=1.0;}}
            eqs.push((r,1.0));}
        let mut best:Option<(f64,Vec<f64>)>=None;
        let total=eqs.len();
        let mut idx:Vec<usize>=(0..m).collect();
        loop{
            let sel:Vec<(Vec<f64>,f64)>=
                idx.iter().map(|&i|eqs[i].clone()).collect();
            if let Some(x)=solve_linear(&sel,m){
                if self.feasible(&x){
                    let obj:f64=self.weight.iter().zip(&x)
                        .map(|(w,v)|w*v).sum();
                    if best.as_ref().map_or(true,|(b,_)|obj>*b+1e-9){
                        best=Some((obj,x));}}}
            if m==0||total<m{break;}
            let mut i=m;
            loop{if i==0{idx.clear();break;} i-=1;
                if idx[i]<total-m+i{idx[i]+=1;
                    for j in i+1..m{idx[j]=idx[j-1]+1;}break;}}
            if idx.is_empty(){break;}}
        match best{Some((_,x))=>{self.value=x;true}None=>false}}
    pub fn matching_value(&self)->f64{
        self.weight.iter().zip(&self.value).map(|(w,v)|w*v).sum()}
    pub fn matching_size(&self)->f64{self.value.iter().sum()}
    pub fn edge_value(&self,e:usize)->f64{self.value[e]}
    pub fn node_value(&self,n:usize)->f64{
        self.edges.iter().enumerate()
            .filter(|(_,&(u,v))|u==n||v==n)
            .map(|(e,_)|self.value[e]).sum()}
}
fn solve_linear(eqs:&[(Vec<f64>,f64)],n:usize)->Option<Vec<f64>>{
    if eqs.len()!=n{return None;}
    let mut a:Vec<Vec<f64>>=eqs.iter()
        .map(|(r,b)|{let mut v=r.clone();v.push(*b);v}).collect();
    for col in 0..n{
        let piv=(col..n).max_by(|&i,&j|
            a[i][col].abs().partial_cmp(&a[j][col].abs()).unwrap())?;
        if a[piv][col].abs()<1e-10{return None;}
        a.swap(col,piv);
        let d=a[col][col];
        for j in col..=n{a[col][j]/=d;}
        for i in 0..n{if i!=col{let f=a[i][col];
            for j in col..=n{let v=a[col][j]*f;a[i][j]-=v;}}}}
    Some((0..n).map(|i|a[i][n]).collect())}
fn approx(a:f64,b:f64)->bool{(a-b).abs()<1e-6}
pub fn check_max_fractional_matching_compile()->bool{
    let mut fm=FractionalMatching::new(2,vec![(0,1)],vec![1.0],false);
    fm.run()&&approx(fm.matching_size(),1.0)}
pub fn check_max_weighted_fractional_matching_compile()->bool{
    check_weighted_fractional_matching()}
pub fn check_max_weighted_perfect_fractional_matching_compile()->bool{
    check_weighted_perfect_fractional_matching()}
pub fn check_fractional_matching()->bool{
    // triangle: fractional size 1.5 (all edges 1/2), integral would be 1
    let mut fm=FractionalMatching::new(3,
        vec![(0,1),(1,2),(2,0)],vec![1.0;3],false);
    fm.run()&&approx(fm.matching_size(),1.5)
        &&(0..3).all(|n|fm.node_value(n)<=1.0+1e-6)}
pub fn check_perfect_fractional_matching()->bool{
    let mut fm=FractionalMatching::new(3,
        vec![(0,1),(1,2),(2,0)],vec![1.0;3],true);
    fm.run()&&(0..3).all(|n|approx(fm.node_value(n),1.0))}
pub fn check_weighted_fractional_matching()->bool{
    // path 0-1 (w=3), 1-2 (w=1): take first edge fully
    let mut fm=FractionalMatching::new(3,
        vec![(0,1),(1,2)],vec![3.0,1.0],false);
    fm.run()&&approx(fm.matching_value(),3.0)&&approx(fm.edge_value(0),1.0)}
pub fn check_weighted_perfect_fractional_matching()->bool{
    // square cycle, alternating weights 5,1,5,1: perfect value 10
    let mut fm=FractionalMatching::new(4,
        vec![(0,1),(1,2),(2,3),(3,0)],vec![5.0,1.0,5.0,1.0],true);
    fm.run()&&approx(fm.matching_value(),10.0)
        &&(0..4).all(|n|approx(fm.node_value(n),1.0))}
pub fn main()->i32{if check_max_fractional_matching_compile()
    &&check_max_weighted_fractional_matching_compile()
    &&check_max_weighted_perfect_fractional_matching_compile()
    &&check_fractional_matching()&&check_perfect_fractional_matching()
    &&check_weighted_fractional_matching()
    &&check_weighted_perfect_fractional_matching(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn frac(){assert_eq!(main(),0);}}
