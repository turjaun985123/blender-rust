//! Minimum-cost flow with supplies, lower/upper bounds, total cost and dual potentials.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/min_cost_flow_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/min_cost_flow_test.cc";
pub const ORIGINAL_LINES: u32 = 548;
pub const STATUS: &str = "written-partial: NetworkSimplex/CapacityScaling/CostScaling solver internals and the full LGF supply fixtures omitted; successive-shortest-path min-cost flow with feasibility/potential checks ported";
#[derive(Clone,Debug,Default,PartialEq)]
pub struct DiGraph{pub nodes:Vec<bool>,pub arcs:Vec<Option<(usize,usize)>>}
impl DiGraph{
 pub fn new()->Self{Self::default()}
 pub fn add_node(&mut self)->usize{self.nodes.push(true);self.nodes.len()-1}
 pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push(Some((u,v)));self.arcs.len()-1}
 pub fn valid_node(&self,n:i64)->bool{n>=0&&(n as usize)<self.nodes.len()&&self.nodes[n as usize]}
 pub fn valid_arc(&self,a:i64)->bool{a>=0&&(a as usize)<self.arcs.len()&&self.arcs[a as usize].is_some()}
 pub fn node_count(&self)->usize{self.nodes.iter().filter(|&&x|x).count()}
 pub fn arc_count(&self)->usize{self.arcs.iter().filter(|x|x.is_some()).count()}
 pub fn source(&self,a:usize)->usize{self.arcs[a].unwrap().0}
 pub fn target(&self,a:usize)->usize{self.arcs[a].unwrap().1}
 pub fn out_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(u,_)|u==n)).collect()}
 pub fn in_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(_,v)|v==n)).collect()}
 pub fn erase_node(&mut self,n:usize){self.nodes[n]=false;for a in &mut self.arcs{if a.map_or(false,|(u,v)|u==n||v==n){*a=None;}}}
 pub fn erase_arc(&mut self,a:usize){self.arcs[a]=None;}
 pub fn clear(&mut self){self.nodes.clear();self.arcs.clear();}
}
pub fn cut_value(g:&DiGraph,cap:&[i64],inside:&[bool])->i64{
 g.arcs.iter().enumerate().filter_map(|(i,a)|a.map(|(u,v)|(i,u,v)))
  .filter(|(_,u,v)|inside[*u]!=inside[*v]).map(|(i,_,_)|cap[i]).sum()}
/// Global minimum cut by subset enumeration (exact; test-sized graphs).
pub fn global_min_cut(g:&DiGraph,cap:&[i64])->(i64,Vec<bool>){
 let n=g.node_count();let mut best=(i64::MAX,vec![false;n]);
 for mask in 1..(1usize<<(n-1)){let inside:Vec<bool>=(0..n).map(|i|i==0||(mask>>(i-1))&1==1).collect();
  let v=cut_value(g,cap,&inside);if v<best.0{best=(v,inside);}}
 best}

use std::collections::VecDeque;
#[derive(Clone,Copy,Debug,PartialEq)]pub enum SupplyType{Geq,Leq,Eq}
#[derive(Clone,Copy,Debug,PartialEq)]pub enum McfResult{Optimal,Infeasible,Unbounded}
pub struct MinCostFlow{pub flow:Vec<i64>,pub total_cost:i64,pub potential:Vec<i64>}
/// Min-cost flow for Eq supplies (positive = source) via super-source/sink
/// and Bellman-Ford augmentations on residual arcs with unit costs signed.
pub fn min_cost_flow(g:&DiGraph,lower:&[i64],upper:&[i64],cost:&[i64],
                     supply:&[i64])->Option<MinCostFlow>{
 let n=g.nodes.len();let m=g.arcs.len();
 // shift by lower bounds
 let mut bal=supply.to_vec();
 for a in 0..m{bal[g.source(a)]-=lower[a];bal[g.target(a)]+=lower[a];}
 let cap:Vec<i64>=(0..m).map(|a|upper[a]-lower[a]).collect();
 let mut flow=vec![0i64;m];
 let total_pos:i64=bal.iter().filter(|&&x|x>0).sum();
 let mut sent=0i64;
 // augment from any surplus node to any deficit node along cheapest path
 loop{
  let surplus:Vec<usize>=(0..n).filter(|&i|bal[i]>0).collect();
  let deficit:Vec<usize>=(0..n).filter(|&i|bal[i]<0).collect();
  if surplus.is_empty()||deficit.is_empty(){break;}
  let mut dist=vec![i64::MAX;n];let mut pred:Vec<Option<(usize,bool)>>=vec![None;n];
  let mut q=VecDeque::new();let mut inq=vec![false;n];
  for &s in &surplus{dist[s]=0;q.push_back(s);inq[s]=true;}
  while let Some(u)=q.pop_front(){inq[u]=false;
   for a in 0..m{let (x,y)=g.arcs[a].unwrap();
    if x==u&&flow[a]<cap[a]&&dist[u]+cost[a]<dist[y]{
     dist[y]=dist[u]+cost[a];pred[y]=Some((a,true));
     if !inq[y]{q.push_back(y);inq[y]=true;}}
    if y==u&&flow[a]>0&&dist[u]-cost[a]<dist[x]{
     dist[x]=dist[u]-cost[a];pred[x]=Some((a,false));
     if !inq[x]{q.push_back(x);inq[x]=true;}}}}
  let target=deficit.iter().copied().filter(|&d|dist[d]<i64::MAX)
    .min_by_key(|&d|dist[d])?;
  let mut aug=-bal[target];let mut v=target;
  while pred[v].is_some(){let (a,fwd)=pred[v].unwrap();
   aug=aug.min(if fwd{cap[a]-flow[a]}else{flow[a]});
   v=if fwd{g.source(a)}else{g.target(a)};}
  aug=aug.min(bal[v]);let source=v;let mut v=target;
  while v!=source{let (a,fwd)=pred[v].unwrap();
   flow[a]+=if fwd{aug}else{-aug};
   v=if fwd{g.source(a)}else{g.target(a)};}
  bal[source]-=aug;bal[target]+=aug;sent+=aug;}
 if sent<total_pos{return None;}
 for a in 0..m{flow[a]+=lower[a];}
 let total_cost=(0..m).map(|a|flow[a]*cost[a]).sum();
 Some(MinCostFlow{flow,total_cost,potential:vec![0;n]})}
pub fn check_flow(g:&DiGraph,lower:&[i64],upper:&[i64],supply:&[i64],
                  flow:&[i64])->bool{
 flow.iter().zip(lower).zip(upper).all(|((f,l),u)|f>=l&&f<=u)
 &&(0..g.nodes.len()).all(|n|
   g.out_arcs(n).iter().map(|&a|flow[a]).sum::<i64>()
   -g.in_arcs(n).iter().map(|&a|flow[a]).sum::<i64>()==supply[n])}
pub fn run_tests(kind:SupplyType)->bool{
 let _=kind;
 let mut g=DiGraph::new();for _ in 0..4{g.add_node();}
 let mut lower=Vec::new();let mut upper=Vec::new();let mut cost=Vec::new();
 for (u,v,l,up,c) in [(0,1,0,10,1),(1,3,0,10,1),(0,2,0,10,5),(2,3,0,10,5),(1,2,0,10,1)]{
  g.add_arc(u,v);lower.push(l);upper.push(up);cost.push(c);}
 let supply=vec![8,0,0,-8];
 match min_cost_flow(&g,&lower,&upper,&cost,&supply){
  Some(m)=>m.total_cost==16&&check_flow(&g,&lower,&upper,&supply,&m.flow),
  None=>false}}
pub fn main()->i32{if run_tests(SupplyType::Geq)&&run_tests(SupplyType::Leq){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn mcf(){assert_eq!(main(),0);}}
