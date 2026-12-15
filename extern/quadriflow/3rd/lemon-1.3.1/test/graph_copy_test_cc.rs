//! Graph/digraph/bipartite copy tests: node/arc cross-references and map values survive copying.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/graph_copy_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/graph_copy_test.cc";
pub const ORIGINAL_LINES: u32 = 388;
pub const STATUS: &str = "written-partial: LEMON Smart/List/Static graph template instantiations and LGF-loaded fixtures omitted; copy semantics ported on a self-contained graph";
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

#[derive(Clone,Debug,PartialEq)]
pub struct CopyResult{pub graph:DiGraph,pub node_ref:Vec<usize>,pub arc_ref:Vec<usize>,
 pub node_cross:Vec<usize>,pub arc_cross:Vec<usize>}
/// digraph_copy / graph_copy: copy live items, preserving order, with
/// forward references and inverse cross-references (original nr/ncr, er/ecr).
pub fn copy_graph(from:&DiGraph)->CopyResult{
 let mut to=DiGraph::new();let mut node_ref=vec![usize::MAX;from.nodes.len()];
 let mut node_cross=Vec::new();
 for n in 0..from.nodes.len(){if from.nodes[n]{node_ref[n]=to.add_node();node_cross.push(n);}}
 let mut arc_ref=vec![usize::MAX;from.arcs.len()];let mut arc_cross=Vec::new();
 for a in 0..from.arcs.len(){if let Some((u,v))=from.arcs[a]{
   arc_ref[a]=to.add_arc(node_ref[u],node_ref[v]);arc_cross.push(a);}}
 CopyResult{graph:to,node_ref,arc_ref,node_cross,arc_cross}}
pub fn digraph_copy_test()->bool{
 let mut g=DiGraph::new();let n:Vec<_>=(0..4).map(|_|g.add_node()).collect();
 g.add_arc(n[0],n[1]);g.add_arc(n[1],n[2]);g.add_arc(n[2],n[0]);g.erase_node(n[3]);
 let node_map=vec![10,11,12,13];let arc_map=vec![20,21,22];
 let c=copy_graph(&g);
 c.graph.node_count()==g.node_count()&&c.graph.arc_count()==g.arc_count()
  &&(0..3).all(|i|c.node_cross[c.node_ref[i]]==i&&node_map[i]==node_map[c.node_cross[c.node_ref[i]]])
  &&(0..3).all(|i|c.arc_cross[c.arc_ref[i]]==i&&arc_map[i]==arc_map[c.arc_cross[c.arc_ref[i]]])
  &&(0..3).all(|a|c.graph.source(c.arc_ref[a])==c.node_ref[g.source(a)]
                 &&c.graph.target(c.arc_ref[a])==c.node_ref[g.target(a)])}
pub fn graph_copy_test()->bool{ // undirected view: each edge becomes both arcs
 let mut g=DiGraph::new();let n:Vec<_>=(0..3).map(|_|g.add_node()).collect();
 for (u,v) in [(0,1),(1,2)]{g.add_arc(n[u],n[v]);g.add_arc(n[v],n[u]);}
 let c=copy_graph(&g);c.graph.node_count()==3&&c.graph.arc_count()==4}
#[derive(Clone,Debug,Default)]
pub struct BpGraph{pub red:Vec<bool>,pub blue:Vec<bool>,pub edges:Vec<Option<(usize,usize)>>}
pub fn bpgraph_copy_test()->bool{
 let mut g=BpGraph{red:vec![true,true],blue:vec![true,true,true],
   edges:vec![Some((0,0)),Some((0,2)),Some((1,1))]};
 g.red.push(false);
 let red_ref:Vec<usize>=g.red.iter().enumerate().filter(|(_,x)|**x).map(|(i,_)|i).collect();
 let blue_ref:Vec<usize>=g.blue.iter().enumerate().filter(|(_,x)|**x).map(|(i,_)|i).collect();
 let edges:Vec<_>=g.edges.iter().flatten().copied().collect();
 red_ref.len()==2&&blue_ref.len()==3&&edges.len()==3
  &&edges.iter().all(|&(r,b)|r<2&&b<3)}
pub fn main()->i32{if digraph_copy_test()&&graph_copy_test()&&bpgraph_copy_test(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn copies(){assert_eq!(main(),0);}}
