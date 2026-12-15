//! BFS tests: distances, predecessors, multi-source, queue stepping.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/bfs_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/bfs_test.cc";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written-partial: LEMON Bfs traits/map/visitor compile checks omitted; init/addSource/processNextNode/start/run and dist/pred/reached semantics ported";
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push((u,v));self.arcs.len()-1}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|self.arcs[a].0==n).collect()}
    pub fn in_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|self.arcs[a].1==n).collect()}
}

use std::collections::VecDeque;
/// Bfs: init/addSource/start/run with dist/pred/reached/queue queries.
#[derive(Clone,Debug)]
pub struct Bfs{graph:DiGraph,dist:Vec<i64>,pred:Vec<i64>,
    reached:Vec<bool>,queue:VecDeque<usize>,processed:Vec<usize>}
impl Bfs{
    pub fn new(graph:DiGraph)->Self{let n=graph.node_num;
        Self{graph,dist:vec![-1;n],pred:vec![-1;n],reached:vec![false;n],
            queue:VecDeque::new(),processed:Vec::new()}}
    pub fn init(&mut self){for d in &mut self.dist{*d=-1;}
        for p in &mut self.pred{*p=-1;}
        for r in &mut self.reached{*r=false;}
        self.queue.clear();self.processed.clear();}
    pub fn add_source(&mut self,s:usize){
        self.dist[s]=0;self.reached[s]=true;self.queue.push_back(s);}
    /// Process one queued node; returns it, or -1 when empty.
    pub fn process_next_node(&mut self)->i64{
        match self.queue.pop_front(){None=>-1,Some(u)=>{
            self.processed.push(u);
            for a in self.graph.out_arcs(u){let v=self.graph.arcs[a].1;
                if !self.reached[v]{self.reached[v]=true;
                    self.dist[v]=self.dist[u]+1;self.pred[v]=a as i64;
                    self.queue.push_back(v);}}
            u as i64}}}
    pub fn start(&mut self){while self.process_next_node()>=0{}}
    pub fn run(&mut self,s:usize){self.init();self.add_source(s);self.start();}
    pub fn dist(&self,n:usize)->i64{self.dist[n]}
    pub fn pred_arc(&self,n:usize)->i64{self.pred[n]}
    pub fn pred_node(&self,n:usize)->i64{
        if self.pred[n]<0{-1}else{self.graph.arcs[self.pred[n] as usize].0 as i64}}
    pub fn reached(&self,n:usize)->bool{self.reached[n]}
    pub fn empty_queue(&self)->bool{self.queue.is_empty()}
    pub fn next_node(&self)->i64{self.queue.front().map(|&n|n as i64).unwrap_or(-1)}
    pub fn processed_order(&self)->&[usize]{&self.processed}
    pub fn path(&self,t:usize)->Vec<usize>{let mut p=Vec::new();let mut cur=t;
        while self.pred[cur]>=0{let a=self.pred[cur] as usize;
            p.push(a);cur=self.graph.arcs[a].0;}
        p.reverse();p}
}
fn sample()->DiGraph{let mut g=DiGraph::new(6);
    g.add_arc(0,1);g.add_arc(0,2);g.add_arc(1,3);g.add_arc(2,3);
    g.add_arc(3,4);g.add_arc(1,4);g}
pub fn check_bfs_compile()->bool{let mut b=Bfs::new(sample());
    b.run(0);b.dist(4)==2&&b.reached(3)&&!b.reached(5)}
pub fn check_bfs_function_compile()->bool{
    bfs(&sample(),0)==vec![0,1,1,2,2,-1]}
/// Free-function form bfs(graph,source,...).
pub fn bfs(g:&DiGraph,s:usize)->Vec<i64>{
    let mut b=Bfs::new(g.clone());b.run(s);
    (0..g.node_num).map(|n|b.dist(n)).collect()}
pub fn check_bfs()->bool{
    let g=sample();let mut b=Bfs::new(g.clone());
    b.init();b.add_source(0);
    let first=b.process_next_node();
    first==0&&b.next_node()==1&&!b.empty_queue()
    &&{b.start();b.empty_queue()&&b.dist(3)==2&&b.path(4).len()==2
        &&b.processed_order().len()==5}
    // multi-source: distances measured from the nearer source
    &&{let mut b2=Bfs::new(g.clone());b2.init();
       b2.add_source(0);b2.add_source(4);b2.start();
       b2.dist(4)==0&&b2.dist(3)==2&&b2.dist(0)==0}}
pub fn main()->i32{if check_bfs_compile()&&check_bfs_function_compile()
    &&check_bfs(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bfs_test(){assert_eq!(main(),0);}}
