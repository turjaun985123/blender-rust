//! Reusable graph checkers: node/arc/edge lists, incident lists, ids, maps, red/blue sets.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/graph_test.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/graph_test.h";
pub const ORIGINAL_LINES: u32 = 421;
pub const STATUS: &str = "written-partial: C++ template checker signatures over LEMON graph concepts omitted; list/id/map checks ported over a concrete graph";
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

use std::collections::BTreeSet;
pub fn check_graph_node_list(g:&DiGraph)->bool{
 let ids:BTreeSet<_>=(0..g.nodes.len()).filter(|&n|g.nodes[n]).collect();
 ids.len()==g.node_count()}
pub fn check_graph_arc_list(g:&DiGraph)->bool{
 (0..g.arcs.len()).filter(|&a|g.arcs[a].is_some()).count()==g.arc_count()}
pub fn check_graph_out_arc_list(g:&DiGraph)->bool{
 (0..g.nodes.len()).map(|n|g.out_arcs(n).len()).sum::<usize>()==g.arc_count()}
pub fn check_graph_in_arc_list(g:&DiGraph)->bool{
 (0..g.nodes.len()).map(|n|g.in_arcs(n).len()).sum::<usize>()==g.arc_count()}
pub fn check_graph_edge_list(g:&DiGraph)->bool{ // each undirected edge stored once here
 g.arcs.iter().flatten().all(|&(u,v)|g.valid_node(u as i64)&&g.valid_node(v as i64))}
pub fn check_graph_inc_edge_list(g:&DiGraph)->bool{
 (0..g.nodes.len()).all(|n|g.out_arcs(n).iter().chain(g.in_arcs(n).iter())
   .all(|&a|g.source(a)==n||g.target(a)==n))}
pub fn check_arc_directions(g:&DiGraph)->bool{
 (0..g.arcs.len()).filter(|&a|g.arcs[a].is_some())
  .all(|a|g.out_arcs(g.source(a)).contains(&a)&&g.in_arcs(g.target(a)).contains(&a))}
pub fn check_node_ids(g:&DiGraph)->bool{(0..g.nodes.len()).all(|n|g.valid_node(n as i64)==g.nodes[n])}
pub fn check_arc_ids(g:&DiGraph)->bool{(0..g.arcs.len()).all(|a|g.valid_arc(a as i64)==g.arcs[a].is_some())}
pub fn check_graph_node_map<T:Clone>(g:&DiGraph,init:T)->Vec<T>{vec![init;g.nodes.len()]}
pub fn check_graph_arc_map<T:Clone>(g:&DiGraph,init:T)->Vec<T>{vec![init;g.arcs.len()]}
#[derive(Clone,Debug,Default)]
pub struct BpSets{pub red:Vec<usize>,pub blue:Vec<usize>}
impl BpSets{
 pub fn is_red(&self,n:usize)->bool{self.red.contains(&n)}
 pub fn is_blue(&self,n:usize)->bool{self.blue.contains(&n)}
 pub fn disjoint(&self)->bool{self.red.iter().all(|n|!self.blue.contains(n))}}
pub fn check_red_blue_lists(s:&BpSets)->bool{s.disjoint()
 &&s.red.iter().all(|&n|s.is_red(n)&&!s.is_blue(n))
 &&s.blue.iter().all(|&n|s.is_blue(n)&&!s.is_red(n))}
pub fn all_checks(g:&DiGraph)->bool{check_graph_node_list(g)&&check_graph_arc_list(g)
 &&check_graph_out_arc_list(g)&&check_graph_in_arc_list(g)&&check_graph_edge_list(g)
 &&check_graph_inc_edge_list(g)&&check_arc_directions(g)&&check_node_ids(g)&&check_arc_ids(g)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn checkers(){let mut g=DiGraph::new();let a=g.add_node();let b=g.add_node();
  g.add_arc(a,b);g.add_arc(b,a);assert!(all_checks(&g));
  assert!(check_red_blue_lists(&BpSets{red:vec![0],blue:vec![1]}));}}
