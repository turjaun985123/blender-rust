//! Circulation tests: feasible flow with bounds and demands.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/circulation_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/circulation_test.cc";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: LEMON Circulation traits/map customisation compile checks omitted; lower/upper/demand feasible-flow semantics ported via super-source max-flow";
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
/// Circulation: feasible flow with lower/upper bounds and demands,
/// reduced to max-flow with super source/sink, as in the original.
#[derive(Clone,Debug)]
pub struct Circulation{
    graph:DiGraph,lower:Vec<i64>,upper:Vec<i64>,demand:Vec<i64>,
    flow:Vec<i64>,feasible:bool}
impl Circulation{
    pub fn new(graph:DiGraph,lower:Vec<i64>,upper:Vec<i64>,demand:Vec<i64>)->Self{
        let m=graph.arcs.len();
        Self{graph,lower,upper,demand,flow:vec![0;m],feasible:false}}
    pub fn run(&mut self)->bool{
        let n=self.graph.node_num;
        let (ss,tt)=(n,n+1);
        // residual network over n+2 nodes, edges (to, cap, rev, orig arc)
        let mut adj:Vec<Vec<(usize,i64,usize,i64)>>=vec![Vec::new();n+2];
        fn add(adj:&mut Vec<Vec<(usize,i64,usize,i64)>>,
               u:usize,v:usize,cap:i64,orig:i64){
            let (i,j)=(adj[u].len(),adj[v].len());
            adj[u].push((v,cap,j,orig));adj[v].push((u,0,i,-1));}
        let mut balance=self.demand.clone(); // inflow - outflow required
        for a in 0..self.graph.arcs.len(){
            let (u,v)=self.graph.arcs[a];
            self.flow[a]=self.lower[a];
            balance[u]+=self.lower[a];   // lower flow leaves u...
            balance[v]-=self.lower[a];   // ...and enters v
            if self.upper[a]>self.lower[a]{
                add(&mut adj,u,v,self.upper[a]-self.lower[a],a as i64);}}
        let mut need=0i64;
        for i in 0..n{
            if balance[i]>0{add(&mut adj,i,tt,balance[i],-1);need+=balance[i];}
            else if balance[i]<0{add(&mut adj,ss,i,-balance[i],-1);}}
        // return arc tt->ss closes the circulation
        add(&mut adj,tt,ss,i64::MAX/4,-1);
        // Edmonds-Karp
        let mut sent=0i64;
        loop{
            let mut parent:Vec<Option<(usize,usize)>>=vec![None;n+2];
            let mut q=VecDeque::new();q.push_back(ss);parent[ss]=Some((ss,0));
            while let Some(u)=q.pop_front(){
                for (i,&(v,cap,_,_)) in adj[u].iter().enumerate(){
                    if cap>0&&parent[v].is_none(){
                        parent[v]=Some((u,i));q.push_back(v);}}}
            if parent[tt].is_none(){break;}
            let mut aug=i64::MAX/4;let mut cur=tt;
            while cur!=ss{let (u,i)=parent[cur].unwrap();
                aug=aug.min(adj[u][i].1);cur=u;}
            let mut cur=tt;
            while cur!=ss{let (u,i)=parent[cur].unwrap();
                let rev=adj[u][i].2;let orig=adj[u][i].3;
                adj[u][i].1-=aug;adj[cur][rev].1+=aug;
                if orig>=0{self.flow[orig as usize]+=aug;}
                cur=u;}
            sent+=aug;}
        self.feasible=sent>=need;
        self.feasible}
    pub fn flow(&self,a:usize)->i64{self.flow[a]}
    pub fn flow_map(&self)->&[i64]{&self.flow}
    pub fn feasible(&self)->bool{self.feasible}
    /// Verify bounds + demand satisfaction of the found flow.
    pub fn check(&self)->bool{
        if !self.feasible{return false;}
        let mut bal=vec![0i64;self.graph.node_num];
        for a in 0..self.graph.arcs.len(){
            if self.flow[a]<self.lower[a]||self.flow[a]>self.upper[a]{
                return false;}
            let (u,v)=self.graph.arcs[a];
            bal[u]-=self.flow[a];bal[v]+=self.flow[a];}
        bal==self.demand}
}
pub fn check_circulation_compile()->bool{
    let mut g=DiGraph::new(2);g.add_arc(0,1);g.add_arc(1,0);
    let mut c=Circulation::new(g,vec![0,0],vec![5,5],vec![0,0]);
    c.run()&&c.check()}
pub fn check_circulation()->bool{
    // triangle with lower bounds forcing circulation
    let mut g=DiGraph::new(3);
    g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,0);
    let mut c=Circulation::new(g.clone(),vec![1,0,0],vec![3,3,3],vec![0,0,0]);
    let ok=c.run()&&c.check()&&c.flow(0)>=1;
    // demand: node 0 supplies 2, node 2 demands 2
    let mut c2=Circulation::new(g.clone(),vec![0,0,0],vec![3,3,3],vec![-2,0,2]);
    let ok2=c2.run()&&c2.check();
    // infeasible: lower bound exceeds any return capacity
    let mut c3=Circulation::new(g,vec![5,0,0],vec![5,3,3],vec![0,0,0]);
    ok&&ok2&&!c3.run()}
pub fn main()->i32{if check_circulation_compile()&&check_circulation(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn circ(){assert_eq!(main(),0);}}
