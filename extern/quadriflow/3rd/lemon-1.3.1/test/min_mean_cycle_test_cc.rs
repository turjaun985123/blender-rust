//! Minimum mean cycle: cycleMean equals cycleCost/cycleSize.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/min_mean_cycle_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/min_mean_cycle_test.cc";
pub const ORIGINAL_LINES: u32 = 223;
pub const STATUS: &str = "written-partial: Howard policy-iteration variant and LargeCost type-trait checks omitted; Karp minimum mean cycle with cycle cost/size ported";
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

pub struct MinMeanCycle{pub mean:f64,pub cost:i64,pub size:usize,pub cycle:Vec<usize>}
/// Karp's algorithm from a super-source connected to every node.
pub fn karp_mmc(g:&DiGraph,len:&[i64])->Option<MinMeanCycle>{
 let n=g.nodes.len();
 let mut dp=vec![vec![i64::MAX;n];n+1];
 for v in 0..n{dp[0][v]=0;}
 let mut pred=vec![vec![usize::MAX;n];n+1];
 for k in 1..=n{for a in 0..g.arcs.len(){let (u,v)=g.arcs[a].unwrap();
  if dp[k-1][u]<i64::MAX&&dp[k-1][u]+len[a]<dp[k][v]{
   dp[k][v]=dp[k-1][u]+len[a];pred[k][v]=a;}}}
 let mut best=(f64::INFINITY,usize::MAX);
 for v in 0..n{if dp[n][v]==i64::MAX{continue;}
  let mut worst=f64::NEG_INFINITY;
  for k in 0..n{if dp[k][v]<i64::MAX{
   worst=worst.max((dp[n][v]-dp[k][v]) as f64/(n-k) as f64);}}
  if worst<best.0{best=(worst,v);}}
 if best.1==usize::MAX{return None;}
 // walk predecessors n steps from best node, extract the repeated cycle
 let mut nodes=vec![best.1];let mut v=best.1;
 for k in (1..=n).rev(){let a=pred[k][v];if a==usize::MAX{break;}
  v=g.source(a);nodes.push(v);}
 nodes.reverse();
 let mut cycle=Vec::new();
 'outer:for i in 0..nodes.len(){for j in i+1..nodes.len(){
   if nodes[i]==nodes[j]{cycle=nodes[i..j].to_vec();break 'outer;}}}
 if cycle.is_empty(){return None;}
 let mut cost=0;
 for i in 0..cycle.len(){let (u,w)=(cycle[i],cycle[(i+1)%cycle.len()]);
  let a=(0..g.arcs.len()).find(|&a|g.arcs[a]==Some((u,w)))?;
  cost+=len[a];}
 let size=cycle.len();
 Some(MinMeanCycle{mean:cost as f64/size as f64,cost,size,cycle})}
pub fn check_mmc_alg()->bool{
 let mut g=DiGraph::new();for _ in 0..4{g.add_node();}
 let mut len=Vec::new();
 // cycle 0->1->2->0 mean 2; cycle 2->3->2 mean 5
 for (u,v,c) in [(0,1,2),(1,2,2),(2,0,2),(2,3,5),(3,2,5)]{
  g.add_arc(u,v);len.push(c);}
 match karp_mmc(&g,&len){Some(m)=>(m.mean-2.0).abs()<1e-9
  &&(m.mean-m.cost as f64/m.size as f64).abs()<1e-9,None=>false}}
pub fn main()->i32{if check_mmc_alg(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn mmc(){assert_eq!(main(),0);}}
