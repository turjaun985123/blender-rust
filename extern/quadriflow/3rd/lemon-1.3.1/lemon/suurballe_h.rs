//! Suurballe's algorithm: k arc-disjoint shortest paths.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/suurballe.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/suurballe.h";
pub const ORIGINAL_LINES: u32 = 776;
pub const STATUS: &str = "written-partial: templated traits/heap/path customisation and ResidualDijkstra startFirst/start split omitted; successive residual-Dijkstra augmentation, potentials, flow and path decomposition ported";
use std::cmp::Reverse;
use std::collections::BinaryHeap;
/// Self-contained digraph the algorithm runs on.
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push((u,v));self.arcs.len()-1}
    pub fn source(&self,a:usize)->usize{self.arcs[a].0}
    pub fn target(&self,a:usize)->usize{self.arcs[a].1}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        (0..self.arcs.len()).filter(|&a|self.arcs[a].0==n).collect()}
}
pub type Length=i64;
/// Suurballe: k arc-disjoint shortest s-t paths (default k=2) via
/// successive residual Dijkstra runs with potentials, as upstream:
/// each augmentation flips flow on the residual shortest path, so
/// later paths may cancel earlier arcs. Flow is 0/1 per arc at the end
/// (after cancellation), paths are then decomposed from the flow.
#[derive(Clone,Debug)]
pub struct Suurballe{
    graph:DiGraph, length:Vec<Length>,
    flow:Vec<i32>, potential:Vec<Length>,
    paths:Vec<Vec<usize>>, source:usize, target:usize,
}
impl Suurballe{
    pub fn new(graph:DiGraph,length:Vec<Length>)->Self{
        let (m,n)=(graph.arcs.len(),graph.node_num);
        Self{graph,length,flow:vec![0;m],potential:vec![0;n],
            paths:Vec::new(),source:0,target:0}}
    pub fn init(&mut self,s:usize){self.source=s;
        for f in &mut self.flow{*f=0;}
        for p in &mut self.potential{*p=0;}
        self.paths.clear();}
    /// fullInit: also runs the initial Dijkstra from s (potentials).
    pub fn full_init(&mut self,s:usize){self.init(s);
        let (dist,_)=self.residual_dijkstra(s,usize::MAX);
        for i in 0..self.potential.len(){
            if dist[i]<Length::MAX/2{self.potential[i]=dist[i];}}}
    /// Residual Dijkstra: forward arcs with flow<1 cost +length,
    /// backward arcs with flow>0 cost -length; reduced costs via
    /// potentials keep the heap valid with negative residual arcs.
    fn residual_dijkstra(&self,s:usize,t:usize)->(Vec<Length>,Vec<Option<(usize,bool)>>){
        let n=self.graph.node_num;
        let mut dist=vec![Length::MAX/2;n];
        let mut pred:Vec<Option<(usize,bool)>>=vec![None;n]; // (arc, forward?)
        let mut heap=BinaryHeap::new();
        dist[s]=0;heap.push(Reverse((0i64,s)));
        while let Some(Reverse((d,u)))=heap.pop(){
            if d!=dist[u]{continue;}
            if u==t{break;}
            for a in 0..self.graph.arcs.len(){
                let (x,y)=self.graph.arcs[a];
                // forward residual arc x->y
                if x==u&&self.flow[a]<1{
                    let nd=d+self.length[a]+self.potential[x]-self.potential[y];
                    if nd<dist[y]{dist[y]=nd;pred[y]=Some((a,true));
                        heap.push(Reverse((nd,y)));}}
                // backward residual arc y->x cancelling flow
                if y==u&&self.flow[a]>0{
                    let nd=d-self.length[a]+self.potential[y]-self.potential[x];
                    if nd<dist[x]{dist[x]=nd;pred[x]=Some((a,false));
                        heap.push(Reverse((nd,x)));}}}}
        (dist,pred)}
    /// findFlow: augment one unit at a time up to k; returns how many
    /// disjoint paths were actually found.
    pub fn find_flow(&mut self,t:usize,k:usize)->usize{
        self.target=t;let s=self.source;let mut found=0;
        for _ in 0..k{
            let (dist,pred)=self.residual_dijkstra(s,t);
            if dist[t]>=Length::MAX/2{break;}
            // update potentials with reduced distances
            for i in 0..self.potential.len(){
                if dist[i]<Length::MAX/2{self.potential[i]+=dist[i];}}
            // augment along pred chain
            let mut cur=t;
            while cur!=s{
                let (a,fwd)=pred[cur].expect("path exists");
                if fwd{self.flow[a]+=1;cur=self.graph.source(a);}
                else{self.flow[a]-=1;cur=self.graph.target(a);}}
            found+=1;}
        found}
    /// findPaths: decompose unit flow into s-t paths.
    pub fn find_paths(&mut self){
        let mut rest=self.flow.clone();self.paths.clear();
        loop{
            let mut path=Vec::new();let mut cur=self.source;let mut ok=true;
            while cur!=self.target{
                let next=(0..self.graph.arcs.len()).find(|&a|
                    rest[a]>0&&self.graph.source(a)==cur);
                match next{Some(a)=>{rest[a]-=1;path.push(a);
                        cur=self.graph.target(a);}
                    None=>{ok=false;break;}}}
            if ok&&!path.is_empty(){self.paths.push(path);}else{break;}}}
    pub fn start(&mut self,t:usize,k:usize)->usize{
        let n=self.find_flow(t,k);self.find_paths();n}
    pub fn run(&mut self,s:usize,t:usize,k:usize)->usize{
        self.init(s);self.start(t,k)}
    pub fn total_length(&self)->Length{
        self.paths.iter().flatten().map(|&a|self.length[a]).sum()}
    pub fn flow(&self,arc:usize)->i32{self.flow[arc]}
    pub fn flow_map(&self)->&[i32]{&self.flow}
    pub fn potential(&self,node:usize)->Length{self.potential[node]}
    pub fn potential_map(&self)->&[Length]{&self.potential}
    pub fn path_num(&self)->usize{self.paths.len()}
    pub fn path(&self,i:usize)->&[usize]{&self.paths[i]}
    pub fn paths(&self)->&[Vec<usize>]{&self.paths}
}
/// Traits-customisation markers (SetFlowMap/SetPotentialMap/SetPath/
/// SetHeap in the original): here the maps are owned vectors, so the
/// setters simply replace them.
impl Suurballe{
    pub fn set_flow_map(&mut self,m:Vec<i32>){self.flow=m;}
    pub fn set_potential_map(&mut self,m:Vec<Length>){self.potential=m;}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn two_disjoint(){let mut g=DiGraph::new(4);
  // 0->1->3 (2), 0->2->3 (2), plus cross arc 1->2 tempting reuse
  g.add_arc(0,1);g.add_arc(1,3);g.add_arc(0,2);g.add_arc(2,3);g.add_arc(1,2);
  let mut s=Suurballe::new(g,vec![1,1,1,1,0]);
  assert_eq!(s.run(0,3,2),2);assert_eq!(s.path_num(),2);
  assert_eq!(s.total_length(),4);
  let used:Vec<usize>=s.paths().iter().flatten().copied().collect();
  let mut dedup=used.clone();dedup.sort();dedup.dedup();
  assert_eq!(used.len(),dedup.len());}}
