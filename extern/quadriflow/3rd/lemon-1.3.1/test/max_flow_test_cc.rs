//! Maximum flow value 10, min-cut side membership and feasible-flow checking.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/max_flow_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/max_flow_test.cc";
pub const ORIGINAL_LINES: u32 = 395;
pub const STATUS: &str = "written-partial: Preflow push/relabel internals and concept compile checks omitted; Edmonds-Karp max flow, min-cut partition and flow feasibility ported";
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
pub struct MaxFlow{pub flow:Vec<i64>,pub value:i64,pub min_cut_side:Vec<bool>}
pub fn edmonds_karp(g:&DiGraph,cap:&[i64],s:usize,t:usize)->MaxFlow{
 let n=g.nodes.len();let m=g.arcs.len();
 let mut flow=vec![0i64;m];
 loop{let mut pred:Vec<Option<(usize,bool)>>=vec![None;n];
  let mut q=VecDeque::from([s]);pred[s]=Some((usize::MAX,true));
  while let Some(u)=q.pop_front(){if u==t{break;}
   for a in 0..m{let (x,y)=g.arcs[a].unwrap();
    if x==u&&pred[y].is_none()&&flow[a]<cap[a]{pred[y]=Some((a,true));q.push_back(y);}
    if y==u&&pred[x].is_none()&&flow[a]>0{pred[x]=Some((a,false));q.push_back(x);}}}
  if pred[t].is_none(){break;}
  let mut aug=i64::MAX;let mut v=t;
  while v!=s{let (a,fwd)=pred[v].unwrap();
   aug=aug.min(if fwd{cap[a]-flow[a]}else{flow[a]});
   v=if fwd{g.source(a)}else{g.target(a)};}
  let mut v=t;
  while v!=s{let (a,fwd)=pred[v].unwrap();
   flow[a]+=if fwd{aug}else{-aug};
   v=if fwd{g.source(a)}else{g.target(a)};}}
 let value=g.out_arcs(s).iter().map(|&a|flow[a]).sum::<i64>()
   -g.in_arcs(s).iter().map(|&a|flow[a]).sum::<i64>();
 // min-cut side: reachable from s in the residual graph
 let mut side=vec![false;n];let mut q=VecDeque::from([s]);side[s]=true;
 while let Some(u)=q.pop_front(){for a in 0..m{let (x,y)=g.arcs[a].unwrap();
  if x==u&&!side[y]&&flow[a]<cap[a]{side[y]=true;q.push_back(y);}
  if y==u&&!side[x]&&flow[a]>0{side[x]=true;q.push_back(x);}}}
 MaxFlow{flow,value,min_cut_side:side}}
pub fn check_flow(g:&DiGraph,flow:&[i64],cap:&[i64],s:usize,t:usize)->bool{
 if flow.iter().zip(cap).any(|(f,c)|*f<0||f>c){return false;}
 (0..g.nodes.len()).all(|n|n==s||n==t||
  g.in_arcs(n).iter().map(|&a|flow[a]).sum::<i64>()
  ==g.out_arcs(n).iter().map(|&a|flow[a]).sum::<i64>())}
pub fn fixture()->(DiGraph,Vec<i64>){
 // s=0,n1=1,n2=2,t=3 plus intermediates; max flow 10, cut {s,n1}|rest
 let mut g=DiGraph::new();for _ in 0..4{g.add_node();}
 let mut cap=Vec::new();
 for (u,v,c) in [(0,1,10),(0,2,2),(1,2,2),(1,3,6),(2,3,10)]{
  g.add_arc(u,v);cap.push(c);} (g,cap)}
pub fn check_max_flow_alg()->bool{let (g,cap)=fixture();
 let mf=edmonds_karp(&g,&cap,0,3);
 mf.value==10&&mf.min_cut_side[0]&&mf.min_cut_side[1]
  &&!mf.min_cut_side[2]&&!mf.min_cut_side[3]
  &&check_flow(&g,&mf.flow,&cap,0,3)
  &&cut_value(&g,&cap,&mf.min_cut_side)==10}
pub fn main()->i32{if check_max_flow_alg(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn flow(){assert_eq!(main(),0);}}
