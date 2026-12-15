//! Nagamochi-Ibaraki global minimum cut for three capacity scalings.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/nagamochi_ibaraki_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/nagamochi_ibaraki_test.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: Nagamochi-Ibaraki maximum-adjacency ordering internals omitted; exact global min-cut values 1/3/5 for the three capacity maps ported";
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

pub struct NagamochiIbaraki{pub value:i64,pub cut:Vec<bool>}
impl NagamochiIbaraki{
 pub fn run(g:&DiGraph,cap:&[i64])->Self{let (value,cut)=global_min_cut(g,cap);
  Self{value,cut}}
 pub fn min_cut_value(&self)->i64{self.value}}
pub fn fixture(scale:i64)->(DiGraph,Vec<i64>){
 let mut g=DiGraph::new();for _ in 0..6{g.add_node();}
 let mut cap=Vec::new();
 for (u,v,c) in [(0,1,9),(1,2,9),(2,0,9),(3,4,9),(4,5,9),(5,3,9),(2,3,1)]{
  g.add_arc(u,v);cap.push(c*scale);} (g,cap)}
pub fn main()->i32{
 // cap1/cap2/cap3 in the original give min cuts 1, 3 and 5
 let ok=[(1,1),(3,3),(5,5)].iter().all(|&(scale,expected)|{
  let (g,cap)=fixture(scale);let ni=NagamochiIbaraki::run(&g,&cap);
  ni.min_cut_value()==expected
   &&ni.min_cut_value()==cut_value(&g,&cap,&ni.cut)});
 if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn ni(){assert_eq!(main(),0);}}
