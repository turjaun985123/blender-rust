//! ArcLookUp test: find arc by endpoints, enumerate parallel arcs.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/arc_look_up_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/arc_look_up_test.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: ArcLookUp instantiation over each LEMON graph type omitted; find/next-parallel-arc semantics ported";
use std::collections::HashMap;
/// Self-contained digraph + ArcLookUp index: find_arc(u,v) and
/// find_arc(u,v,prev) enumerating parallel arcs, as in the original
/// test (which builds the look-up over several graph types).
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push((u,v));self.arcs.len()-1}
}
#[derive(Clone,Debug,Default)]
pub struct ArcLookUp{index:HashMap<(usize,usize),Vec<usize>>}
impl ArcLookUp{
    pub fn new(g:&DiGraph)->Self{let mut s=Self::default();s.build(g);s}
    pub fn build(&mut self,g:&DiGraph){self.index.clear();
        for (i,&(u,v)) in g.arcs.iter().enumerate(){
            self.index.entry((u,v)).or_default().push(i);}}
    /// First arc u->v, or -1 (INVALID).
    pub fn find_arc(&self,u:usize,v:usize)->i64{
        self.index.get(&(u,v)).and_then(|l|l.first())
            .map(|&a|a as i64).unwrap_or(-1)}
    /// Next parallel arc after `prev`, or -1.
    pub fn find_next_arc(&self,u:usize,v:usize,prev:usize)->i64{
        match self.index.get(&(u,v)){
            Some(l)=>l.iter().find(|&&a|a>prev).map(|&a|a as i64).unwrap_or(-1),
            None=>-1}}
    pub fn count(&self,u:usize,v:usize)->usize{
        self.index.get(&(u,v)).map_or(0,|l|l.len())}
    pub fn all_arcs(&self,u:usize,v:usize)->Vec<usize>{
        self.index.get(&(u,v)).cloned().unwrap_or_default()}
}
pub fn main()->i32{
    let mut g=DiGraph::new(4);
    let a01=g.add_arc(0,1);let a01b=g.add_arc(0,1);
    let a12=g.add_arc(1,2);let a20=g.add_arc(2,0);let a00=g.add_arc(0,0);
    let look=ArcLookUp::new(&g);
    let ok=look.find_arc(0,1)==a01 as i64
        &&look.find_next_arc(0,1,a01)==a01b as i64
        &&look.find_next_arc(0,1,a01b)==-1
        &&look.find_arc(1,2)==a12 as i64
        &&look.find_arc(2,0)==a20 as i64
        &&look.find_arc(0,0)==a00 as i64
        &&look.find_arc(1,0)==-1&&look.find_arc(3,0)==-1
        &&look.count(0,1)==2&&look.all_arcs(0,1)==vec![a01,a01b];
    // rebuilding after adding an arc sees the new arc
    let a13=g.add_arc(1,3);
    let look2=ArcLookUp::new(&g);
    if ok&&look2.find_arc(1,3)==a13 as i64{0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn lookup(){assert_eq!(main(),0);}}
