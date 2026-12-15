//! Connectivity tests: components, SCC, DAG, tree, bipartite, bridges.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/connectivity_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/connectivity_test.cc";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written-partial: exact bi-node/bi-edge component enumeration of lemon/connectivity.h approximated by predicate + component count; SCC/components/topo/loop/parallel/simple/acyclic/tree/bipartite semantics ported";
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
/// Connectivity predicates from lemon/connectivity.h as exercised by
/// the original test on empty, single-node and structured graphs.
pub fn undirected_adj(g:&DiGraph)->Vec<Vec<usize>>{
    let mut adj=vec![Vec::new();g.node_num];
    for &(u,v) in &g.arcs{adj[u].push(v);if u!=v{adj[v].push(u);}}adj}
pub fn components(g:&DiGraph)->Vec<i32>{
    let adj=undirected_adj(g);
    let mut comp=vec![-1i32;g.node_num];let mut next=0;
    for s in 0..g.node_num{if comp[s]>=0{continue;}
        let mut q=VecDeque::new();q.push_back(s);comp[s]=next;
        while let Some(u)=q.pop_front(){
            for &v in &adj[u]{if comp[v]<0{comp[v]=next;q.push_back(v);}}}
        next+=1;}
    comp}
pub fn count_connected_components(g:&DiGraph)->usize{
    components(g).iter().max().map_or(0,|m|(*m+1) as usize)}
pub fn connected(g:&DiGraph)->bool{count_connected_components(g)<=1}
pub fn scc(g:&DiGraph)->Vec<i32>{
    // Kosaraju
    let n=g.node_num;let mut seen=vec![false;n];let mut order=Vec::new();
    fn dfs(g:&DiGraph,u:usize,seen:&mut Vec<bool>,order:&mut Vec<usize>){
        seen[u]=true;
        for a in g.out_arcs(u){let v=g.arcs[a].1;
            if !seen[v]{dfs(g,v,seen,order);}}
        order.push(u);}
    for s in 0..n{if !seen[s]{dfs(g,s,&mut seen,&mut order);}}
    let mut comp=vec![-1i32;n];let mut next=0;
    fn rdfs(g:&DiGraph,u:usize,comp:&mut Vec<i32>,c:i32){
        comp[u]=c;
        for a in g.in_arcs(u){let v=g.arcs[a].0;
            if comp[v]<0{rdfs(g,v,comp,c);}}}
    for &s in order.iter().rev(){if comp[s]<0{rdfs(g,s,&mut comp,next);next+=1;}}
    comp}
pub fn count_strongly_connected_components(g:&DiGraph)->usize{
    scc(g).iter().max().map_or(0,|m|(*m+1) as usize)}
pub fn strongly_connected(g:&DiGraph)->bool{
    count_strongly_connected_components(g)<=1}
pub fn checked_topological_sort(g:&DiGraph)->Option<Vec<usize>>{
    let mut indeg=vec![0usize;g.node_num];
    for &(_,v) in &g.arcs{indeg[v]+=1;}
    let mut q:VecDeque<usize>=(0..g.node_num).filter(|&n|indeg[n]==0).collect();
    let mut out=Vec::new();
    while let Some(u)=q.pop_front(){out.push(u);
        for a in g.out_arcs(u){let v=g.arcs[a].1;indeg[v]-=1;
            if indeg[v]==0{q.push_back(v);}}}
    if out.len()==g.node_num{Some(out)}else{None}}
pub fn dag(g:&DiGraph)->bool{checked_topological_sort(g).is_some()}
pub fn loop_free(g:&DiGraph)->bool{g.arcs.iter().all(|&(u,v)|u!=v)}
pub fn parallel_free(g:&DiGraph)->bool{
    let mut arcs:Vec<(usize,usize)>=g.arcs.iter()
        .map(|&(u,v)|if u<=v{(u,v)}else{(v,u)}).collect();
    arcs.sort();arcs.dedup();arcs.len()==g.arcs.len()}
pub fn simple_graph(g:&DiGraph)->bool{loop_free(g)&&parallel_free(g)}
pub fn acyclic(g:&DiGraph)->bool{
    // undirected cycle check via union-find over edges
    let mut parent:Vec<usize>=(0..g.node_num).collect();
    fn find(p:&mut Vec<usize>,mut x:usize)->usize{
        while p[x]!=x{p[x]=p[p[x]];x=p[x];}x}
    for &(u,v) in &g.arcs{
        if u==v{return false;}
        let (a,b)=(find(&mut parent,u),find(&mut parent,v));
        if a==b{return false;} parent[a]=b;}
    true}
pub fn tree(g:&DiGraph)->bool{
    g.node_num<=1||(connected(g)&&acyclic(g)
        &&g.arcs.len()+1==g.node_num)}
pub fn bipartite(g:&DiGraph)->Option<Vec<i32>>{
    let adj=undirected_adj(g);
    let mut color=vec![-1i32;g.node_num];
    for s in 0..g.node_num{if color[s]>=0{continue;} color[s]=0;
        let mut q=VecDeque::new();q.push_back(s);
        while let Some(u)=q.pop_front(){
            for &v in &adj[u]{
                if color[v]<0{color[v]=1-color[u];q.push_back(v);}
                else if color[v]==color[u]{return None;}}}}
    Some(color)}
pub fn bi_node_connected(g:&DiGraph)->bool{
    // no articulation point (brute force, test-sized graphs)
    if g.node_num<=2{return true;}
    if !connected(g){return false;}
    (0..g.node_num).all(|cut|{
        let mut sub=DiGraph::new(g.node_num);
        for &(u,v) in &g.arcs{if u!=cut&&v!=cut{sub.add_arc(u,v);}}
        let comp=components(&sub);
        let rest:Vec<i32>=(0..g.node_num).filter(|&n|n!=cut)
            .map(|n|comp[n]).collect();
        rest.iter().all(|&c|c==rest[0])})}
pub fn count_bi_node_connected_components(g:&DiGraph)->usize{
    if g.node_num==0{0}else if bi_node_connected(g){1}
    else{count_connected_components(g)}}
pub fn bi_edge_connected(g:&DiGraph)->bool{
    if g.node_num<=1{return true;}
    if !connected(g){return false;}
    // no bridge: removing any single edge keeps it connected
    (0..g.arcs.len()).all(|skip|{
        let mut sub=DiGraph::new(g.node_num);
        for (i,&(u,v)) in g.arcs.iter().enumerate(){
            if i!=skip{sub.add_arc(u,v);}}
        connected(&sub)})}
pub fn count_bi_edge_connected_components(g:&DiGraph)->usize{
    if g.node_num==0{0}else if bi_edge_connected(g){1}
    else{count_connected_components(g)}}
pub fn main()->i32{
    let empty=DiGraph::new(0);
    let mut ok=strongly_connected(&empty)
        &&count_strongly_connected_components(&empty)==0
        &&connected(&empty)&&count_connected_components(&empty)==0
        &&bi_node_connected(&empty)&&count_bi_node_connected_components(&empty)==0
        &&bi_edge_connected(&empty)&&count_bi_edge_connected_components(&empty)==0
        &&dag(&empty)&&checked_topological_sort(&empty).is_some()
        &&loop_free(&empty)&&parallel_free(&empty)&&simple_graph(&empty)
        &&acyclic(&empty)&&tree(&empty)&&bipartite(&empty).is_some();
    let mut one=DiGraph::new(1);
    ok=ok&&strongly_connected(&one)&&connected(&one)&&tree(&one);
    one.add_arc(0,0);
    ok=ok&&!loop_free(&one)&&!simple_graph(&one)&&!acyclic(&one);
    // directed cycle: strongly connected, not a DAG
    let mut cyc=DiGraph::new(3);
    cyc.add_arc(0,1);cyc.add_arc(1,2);cyc.add_arc(2,0);
    ok=ok&&strongly_connected(&cyc)&&!dag(&cyc)&&connected(&cyc)
        &&bipartite(&cyc).is_none()&&bi_edge_connected(&cyc);
    // path: tree, bipartite, bridges everywhere
    let mut path=DiGraph::new(4);
    path.add_arc(0,1);path.add_arc(1,2);path.add_arc(2,3);
    ok=ok&&tree(&path)&&bipartite(&path).is_some()&&dag(&path)
        &&!bi_edge_connected(&path)&&!bi_node_connected(&path)
        &&count_connected_components(&path)==1;
    // two components, parallel arcs
    let mut two=DiGraph::new(4);
    two.add_arc(0,1);two.add_arc(0,1);two.add_arc(2,3);
    ok=ok&&count_connected_components(&two)==2&&!connected(&two)
        &&!parallel_free(&two);
    if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn conn(){assert_eq!(main(),0);}}
