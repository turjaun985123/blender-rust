//! Edge-set tests: Smart/List ArcSet and EdgeSet.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/edge_set_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/edge_set_test.cc";
pub const ORIGINAL_LINES: u32 = 396;
pub const STATUS: &str = "written-partial: Smart/List ArcSet/EdgeSet template instantiations over each graph type and map notifiers omitted; add/erase/alter/validity/incidence semantics ported";
/// ArcSet/EdgeSet over a fixed node set (lemon/edge_set.h): arcs/edges
/// can be added and erased without touching the underlying graph;
/// Smart variants keep ids dense, List variants allow erase/reuse.
#[derive(Clone,Debug,Default)]
pub struct ArcSet{pub node_num:usize,pub arcs:Vec<Option<(usize,usize)>>}
impl ArcSet{
    pub fn new(node_num:usize)->Self{Self{node_num,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        assert!(u<self.node_num&&v<self.node_num);
        self.arcs.push(Some((u,v)));self.arcs.len()-1}
    pub fn erase_arc(&mut self,a:usize){self.arcs[a]=None;}
    pub fn arc_num(&self)->usize{self.arcs.iter().filter(|a|a.is_some()).count()}
    pub fn source(&self,a:usize)->usize{self.arcs[a].unwrap().0}
    pub fn target(&self,a:usize)->usize{self.arcs[a].unwrap().1}
    pub fn valid_arc(&self,a:i64)->bool{
        a>=0&&(a as usize)<self.arcs.len()&&self.arcs[a as usize].is_some()}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|
            self.arcs[a].map_or(false,|(u,_)|u==n)).collect()}
    pub fn in_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|
            self.arcs[a].map_or(false,|(_,v)|v==n)).collect()}
    pub fn clear(&mut self){self.arcs.clear();}
    pub fn change_source(&mut self,a:usize,u:usize){
        let (_,v)=self.arcs[a].unwrap();self.arcs[a]=Some((u,v));}
    pub fn change_target(&mut self,a:usize,v:usize){
        let (u,_)=self.arcs[a].unwrap();self.arcs[a]=Some((u,v));}
}
#[derive(Clone,Debug,Default)]
pub struct EdgeSet{pub node_num:usize,pub edges:Vec<Option<(usize,usize)>>}
impl EdgeSet{
    pub fn new(node_num:usize)->Self{Self{node_num,edges:Vec::new()}}
    pub fn add_edge(&mut self,u:usize,v:usize)->usize{
        assert!(u<self.node_num&&v<self.node_num);
        self.edges.push(Some((u,v)));self.edges.len()-1}
    pub fn erase_edge(&mut self,e:usize){self.edges[e]=None;}
    pub fn edge_num(&self)->usize{self.edges.iter().filter(|e|e.is_some()).count()}
    pub fn u(&self,e:usize)->usize{self.edges[e].unwrap().0}
    pub fn v(&self,e:usize)->usize{self.edges[e].unwrap().1}
    pub fn valid_edge(&self,e:i64)->bool{
        e>=0&&(e as usize)<self.edges.len()&&self.edges[e as usize].is_some()}
    pub fn inc_edges(&self,n:usize)->Vec<usize>{
        (0..self.edges.len()).filter(|&e|
            self.edges[e].map_or(false,|(u,v)|u==n||v==n)).collect()}
    pub fn clear(&mut self){self.edges.clear();}
    pub fn change_u(&mut self,e:usize,u:usize){
        let (_,v)=self.edges[e].unwrap();self.edges[e]=Some((u,v));}
    pub fn change_v(&mut self,e:usize,v:usize){
        let (u,_)=self.edges[e].unwrap();self.edges[e]=Some((u,v));}
    /// Directed view: each edge as two opposite arcs (arc 2e, 2e+1).
    pub fn arcs(&self)->Vec<(usize,usize)>{
        self.edges.iter().flatten()
            .flat_map(|&(u,v)|[(u,v),(v,u)]).collect()}
}
pub fn check_smart_arc_set()->bool{
    let mut s=ArcSet::new(3);
    s.add_arc(0,1);s.add_arc(1,2);s.add_arc(0,2);
    s.arc_num()==3&&s.out_arcs(0).len()==2&&s.in_arcs(2).len()==2
    &&s.source(0)==0&&s.target(0)==1}
pub fn check_list_arc_set()->bool{
    let mut s=ArcSet::new(3);
    s.add_arc(0,1);let a=s.add_arc(1,2);s.add_arc(2,0);
    s.erase_arc(a);
    let ok=s.arc_num()==2&&!s.valid_arc(a as i64)&&s.valid_arc(0);
    s.change_source(0,2);s.change_target(0,1);
    ok&&s.source(0)==2&&s.target(0)==1
        &&{s.clear();s.arc_num()==0}}
pub fn check_smart_edge_set()->bool{
    let mut s=EdgeSet::new(4);
    s.add_edge(0,1);s.add_edge(1,2);s.add_edge(2,3);s.add_edge(0,3);
    s.edge_num()==4&&s.inc_edges(0).len()==2&&s.arcs().len()==8}
pub fn check_list_edge_set()->bool{
    let mut s=EdgeSet::new(4);
    s.add_edge(0,1);let e=s.add_edge(1,2);s.add_edge(2,3);
    s.erase_edge(e);
    let ok=s.edge_num()==2&&!s.valid_edge(e as i64);
    s.change_u(0,3);s.change_v(0,2);
    ok&&s.u(0)==3&&s.v(0)==2&&s.inc_edges(2).len()==2}
pub fn main()->i32{if check_smart_arc_set()&&check_list_arc_set()
    &&check_smart_edge_set()&&check_list_edge_set(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn edge_set(){assert_eq!(main(),0);}}
