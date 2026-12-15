//! DFS tests: discovery/finish order, predecessors, reachability.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/dfs_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/dfs_test.cc";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written-partial: LEMON Dfs traits/map/visitor compile checks and iterative stack stepping omitted; recursive discovery/finish order, dist/pred/reached semantics ported";
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push((u,v));self.arcs.len()-1}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|self.arcs[a].0==n).collect()}
}

/// Dfs: init/addSource/start/run, dist (discovery order), pred,
/// reached, and finish order, as exercised by the original test.
#[derive(Clone,Debug)]
pub struct Dfs{graph:DiGraph,dist:Vec<i64>,pred:Vec<i64>,
    reached:Vec<bool>,order:Vec<usize>,finish:Vec<usize>,counter:i64}
impl Dfs{
    pub fn new(graph:DiGraph)->Self{let n=graph.node_num;
        Self{graph,dist:vec![-1;n],pred:vec![-1;n],reached:vec![false;n],
            order:Vec::new(),finish:Vec::new(),counter:0}}
    pub fn init(&mut self){for d in &mut self.dist{*d=-1;}
        for p in &mut self.pred{*p=-1;}
        for r in &mut self.reached{*r=false;}
        self.order.clear();self.finish.clear();self.counter=0;}
    pub fn add_source(&mut self,s:usize){
        if !self.reached[s]{self.visit(s);}}
    fn visit(&mut self,u:usize){
        self.reached[u]=true;self.dist[u]=self.counter;self.counter+=1;
        self.order.push(u);
        for a in self.graph.out_arcs(u){let v=self.graph.arcs[a].1;
            if !self.reached[v]{self.pred[v]=a as i64;self.visit(v);}}
        self.finish.push(u);}
    pub fn start(&mut self){
        for s in 0..self.graph.node_num{
            if !self.reached[s]{self.visit(s);}}}
    pub fn run(&mut self,s:usize){self.init();self.add_source(s);}
    pub fn dist(&self,n:usize)->i64{self.dist[n]}
    pub fn pred_arc(&self,n:usize)->i64{self.pred[n]}
    pub fn pred_node(&self,n:usize)->i64{
        if self.pred[n]<0{-1}else{self.graph.arcs[self.pred[n] as usize].0 as i64}}
    pub fn reached(&self,n:usize)->bool{self.reached[n]}
    pub fn order(&self)->&[usize]{&self.order}
    pub fn finish_order(&self)->&[usize]{&self.finish}
    pub fn path(&self,t:usize)->Vec<usize>{let mut p=Vec::new();let mut cur=t;
        while self.pred[cur]>=0{let a=self.pred[cur] as usize;
            p.push(a);cur=self.graph.arcs[a].0;}
        p.reverse();p}
}
fn sample()->DiGraph{let mut g=DiGraph::new(6);
    g.add_arc(0,1);g.add_arc(0,2);g.add_arc(1,3);g.add_arc(2,3);
    g.add_arc(3,4);g}
pub fn check_dfs_compile()->bool{let mut d=Dfs::new(sample());
    d.run(0);d.reached(4)&&!d.reached(5)&&d.dist(0)==0}
pub fn check_dfs_function_compile()->bool{
    dfs(&sample(),0)==vec![0,1,2,3,4]}
/// Free-function form dfs(graph,source,...): visit order.
pub fn dfs(g:&DiGraph,s:usize)->Vec<usize>{
    let mut d=Dfs::new(g.clone());d.run(s);d.order().to_vec()}
pub fn check_dfs()->bool{
    let g=sample();let mut d=Dfs::new(g.clone());
    d.init();d.add_source(0);
    // depth-first: 0,1,3,4 then backtrack to 2
    d.order()==[0,1,3,4,2]&&d.finish_order()==[4,3,1,2,0]
    &&d.pred_node(3)==1&&d.path(4).len()==3
    &&{let mut d2=Dfs::new(g);d2.init();d2.start();
        d2.order().len()==6&&d2.reached(5)}}
pub fn main()->i32{if check_dfs_compile()&&check_dfs_function_compile()
    &&check_dfs(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn dfs_test(){assert_eq!(main(),0);}}
