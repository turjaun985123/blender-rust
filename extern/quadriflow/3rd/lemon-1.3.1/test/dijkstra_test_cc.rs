//! Dijkstra tests: distances, paths, multi-source, unreachable.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/dijkstra_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/dijkstra_test.cc";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written-partial: LEMON Dijkstra traits/heap/map customisation compile checks omitted; init/addSource/start/run and dist/pred/reached/processed semantics ported";
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push((u,v));self.arcs.len()-1}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|self.arcs[a].0==n).collect()}
}

use std::cmp::Reverse;
use std::collections::BinaryHeap;
pub const INF:i64=i64::MAX/4;
/// Dijkstra: init/addSource/start/run, dist/pred/reached, heap-backed.
#[derive(Clone,Debug)]
pub struct Dijkstra{graph:DiGraph,length:Vec<i64>,
    dist:Vec<i64>,pred:Vec<i64>,reached:Vec<bool>,processed:Vec<bool>}
impl Dijkstra{
    pub fn new(graph:DiGraph,length:Vec<i64>)->Self{let n=graph.node_num;
        Self{graph,length,dist:vec![INF;n],pred:vec![-1;n],
            reached:vec![false;n],processed:vec![false;n]}}
    pub fn init(&mut self){for d in &mut self.dist{*d=INF;}
        for p in &mut self.pred{*p=-1;}
        for r in &mut self.reached{*r=false;}
        for p in &mut self.processed{*p=false;}}
    pub fn add_source(&mut self,s:usize){self.dist[s]=0;self.reached[s]=true;}
    pub fn start(&mut self){
        let mut heap=BinaryHeap::new();
        for s in 0..self.graph.node_num{
            if self.reached[s]&&self.dist[s]==0{
                heap.push(Reverse((0i64,s)));}}
        while let Some(Reverse((d,u)))=heap.pop(){
            if self.processed[u]||d!=self.dist[u]{continue;}
            self.processed[u]=true;
            for a in self.graph.out_arcs(u){let v=self.graph.arcs[a].1;
                let nd=d+self.length[a];
                if nd<self.dist[v]{self.dist[v]=nd;self.pred[v]=a as i64;
                    self.reached[v]=true;heap.push(Reverse((nd,v)));}}}}
    pub fn run(&mut self,s:usize){self.init();self.add_source(s);self.start();}
    pub fn dist(&self,n:usize)->i64{self.dist[n]}
    pub fn pred_arc(&self,n:usize)->i64{self.pred[n]}
    pub fn pred_node(&self,n:usize)->i64{
        if self.pred[n]<0{-1}else{self.graph.arcs[self.pred[n] as usize].0 as i64}}
    pub fn reached(&self,n:usize)->bool{self.reached[n]}
    pub fn processed(&self,n:usize)->bool{self.processed[n]}
    pub fn path(&self,t:usize)->Vec<usize>{let mut p=Vec::new();let mut cur=t;
        while self.pred[cur]>=0{let a=self.pred[cur] as usize;
            p.push(a);cur=self.graph.arcs[a].0;}
        p.reverse();p}
    pub fn path_length(&self,t:usize)->i64{
        self.path(t).iter().map(|&a|self.length[a]).sum()}
}
fn sample()->(DiGraph,Vec<i64>){let mut g=DiGraph::new(5);
    g.add_arc(0,1);g.add_arc(0,2);g.add_arc(1,2);g.add_arc(1,3);
    g.add_arc(2,3);g.add_arc(3,4);g.add_arc(2,4);
    (g,vec![7,9,10,15,11,6,2])}
pub fn check_dijkstra_compile()->bool{let (g,len)=sample();
    let mut d=Dijkstra::new(g,len);d.run(0);
    d.dist(4)==20&&d.reached(4)&&d.processed(0)}
pub fn check_dijkstra_function_compile()->bool{
    let (g,len)=sample();
    dijkstra(&g,&len,0)==vec![0,7,9,20,20]}
/// Free-function form dijkstra(graph,length,source,...).
pub fn dijkstra(g:&DiGraph,length:&[i64],s:usize)->Vec<i64>{
    let mut d=Dijkstra::new(g.clone(),length.to_vec());d.run(s);
    (0..g.node_num).map(|n|d.dist(n)).collect()}
pub fn check_dijkstra()->bool{
    let (g,len)=sample();
    let mut d=Dijkstra::new(g.clone(),len.clone());
    d.init();d.add_source(0);d.start();
    d.dist(2)==9&&d.path_length(4)==d.dist(4)
    // zero-length arcs and unreachable node
    &&{let mut g2=DiGraph::new(4);g2.add_arc(0,1);g2.add_arc(1,2);
       let mut d2=Dijkstra::new(g2,vec![0,0]);
       d2.run(0);d2.dist(2)==0&&!d2.reached(3)&&d2.dist(3)==INF}
    // multi-source
    &&{let mut d3=Dijkstra::new(g,len);d3.init();
       d3.add_source(0);d3.add_source(4);d3.start();
       d3.dist(4)==0&&d3.dist(1)==7}}
pub fn main()->i32{if check_dijkstra_compile()
    &&check_dijkstra_function_compile()&&check_dijkstra(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn dijkstra_test(){assert_eq!(main(),0);}}
