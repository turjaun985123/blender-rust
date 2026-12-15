//! Bellman-Ford tests including negative-cycle detection.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/bellman_ford_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/bellman_ford_test.cc";
pub const ORIGINAL_LINES: u32 = 289;
pub const STATUS: &str = "written-partial: LEMON BellmanFord traits/map customisation compile checks omitted; init/addSource/start/run, dist/pred/reached, negative-cycle semantics ported";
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

pub const INF:i64=i64::MAX/4;
/// BellmanFord: init/addSource/start/run, dist/pred/reached queries,
/// negativeCycle detection, as exercised by the original test.
#[derive(Clone,Debug)]
pub struct BellmanFord{
    graph:DiGraph,length:Vec<i64>,
    dist:Vec<i64>,pred:Vec<i64>,reached:Vec<bool>,neg_cycle:bool}
impl BellmanFord{
    pub fn new(graph:DiGraph,length:Vec<i64>)->Self{
        let n=graph.node_num;
        Self{graph,length,dist:vec![INF;n],pred:vec![-1;n],
            reached:vec![false;n],neg_cycle:false}}
    pub fn init(&mut self){for d in &mut self.dist{*d=INF;}
        for p in &mut self.pred{*p=-1;}
        for r in &mut self.reached{*r=false;} self.neg_cycle=false;}
    pub fn add_source(&mut self,s:usize){self.dist[s]=0;self.reached[s]=true;}
    pub fn start(&mut self)->bool{
        let n=self.graph.node_num;
        for _ in 0..n.saturating_sub(1){
            let mut changed=false;
            for a in 0..self.graph.arcs.len(){
                let (u,v)=self.graph.arcs[a];
                if self.reached[u]&&self.dist[u]+self.length[a]<self.dist[v]{
                    self.dist[v]=self.dist[u]+self.length[a];
                    self.pred[v]=a as i64;self.reached[v]=true;changed=true;}}
            if !changed{break;}}
        // one more relaxation round detects a reachable negative cycle
        self.neg_cycle=self.graph.arcs.iter().enumerate().any(|(a,&(u,v))|
            self.reached[u]&&self.dist[u]+self.length[a]<self.dist[v]);
        !self.neg_cycle}
    pub fn run(&mut self,s:usize)->bool{self.init();self.add_source(s);self.start()}
    pub fn dist(&self,n:usize)->i64{self.dist[n]}
    pub fn pred_arc(&self,n:usize)->i64{self.pred[n]}
    pub fn pred_node(&self,n:usize)->i64{
        if self.pred[n]<0{-1}else{self.graph.arcs[self.pred[n] as usize].0 as i64}}
    pub fn reached(&self,n:usize)->bool{self.reached[n]}
    pub fn negative_cycle(&self)->bool{self.neg_cycle}
    pub fn path(&self,t:usize)->Vec<usize>{let mut p=Vec::new();let mut cur=t;
        while self.pred[cur]>=0{let a=self.pred[cur] as usize;
            p.push(a);cur=self.graph.arcs[a].0;}
        p.reverse();p}
}
pub fn check_bellman_ford_compile()->bool{
    // type-level surface: construction + every query compiles/runs
    let mut g=DiGraph::new(2);g.add_arc(0,1);
    let mut bf=BellmanFord::new(g,vec![3]);
    bf.run(0)&&bf.dist(1)==3&&bf.pred_node(1)==0&&bf.reached(1)}
pub fn check_bellman_ford_function_compile()->bool{
    bellman_ford(&sample().0,&sample().1,0)==vec![0,2,3,4]}
fn sample()->(DiGraph,Vec<i64>){let mut g=DiGraph::new(4);
    g.add_arc(0,1);g.add_arc(0,2);g.add_arc(1,2);g.add_arc(2,3);g.add_arc(1,3);
    (g,vec![2,5,1,1,6])}
/// Free-function form bellmanFord(graph,length,source,...).
pub fn bellman_ford(g:&DiGraph,length:&[i64],s:usize)->Vec<i64>{
    let mut bf=BellmanFord::new(g.clone(),length.to_vec());
    bf.run(s);(0..g.node_num).map(|n|bf.dist(n)).collect()}
pub fn check_bellman_ford()->bool{
    let (g,len)=sample();
    let mut bf=BellmanFord::new(g.clone(),len.clone());
    bf.init();bf.add_source(0);
    bf.start()&&bf.dist(3)==4&&bf.path(3).len()==3
    // negative arc without negative cycle
    &&{let mut g2=DiGraph::new(3);g2.add_arc(0,1);g2.add_arc(1,2);g2.add_arc(0,2);
       let mut bf2=BellmanFord::new(g2,vec![4,-3,5]);
       bf2.run(0)&&bf2.dist(2)==1&&!bf2.negative_cycle()}
    // unreachable node stays unreached
    &&{let mut g3=DiGraph::new(3);g3.add_arc(0,1);
       let mut bf3=BellmanFord::new(g3,vec![1]);
       bf3.run(0)&&!bf3.reached(2)&&bf3.dist(2)==INF}}
pub fn check_bellman_ford_negative_cycle()->bool{
    let mut g=DiGraph::new(3);
    g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,1);
    let mut bf=BellmanFord::new(g,vec![1,-2,1]);
    !bf.run(0)&&bf.negative_cycle()}
pub fn main()->i32{if check_bellman_ford_compile()
    &&check_bellman_ford_function_compile()&&check_bellman_ford()
    &&check_bellman_ford_negative_cycle(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bf(){assert_eq!(main(),0);}}
