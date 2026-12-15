//! Minimum-cost arborescence: every reached node has exactly one predecessor arc, cost minimal.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/min_cost_arborescence_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/min_cost_arborescence_test.cc";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written-partial: Edmonds arborescence dual-variable internals omitted; exact minimum arborescence by enumeration with reached/predecessor checks ported";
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

pub struct Arborescence{pub arcs:Vec<usize>,pub cost:i64,pub pred:Vec<Option<usize>>}
/// Exact minimum arborescence rooted at `root` (enumeration, test-sized).
pub fn min_cost_arborescence(g:&DiGraph,cost:&[i64],root:usize)->Option<Arborescence>{
 let n=g.nodes.len();let m=g.arcs.len();let mut best:Option<Arborescence>=None;
 for mask in 0..(1usize<<m){
  let chosen:Vec<usize>=(0..m).filter(|i|mask>>i&1==1).collect();
  if chosen.len()!=n-1{continue;}
  let mut pred=vec![None;n];let mut ok=true;
  for &a in &chosen{let v=g.target(a);
   if v==root||pred[v].is_some(){ok=false;break;}pred[v]=Some(a);}
  if !ok||pred.iter().enumerate().any(|(i,p)|i!=root&&p.is_none()){continue;}
  // acyclicity: following predecessors must reach the root
  for start in 0..n{let mut v=start;let mut steps=0;
   while v!=root{match pred[v]{Some(a)=>{v=g.source(a);steps+=1;
     if steps>n{ok=false;break;}}None=>{ok=false;break;}}}
   if !ok{break;}}
  if !ok{continue;}
  let total:i64=chosen.iter().map(|&a|cost[a]).sum();
  if best.as_ref().map_or(true,|b|total<b.cost){
   best=Some(Arborescence{arcs:chosen,cost:total,pred});}}
 best}
pub fn main()->i32{
 let mut g=DiGraph::new();for _ in 0..5{g.add_node();}
 let mut cost=Vec::new();
 for (u,v,c) in [(0,1,2),(0,2,5),(1,2,1),(1,3,4),(2,3,1),(3,4,2),(0,4,9),(2,4,6)]{
  g.add_arc(u,v);cost.push(c);}
 match min_cost_arborescence(&g,&cost,0){
  Some(a)=>{let reached=a.pred.iter().enumerate()
     .all(|(i,p)|i==0||p.is_some());
   // cheapest: 0->1 (2), 1->2 (1), 2->3 (1), 3->4 (2) = 6
   if a.cost==6&&reached&&a.arcs.len()==4{0}else{1}}
  None=>1}}
#[cfg(test)]mod tests{use super::*;#[test]fn arb(){assert_eq!(main(),0);}}
