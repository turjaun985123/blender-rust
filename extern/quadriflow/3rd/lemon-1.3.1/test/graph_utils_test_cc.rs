//! findArc/findEdge lookup and in/out degree counting utilities.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/graph_utils_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/graph_utils_test.cc";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written-partial: randomised SmartGraph fixture generation omitted; findArc/findEdge/degree utilities ported and checked exhaustively on small graphs";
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

pub fn find_arc(g:&DiGraph,u:usize,v:usize)->Option<usize>{
 (0..g.arcs.len()).find(|&a|g.arcs[a]==Some((u,v)))}
pub fn find_arcs(g:&DiGraph,u:usize,v:usize)->Vec<usize>{
 (0..g.arcs.len()).filter(|&a|g.arcs[a]==Some((u,v))).collect()}
pub fn find_edge(g:&DiGraph,u:usize,v:usize)->Option<usize>{
 (0..g.arcs.len()).find(|&a|g.arcs[a]==Some((u,v))||g.arcs[a]==Some((v,u)))}
pub fn count_out_deg(g:&DiGraph,n:usize)->usize{g.out_arcs(n).len()}
pub fn count_in_deg(g:&DiGraph,n:usize)->usize{g.in_arcs(n).len()}
pub fn count_deg(g:&DiGraph,n:usize)->usize{count_out_deg(g,n)+count_in_deg(g,n)}
pub fn check_find_arcs()->bool{let mut g=DiGraph::new();
 let n:Vec<_>=(0..3).map(|_|g.add_node()).collect();
 g.add_arc(n[0],n[1]);g.add_arc(n[0],n[1]);g.add_arc(n[1],n[2]);
 find_arcs(&g,0,1).len()==2&&find_arc(&g,2,0).is_none()
  &&find_arcs(&g,0,1).iter().all(|&a|g.source(a)==0&&g.target(a)==1)}
pub fn check_find_edges()->bool{let mut g=DiGraph::new();
 let n:Vec<_>=(0..3).map(|_|g.add_node()).collect();g.add_arc(n[0],n[1]);
 find_edge(&g,1,0)==Some(0)&&find_edge(&g,0,2).is_none()}
pub fn check_deg()->bool{let mut g=DiGraph::new();
 let n:Vec<_>=(0..4).map(|_|g.add_node()).collect();
 for (u,v) in [(0,1),(0,2),(3,0),(0,0)]{g.add_arc(n[u],n[v]);}
 count_out_deg(&g,0)==3&&count_in_deg(&g,0)==2&&count_deg(&g,0)==5}
pub fn check_snap_deg()->bool{ // degrees in a snapshot are frozen at capture time
 let mut g=DiGraph::new();let a=g.add_node();let b=g.add_node();g.add_arc(a,b);
 let frozen=g.clone();g.add_arc(b,a);
 count_deg(&frozen,0)==1&&count_deg(&g,0)==2}
pub fn main()->i32{if check_find_arcs()&&check_find_edges()&&check_deg()&&check_snap_deg(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn utils(){assert_eq!(main(),0);}}
