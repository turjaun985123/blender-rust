//! Gomory-Hu tree test: all-pairs min cuts from n-1 tree edges.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/gomory_hu_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/gomory_hu_test.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: LEMON GomoryHu traits/preflow internals omitted; contraction algorithm with Edmonds-Karp min cuts and tree cutValue ported";
use std::collections::VecDeque;
/// GomoryHu tree (lemon/gomory_hu.h): n-1 min cuts encode all-pairs
/// min cut values; cutValue reads the minimum edge on the tree path.
#[derive(Clone,Debug)]
pub struct GomoryHu{
    pub node_num:usize,pub edges:Vec<(usize,usize,i64)>,
    pub tree:Vec<(usize,usize,i64)>}
impl GomoryHu{
    pub fn new(node_num:usize,edges:Vec<(usize,usize,i64)>)->Self{
        Self{node_num,edges,tree:Vec::new()}}
    fn min_cut(&self,s:usize,t:usize)->(i64,Vec<bool>){
        // Edmonds-Karp on the undirected graph (edge = two arcs)
        let n=self.node_num;
        let mut cap=vec![vec![0i64;n];n];
        for &(u,v,c) in &self.edges{cap[u][v]+=c;cap[v][u]+=c;}
        let mut flow=0i64;
        loop{
            let mut parent=vec![usize::MAX;n];
            let mut q=VecDeque::new();q.push_back(s);parent[s]=s;
            while let Some(u)=q.pop_front(){
                for v in 0..n{if cap[u][v]>0&&parent[v]==usize::MAX{
                    parent[v]=u;q.push_back(v);}}}
            if parent[t]==usize::MAX{break;}
            let mut aug=i64::MAX/4;let mut cur=t;
            while cur!=s{aug=aug.min(cap[parent[cur]][cur]);cur=parent[cur];}
            let mut cur=t;
            while cur!=s{cap[parent[cur]][cur]-=aug;
                cap[cur][parent[cur]]+=aug;cur=parent[cur];}
            flow+=aug;}
        // reachable set in residual graph = s side of min cut
        let mut inside=vec![false;n];
        let mut q=VecDeque::new();q.push_back(s);inside[s]=true;
        while let Some(u)=q.pop_front(){
            for v in 0..n{if cap[u][v]>0&&!inside[v]{
                inside[v]=true;q.push_back(v);}}}
        (flow,inside)}
    pub fn run(&mut self){
        let n=self.node_num;
        self.tree.clear();
        if n<2{return;}
        // Gomory-Hu contraction: parent array over supernodes
        let mut parent=vec![0usize;n];
        let mut tree_edges:Vec<(usize,usize,i64)>=Vec::new();
        for s in 1..n{
            let t=parent[s];
            let (value,inside)=self.min_cut(s,t);
            tree_edges.push((s,t,value));
            for i in 0..n{
                if i!=s&&parent[i]==t&&inside[i]{parent[i]=s;}}
            if inside[parent[t]]&&parent[t]!=t{
                // rewire: t keeps its parent unless it fell inside
                let p=parent[t];
                parent[t]=s;parent[s]=p;
                if let Some(e)=tree_edges.iter_mut()
                    .find(|e|(e.0==t&&e.1==p)||(e.0==p&&e.1==t)){
                    if e.0==t{e.0=s;}else{e.1=s;}}}}
        self.tree=tree_edges;}
    /// Minimum s-t cut value = min tree edge on path s..t.
    pub fn cut_value(&self,s:usize,t:usize)->i64{
        if s==t{return i64::MAX/4;}
        let n=self.node_num;
        let mut adj:Vec<Vec<(usize,i64)>>=vec![Vec::new();n];
        for &(u,v,c) in &self.tree{adj[u].push((v,c));adj[v].push((u,c));}
        let mut seen=vec![false;n];
        fn dfs(adj:&Vec<Vec<(usize,i64)>>,u:usize,t:usize,
               seen:&mut Vec<bool>,best:i64)->Option<i64>{
            if u==t{return Some(best);}
            seen[u]=true;
            for &(v,c) in &adj[u]{if !seen[v]{
                if let Some(r)=dfs(adj,v,t,seen,best.min(c)){return Some(r);}}}
            None}
        dfs(&adj,s,t,&mut seen,i64::MAX/4).unwrap_or(0)}
    pub fn tree_edges(&self)->&[(usize,usize,i64)]{&self.tree}
}
/// cutValue(graph,cap,inside) helper from the original test.
pub fn cut_value(edges:&[(usize,usize,i64)],inside:&[bool])->i64{
    edges.iter().filter(|&&(u,v,_)|inside[u]!=inside[v])
        .map(|&(_,_,c)|c).sum()}
pub fn check_gomory_hu_compile()->bool{
    let mut gh=GomoryHu::new(2,vec![(0,1,7)]);
    gh.run();gh.cut_value(0,1)==7&&gh.tree_edges().len()==1}
pub fn main()->i32{
    // square 0-1 (3), 1-2 (2), 2-3 (3), 3-0 (2), diagonal 0-2 (1)
    let edges=vec![(0,1,3),(1,2,2),(2,3,3),(3,0,2),(0,2,1)];
    let mut gh=GomoryHu::new(4,edges.clone());
    gh.run();
    let mut ok=check_gomory_hu_compile()&&gh.tree_edges().len()==3;
    // every pair: tree value equals a direct min-cut computation
    for s in 0..4{for t in 0..4{if s<t{
        let (direct,_)=gh.min_cut(s,t);
        ok=ok&&gh.cut_value(s,t)==direct;}}}
    // cutValue helper sanity
    ok=ok&&cut_value(&edges,&[true,false,false,false])==3+2+1;
    if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gh(){assert_eq!(main(),0);}}
