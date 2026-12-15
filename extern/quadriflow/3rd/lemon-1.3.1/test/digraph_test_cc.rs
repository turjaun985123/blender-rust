//! Digraph tests: build, split, alter, erase, snapshot, validity.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/digraph_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/digraph_test.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str = "written-partial: Smart/List/Static/Full digraph template instantiations, concept checks and map notifiers omitted; build/split/alter/erase/snapshot/validity semantics ported";
/// ListDigraph-style mutable digraph: add/erase/split/alter nodes and
/// arcs, snapshot/restore, validity, plus Static/Full digraph checks.
#[derive(Clone,Debug,Default)]
pub struct ListDigraph{pub nodes:Vec<bool>,pub arcs:Vec<Option<(usize,usize)>>}
#[derive(Clone,Debug)]
pub struct Snapshot{nodes:Vec<bool>,arcs:Vec<Option<(usize,usize)>>}
impl ListDigraph{
    pub fn new()->Self{Self::default()}
    pub fn add_node(&mut self)->usize{self.nodes.push(true);self.nodes.len()-1}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        assert!(self.nodes[u]&&self.nodes[v]);
        self.arcs.push(Some((u,v)));self.arcs.len()-1}
    pub fn node_num(&self)->usize{self.nodes.iter().filter(|&&x|x).count()}
    pub fn arc_num(&self)->usize{self.arcs.iter().filter(|a|a.is_some()).count()}
    pub fn source(&self,a:usize)->usize{self.arcs[a].unwrap().0}
    pub fn target(&self,a:usize)->usize{self.arcs[a].unwrap().1}
    pub fn valid_node(&self,n:i64)->bool{
        n>=0&&(n as usize)<self.nodes.len()&&self.nodes[n as usize]}
    pub fn valid_arc(&self,a:i64)->bool{
        a>=0&&(a as usize)<self.arcs.len()&&self.arcs[a as usize].is_some()}
    pub fn erase_arc(&mut self,a:usize){self.arcs[a]=None;}
    pub fn erase_node(&mut self,n:usize){self.nodes[n]=false;
        for a in &mut self.arcs{if a.map_or(false,|(u,v)|u==n||v==n){*a=None;}}}
    pub fn clear(&mut self){self.nodes.clear();self.arcs.clear();}
    pub fn change_source(&mut self,a:usize,u:usize){
        let (_,v)=self.arcs[a].unwrap();self.arcs[a]=Some((u,v));}
    pub fn change_target(&mut self,a:usize,v:usize){
        let (u,_)=self.arcs[a].unwrap();self.arcs[a]=Some((u,v));}
    /// splitNode: new node takes over the out-arcs of n, arc n->new.
    pub fn split_node(&mut self,n:usize)->usize{
        let m=self.add_node();
        for a in &mut self.arcs{
            if let Some((u,v))=*a{if u==n{*a=Some((m,v));}}}
        self.add_arc(n,m);m}
    pub fn snapshot(&self)->Snapshot{
        Snapshot{nodes:self.nodes.clone(),arcs:self.arcs.clone()}}
    pub fn restore(&mut self,s:Snapshot){self.nodes=s.nodes;self.arcs=s.arcs;}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|
            self.arcs[a].map_or(false,|(u,_)|u==n)).collect()}
    pub fn in_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|
            self.arcs[a].map_or(false,|(_,v)|v==n)).collect()}
    pub fn find_arc(&self,u:usize,v:usize)->i64{
        (0..self.arcs.len()).find(|&a|self.arcs[a]==Some((u,v)))
            .map(|a|a as i64).unwrap_or(-1)}
}
/// FullDigraph: complete digraph without loops, n*(n-1) arcs.
pub fn full_digraph(n:usize)->ListDigraph{let mut g=ListDigraph::new();
    for _ in 0..n{g.add_node();}
    for u in 0..n{for v in 0..n{if u!=v{g.add_arc(u,v);}}}g}
/// StaticDigraph view: sorted arc list built from a ListDigraph.
pub fn static_arcs(g:&ListDigraph)->Vec<(usize,usize)>{
    let mut v:Vec<(usize,usize)>=g.arcs.iter().flatten().copied().collect();
    v.sort();v}
fn sample()->ListDigraph{let mut g=ListDigraph::new();
    for _ in 0..4{g.add_node();}
    g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,0);g.add_arc(2,3);g}
pub fn check_digraph_build()->bool{let g=sample();
    g.node_num()==4&&g.arc_num()==4&&g.out_arcs(2).len()==2
    &&g.in_arcs(0).len()==1&&g.find_arc(1,2)>=0&&g.find_arc(1,0)==-1}
pub fn check_digraph_split()->bool{let mut g=sample();
    let m=g.split_node(2);
    g.node_num()==5&&g.out_arcs(2)==vec![g.find_arc(2,m) as usize]
    &&g.out_arcs(m).len()==2&&g.in_arcs(m).len()==2}
pub fn check_digraph_alter()->bool{let mut g=sample();
    g.change_source(0,3);g.change_target(0,2);
    g.source(0)==3&&g.target(0)==2}
pub fn check_digraph_erase()->bool{let mut g=sample();
    g.erase_arc(0);let a=g.arc_num();
    g.erase_node(2);
    a==3&&g.node_num()==3&&g.arc_num()==0&&!g.valid_node(2)}
pub fn check_digraph_snapshot()->bool{let mut g=sample();
    let snap=g.snapshot();
    g.erase_node(0);g.add_node();g.add_arc(1,3);
    g.restore(snap);
    g.node_num()==4&&g.arc_num()==4&&g.valid_node(0)}
pub fn check_concepts()->bool{let g=sample();
    (0..g.arcs.len()).all(|a|g.valid_node(g.source(a) as i64)
        &&g.valid_node(g.target(a) as i64))}
pub fn check_digraph_validity()->bool{let g=sample();
    g.valid_node(3)&&!g.valid_node(4)&&!g.valid_node(-1)
    &&g.valid_arc(3)&&!g.valid_arc(4)}
pub fn check_digraph_validity_erase()->bool{let mut g=sample();
    g.erase_arc(1);g.erase_node(3);
    !g.valid_arc(1)&&!g.valid_node(3)&&g.valid_arc(0)}
pub fn check_static_digraph()->bool{let g=sample();
    let arcs=static_arcs(&g);
    arcs.len()==4&&arcs.windows(2).all(|w|w[0]<=w[1])
    &&arcs[0]==(0,1)}
pub fn check_full_digraph()->bool{let g=full_digraph(4);
    g.arc_num()==12&&g.node_num()==4
    &&(0..4).all(|n|g.out_arcs(n).len()==3&&g.in_arcs(n).len()==3)}
pub fn check_digraphs()->bool{check_digraph_build()&&check_full_digraph()}
pub fn main()->i32{if check_digraph_build()&&check_digraph_split()
    &&check_digraph_alter()&&check_digraph_erase()
    &&check_digraph_snapshot()&&check_concepts()
    &&check_digraph_validity()&&check_digraph_validity_erase()
    &&check_static_digraph()&&check_full_digraph()&&check_digraphs(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn digraph(){assert_eq!(main(),0);}}
