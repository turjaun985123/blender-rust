//! Suurballe: k disjoint s-t paths of minimum total length, flow feasibility.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/suurballe_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/suurballe_test.cc";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: Suurballe successive-shortest-path potentials internals and LGF fixture (total 510) omitted; k arc-disjoint shortest paths via unit-capacity min-cost flow ported";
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
pub struct Suurballe{pub paths:Vec<Vec<usize>>,pub total_length:i64,
 pub flow:Vec<i64>}
/// k arc-disjoint shortest paths = min-cost flow of value k, unit capacities.
pub fn suurballe(g:&DiGraph,len:&[i64],s:usize,t:usize,k:usize)->Option<Suurballe>{
 let n=g.nodes.len();let m=g.arcs.len();let mut flow=vec![0i64;m];
 for _ in 0..k{
  let mut dist=vec![i64::MAX;n];let mut pred:Vec<Option<(usize,bool)>>=vec![None;n];
  dist[s]=0;let mut q=VecDeque::from([s]);let mut inq=vec![false;n];inq[s]=true;
  while let Some(u)=q.pop_front(){inq[u]=false;
   for a in 0..m{let (x,y)=g.arcs[a].unwrap();
    if x==u&&flow[a]<1&&dist[u]+len[a]<dist[y]{
     dist[y]=dist[u]+len[a];pred[y]=Some((a,true));
     if !inq[y]{q.push_back(y);inq[y]=true;}}
    if y==u&&flow[a]>0&&dist[u]-len[a]<dist[x]{
     dist[x]=dist[u]-len[a];pred[x]=Some((a,false));
     if !inq[x]{q.push_back(x);inq[x]=true;}}}}
  if dist[t]==i64::MAX{return None;}
  let mut v=t;while v!=s{let (a,fwd)=pred[v].unwrap();
   flow[a]+=if fwd{1}else{-1};v=if fwd{g.source(a)}else{g.target(a)};}}
 // decompose unit flow into k paths
 let mut remaining=flow.clone();let mut paths=Vec::new();
 for _ in 0..k{let mut path=Vec::new();let mut v=s;
  while v!=t{let a=g.out_arcs(v).into_iter().find(|&a|remaining[a]>0)?;
   remaining[a]-=1;path.push(a);v=g.target(a);}
  paths.push(path);}
 let total_length=(0..m).map(|a|flow[a]*len[a]).sum();
 Some(Suurballe{paths,total_length,flow})}
pub fn check_flow(g:&DiGraph,flow:&[i64],s:usize,t:usize,k:i64)->bool{
 (0..g.nodes.len()).all(|n|{
  let bal=g.out_arcs(n).iter().map(|&a|flow[a]).sum::<i64>()
        -g.in_arcs(n).iter().map(|&a|flow[a]).sum::<i64>();
  bal==if n==s{k}else if n==t{-k}else{0}})}
pub fn check_path(g:&DiGraph,path:&[usize],s:usize,t:usize)->bool{
 !path.is_empty()&&g.source(path[0])==s&&g.target(*path.last().unwrap())==t
 &&path.windows(2).all(|w|g.target(w[0])==g.source(w[1]))}
pub fn main()->i32{
 let mut g=DiGraph::new();for _ in 0..6{g.add_node();}
 let mut len=Vec::new();
 // two disjoint routes 0-1-3-5 (len 6) and 0-2-4-5 (len 9), plus cross arcs
 for (u,v,c) in [(0,1,2),(1,3,2),(3,5,2),(0,2,3),(2,4,3),(4,5,3),
                 (1,4,1),(2,3,1),(0,5,100)]{
  g.add_arc(u,v);len.push(c);}
 match suurballe(&g,&len,0,5,2){
  Some(r)=>if r.paths.len()==2&&check_flow(&g,&r.flow,0,5,2)
    &&r.paths.iter().all(|p|check_path(&g,p,0,5))
    &&r.total_length<=15{0}else{1},
  None=>1}}
#[cfg(test)]mod tests{use super::*;#[test]fn suurballe_test(){assert_eq!(main(),0);}}
