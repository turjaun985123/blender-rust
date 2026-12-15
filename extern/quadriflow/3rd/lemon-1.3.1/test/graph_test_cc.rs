//! Graph construction, alteration, erasure, snapshots, full/grid/hypercube graphs and validity.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/graph_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/graph_test.cc";
pub const ORIGINAL_LINES: u32 = 603;
pub const STATUS: &str = "written-partial: LEMON concept-check template instantiations for each graph class omitted; build/alter/erase/snapshot/full/grid/hypercube behaviour ported";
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

#[derive(Clone,Debug)]
pub struct Snapshot{graph:DiGraph}
impl Snapshot{pub fn restore(&self,g:&mut DiGraph){*g=self.graph.clone();}}
pub fn check_graph_build()->bool{let mut g=DiGraph::new();
 let a=g.add_node();let b=g.add_node();let e=g.add_arc(a,b);
 g.source(e)==a&&g.target(e)==b&&g.node_count()==2&&g.arc_count()==1}
pub fn check_graph_alter()->bool{let mut g=DiGraph::new();
 let n:Vec<_>=(0..4).map(|_|g.add_node()).collect();
 g.add_arc(n[0],n[1]);let a=g.add_arc(n[1],n[2]);
 g.arcs[a]=Some((n[1],n[3])); // change target, as alter() allows in ListGraph
 g.target(a)==n[3]&&g.out_arcs(n[1]).len()==1}
pub fn check_graph_erase()->bool{let mut g=DiGraph::new();
 let n:Vec<_>=(0..3).map(|_|g.add_node()).collect();
 let a=g.add_arc(n[0],n[1]);g.add_arc(n[1],n[2]);g.erase_arc(a);
 let ok=g.arc_count()==1&&!g.valid_arc(a as i64);g.erase_node(n[1]);
 ok&&g.node_count()==2&&g.arc_count()==0}
pub fn check_graph_snapshot()->bool{let mut g=DiGraph::new();
 let a=g.add_node();let b=g.add_node();g.add_arc(a,b);
 let snap=Snapshot{graph:g.clone()};g.add_node();g.clear();snap.restore(&mut g);
 g.node_count()==2&&g.arc_count()==1}
pub fn full_graph_edges(num:usize)->Vec<(usize,usize)>{
 let mut e=Vec::new();for i in 0..num{for j in i+1..num{e.push((i,j));}}e}
pub fn check_full_graph()->bool{(0..8).all(|num|full_graph_edges(num).len()==num*(num-1)/2)}
pub fn grid_index(row:usize,col:usize,cols:usize)->usize{row*cols+col}
pub fn grid_neighbors(row:usize,col:usize,rows:usize,cols:usize)->Vec<usize>{
 let mut v=Vec::new();
 if row>0{v.push(grid_index(row-1,col,cols));}
 if row+1<rows{v.push(grid_index(row+1,col,cols));}
 if col>0{v.push(grid_index(row,col-1,cols));}
 if col+1<cols{v.push(grid_index(row,col+1,cols));}v}
pub fn check_grid_graph()->bool{
 // node (r,c) has index r*cols+c; corners degree 2, centre of 3x3 degree 4
 grid_index(1,2,4)==6&&grid_neighbors(0,0,3,3).len()==2&&grid_neighbors(1,1,3,3).len()==4}
pub fn hypercube_neighbors(node:usize,dim:usize)->Vec<usize>{
 (0..dim).map(|d|node^(1<<d)).collect()}
pub fn check_hypercube_graph()->bool{
 (0..6).all(|d|hypercube_neighbors(0,d).len()==d
   &&hypercube_neighbors((1<<d)-1,d).iter().all(|&x|x<1<<d.max(1)))}
pub fn check_graph_validity()->bool{let mut g=DiGraph::new();let a=g.add_node();
 g.valid_node(a as i64)&&!g.valid_node(-1)&&!g.valid_arc(-1)&&!g.valid_node(99)}
pub fn check_concepts()->bool{check_graph_build()&&check_full_graph()}
pub fn check_graphs()->bool{check_graph_build()&&check_graph_alter()&&check_graph_erase()
 &&check_graph_snapshot()&&check_full_graph()&&check_grid_graph()
 &&check_hypercube_graph()&&check_graph_validity()}
pub fn main()->i32{if check_graphs(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn graphs(){assert_eq!(main(),0);}}
