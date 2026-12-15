//! Bipartite graph tests: build, erase, alter, snapshot, validity.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/bpgraph_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/bpgraph_test.cc";
pub const ORIGINAL_LINES: u32 = 456;
pub const STATUS: &str = "written-partial: SmartBpGraph/ListBpGraph template instantiations, concept checks and map notifiers omitted; build/erase/alter/snapshot/validity and FullBpGraph semantics ported";
/// BpGraph: red/blue node sets, edges only red-blue, with erase,
/// snapshot/restore and validity, as exercised by the original test.
#[derive(Clone,Debug,Default)]
pub struct BpGraph{
    pub red:Vec<bool>,pub blue:Vec<bool>,
    pub edges:Vec<Option<(usize,usize)>>}
#[derive(Clone,Debug)]
pub struct BpSnapshot{red:Vec<bool>,blue:Vec<bool>,edges:Vec<Option<(usize,usize)>>}
impl BpGraph{
    pub fn new()->Self{Self::default()}
    pub fn add_red_node(&mut self)->usize{self.red.push(true);self.red.len()-1}
    pub fn add_blue_node(&mut self)->usize{self.blue.push(true);self.blue.len()-1}
    pub fn add_edge(&mut self,r:usize,b:usize)->usize{
        assert!(self.red[r]&&self.blue[b]);
        self.edges.push(Some((r,b)));self.edges.len()-1}
    pub fn red_num(&self)->usize{self.red.iter().filter(|&&x|x).count()}
    pub fn blue_num(&self)->usize{self.blue.iter().filter(|&&x|x).count()}
    pub fn node_num(&self)->usize{self.red_num()+self.blue_num()}
    pub fn edge_num(&self)->usize{self.edges.iter().filter(|e|e.is_some()).count()}
    pub fn red_node(&self,e:usize)->usize{self.edges[e].unwrap().0}
    pub fn blue_node(&self,e:usize)->usize{self.edges[e].unwrap().1}
    pub fn valid_red(&self,n:i64)->bool{
        n>=0&&(n as usize)<self.red.len()&&self.red[n as usize]}
    pub fn valid_blue(&self,n:i64)->bool{
        n>=0&&(n as usize)<self.blue.len()&&self.blue[n as usize]}
    pub fn valid_edge(&self,e:i64)->bool{
        e>=0&&(e as usize)<self.edges.len()&&self.edges[e as usize].is_some()}
    pub fn erase_edge(&mut self,e:usize){self.edges[e]=None;}
    pub fn erase_red_node(&mut self,n:usize){self.red[n]=false;
        for e in &mut self.edges{if e.map_or(false,|(r,_)|r==n){*e=None;}}}
    pub fn erase_blue_node(&mut self,n:usize){self.blue[n]=false;
        for e in &mut self.edges{if e.map_or(false,|(_,b)|b==n){*e=None;}}}
    pub fn clear(&mut self){self.red.clear();self.blue.clear();self.edges.clear();}
    pub fn snapshot(&self)->BpSnapshot{BpSnapshot{red:self.red.clone(),
        blue:self.blue.clone(),edges:self.edges.clone()}}
    pub fn restore(&mut self,s:BpSnapshot){
        self.red=s.red;self.blue=s.blue;self.edges=s.edges;}
    pub fn inc_edges_red(&self,r:usize)->Vec<usize>{
        (0..self.edges.len()).filter(|&e|
            self.edges[e].map_or(false,|(x,_)|x==r)).collect()}
    pub fn inc_edges_blue(&self,b:usize)->Vec<usize>{
        (0..self.edges.len()).filter(|&e|
            self.edges[e].map_or(false,|(_,y)|y==b)).collect()}
    /// Alter: move an edge endpoint (changeRed/changeBlue).
    pub fn change_red(&mut self,e:usize,r:usize){
        let (_,b)=self.edges[e].unwrap();self.edges[e]=Some((r,b));}
    pub fn change_blue(&mut self,e:usize,b:usize){
        let (r,_)=self.edges[e].unwrap();self.edges[e]=Some((r,b));}
}
/// FullBpGraph: complete bipartite K_{n,m} built at once.
pub fn full_bp_graph(n:usize,m:usize)->BpGraph{
    let mut g=BpGraph::new();
    for _ in 0..n{g.add_red_node();}
    for _ in 0..m{g.add_blue_node();}
    for r in 0..n{for b in 0..m{g.add_edge(r,b);}}g}
fn sample()->BpGraph{let mut g=BpGraph::new();
    for _ in 0..3{g.add_red_node();}
    for _ in 0..2{g.add_blue_node();}
    g.add_edge(0,0);g.add_edge(0,1);g.add_edge(1,1);g.add_edge(2,0);g}
pub fn check_bp_graph_build()->bool{let g=sample();
    g.red_num()==3&&g.blue_num()==2&&g.node_num()==5&&g.edge_num()==4
    &&g.inc_edges_red(0).len()==2&&g.inc_edges_blue(1).len()==2}
pub fn check_bp_graph_erase()->bool{let mut g=sample();
    g.erase_edge(0);let e=g.edge_num();
    g.erase_red_node(0);
    e==3&&g.red_num()==2&&g.edge_num()==2&&!g.valid_red(0)}
pub fn check_bp_graph_alter()->bool{let mut g=sample();
    g.change_red(3,1);g.change_blue(3,1);
    g.red_node(3)==1&&g.blue_node(3)==1}
pub fn check_bp_graph_snapshot()->bool{let mut g=sample();
    let snap=g.snapshot();
    g.erase_red_node(0);g.add_red_node();
    g.restore(snap);
    g.red_num()==3&&g.edge_num()==4&&g.valid_red(0)}
pub fn check_bp_graph_validity()->bool{let g=sample();
    g.valid_red(2)&&!g.valid_red(3)&&!g.valid_red(-1)
    &&g.valid_blue(1)&&!g.valid_blue(2)
    &&g.valid_edge(3)&&!g.valid_edge(4)}
pub fn check_concepts()->bool{
    // every edge joins a live red to a live blue node
    let g=sample();
    (0..g.edges.len()).all(|e|g.valid_red(g.red_node(e) as i64)
        &&g.valid_blue(g.blue_node(e) as i64))}
pub fn check_full_bp_graph()->bool{let g=full_bp_graph(3,4);
    g.edge_num()==12&&g.red_num()==3&&g.blue_num()==4
    &&(0..3).all(|r|g.inc_edges_red(r).len()==4)}
pub fn check_graphs()->bool{check_bp_graph_build()&&check_full_bp_graph()}
pub fn main()->i32{if check_bp_graph_build()&&check_bp_graph_erase()
    &&check_bp_graph_alter()&&check_bp_graph_snapshot()
    &&check_bp_graph_validity()&&check_concepts()&&check_full_bp_graph()
    &&check_graphs(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bp(){assert_eq!(main(),0);}}
