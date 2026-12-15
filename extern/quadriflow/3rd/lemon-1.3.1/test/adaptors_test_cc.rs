//! Graph adaptor tests: reverse, sub, filter, undirector, residual, split, orienter.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/adaptors_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/adaptors_test.cc";
pub const ORIGINAL_LINES: u32 = 1468;
pub const STATUS: &str = "written-partial: LEMON adaptor template types over Smart/List graphs and map-reference identity checks omitted; reverse/sub/filter/undirector/residual/split/orienter/combining semantics ported on a self-contained digraph";
/// Self-contained digraph/graph the adaptor checks run on.
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub nodes:Vec<bool>,pub arcs:Vec<Option<(usize,usize)>>}
impl DiGraph{
    pub fn new()->Self{Self::default()}
    pub fn add_node(&mut self)->usize{self.nodes.push(true);self.nodes.len()-1}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push(Some((u,v)));self.arcs.len()-1}
    pub fn live_nodes(&self)->Vec<usize>{
        (0..self.nodes.len()).filter(|&n|self.nodes[n]).collect()}
    pub fn live_arcs(&self)->Vec<(usize,usize,usize)>{
        self.arcs.iter().enumerate().filter_map(|(i,a)|a.map(|(u,v)|(i,u,v))).collect()}
    pub fn arc_count(&self)->usize{self.live_arcs().len()}
    pub fn node_count(&self)->usize{self.live_nodes().len()}
    pub fn out_arcs(&self,n:usize)->Vec<usize>{
        self.live_arcs().iter().filter(|&&(_,u,_)|u==n).map(|&(i,_,_)|i).collect()}
    pub fn in_arcs(&self,n:usize)->Vec<usize>{
        self.live_arcs().iter().filter(|&&(_,_,v)|v==n).map(|&(i,_,_)|i).collect()}
}
fn sample()->DiGraph{let mut g=DiGraph::new();
    for _ in 0..4{g.add_node();}
    g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,0);g.add_arc(2,3);g.add_arc(0,3);g}
/// ReverseDigraph: every arc flipped.
pub fn reverse(g:&DiGraph)->DiGraph{let mut r=DiGraph::new();
    r.nodes=g.nodes.clone();
    r.arcs=g.arcs.iter().map(|a|a.map(|(u,v)|(v,u))).collect();r}
pub fn check_reverse_digraph()->bool{let g=sample();let r=reverse(&g);
    r.arc_count()==g.arc_count()
    &&r.live_arcs().iter().all(|&(i,u,v)|g.arcs[i]==Some((v,u)))
    &&reverse(&r).arcs==g.arcs}
/// SubDigraph: node/arc filter maps.
pub fn sub_digraph(g:&DiGraph,node_on:&[bool],arc_on:&[bool])->DiGraph{
    let mut s=DiGraph::new();s.nodes=node_on.to_vec();
    s.arcs=g.arcs.iter().enumerate().map(|(i,a)|match a{
        Some((u,v)) if arc_on[i]&&node_on[*u]&&node_on[*v]=>Some((*u,*v)),
        _=>None}).collect();s}
pub fn check_sub_digraph()->bool{let g=sample();
    let s=sub_digraph(&g,&[true,true,true,false],&[true;5]);
    s.node_count()==3&&s.arc_count()==3}
pub fn check_filter_nodes1()->bool{let g=sample();
    // FilterNodes with a node map only: arcs to filtered nodes vanish
    let s=sub_digraph(&g,&[true,false,true,true],&[true;5]);
    s.live_arcs().iter().all(|&(_,u,v)|u!=1&&v!=1)&&s.arc_count()==2}
pub fn check_filter_arcs()->bool{let g=sample();
    let s=sub_digraph(&g,&[true;4],&[true,false,true,false,true]);
    s.arc_count()==3&&s.node_count()==4}
/// Undirector: each arc becomes an undirected edge (both directions).
pub fn undirector(g:&DiGraph)->DiGraph{let mut u=DiGraph::new();
    u.nodes=g.nodes.clone();
    for (_,a,b) in g.live_arcs(){u.add_arc(a,b);u.add_arc(b,a);}u}
pub fn check_undirector()->bool{let g=sample();let u=undirector(&g);
    u.arc_count()==2*g.arc_count()
    &&(0..4).all(|n|u.out_arcs(n).len()==u.in_arcs(n).len())}
/// ResidualDigraph: forward arcs with capacity-flow>0, backward arcs
/// where flow>0.
pub fn residual(g:&DiGraph,cap:&[i64],flow:&[i64])->DiGraph{
    let mut r=DiGraph::new();r.nodes=g.nodes.clone();
    for (i,u,v) in g.live_arcs(){
        if cap[i]-flow[i]>0{r.add_arc(u,v);}
        if flow[i]>0{r.add_arc(v,u);}}r}
pub fn check_residual_digraph()->bool{let g=sample();
    let r=residual(&g,&[1;5],&[1,0,0,1,0]);
    // saturated arcs 0,3 contribute only backward; others forward
    r.arc_count()==5&&r.live_arcs().iter().any(|&(_,u,v)|(u,v)==(1,0))
    &&r.live_arcs().iter().any(|&(_,u,v)|(u,v)==(1,2))}
/// SplitNodes: node n -> in-node n, out-node n+N; original arcs go
/// out(u)->in(v), plus the split arc in(n)->out(n).
pub fn split_nodes(g:&DiGraph)->DiGraph{let n=g.nodes.len();
    let mut s=DiGraph::new();s.nodes=vec![true;2*n];
    for i in 0..n{s.add_arc(i,i+n);}
    for (_,u,v) in g.live_arcs(){s.add_arc(u+n,v);}s}
pub fn check_split_nodes()->bool{let g=sample();let s=split_nodes(&g);
    s.node_count()==8&&s.arc_count()==4+g.arc_count()
    &&s.live_arcs().iter().filter(|&&(_,u,v)|v==u+4).count()==4}
/// SubGraph / FilterNodes2 / FilterEdges: undirected variants, checked
/// through the undirector view.
pub fn check_sub_graph()->bool{let g=undirector(&sample());
    let s=sub_digraph(&g,&[true,true,true,false],&vec![true;g.arcs.len()]);
    s.node_count()==3&&s.live_arcs().iter().all(|&(_,u,v)|u<3&&v<3)}
pub fn check_filter_nodes2()->bool{let g=undirector(&sample());
    let s=sub_digraph(&g,&[false,true,true,true],&vec![true;g.arcs.len()]);
    s.live_arcs().iter().all(|&(_,u,v)|u!=0&&v!=0)}
pub fn check_filter_edges()->bool{let g=undirector(&sample());
    let mut on=vec![false;g.arcs.len()];on[0]=true;on[1]=true;
    let s=sub_digraph(&g,&[true;4],&on);s.arc_count()==2}
/// Orienter: orient each undirected edge by a direction map.
pub fn orienter(edges:&[(usize,usize)],dir:&[bool])->DiGraph{
    let mut g=DiGraph::new();
    let n=edges.iter().flat_map(|&(u,v)|[u,v]).max().map_or(0,|m|m+1);
    g.nodes=vec![true;n];
    for (i,&(u,v)) in edges.iter().enumerate(){
        if dir[i]{g.add_arc(u,v);}else{g.add_arc(v,u);}}g}
pub fn check_orienter()->bool{
    let g=orienter(&[(0,1),(1,2),(2,0)],&[true,false,true]);
    g.arcs[0]==Some((0,1))&&g.arcs[1]==Some((2,1))&&g.arcs[2]==Some((2,0))}
/// Combining adaptors: reverse of a filtered subdigraph, undirector
/// of a residual digraph, split of a reverse.
pub fn check_combining_adaptors()->bool{let g=sample();
    let s=sub_digraph(&g,&[true,true,true,false],&[true;5]);
    let rs=reverse(&s);
    rs.arc_count()==s.arc_count()
    &&rs.live_arcs().iter().all(|&(i,u,v)|s.arcs[i]==Some((v,u)))
    &&undirector(&residual(&g,&[1;5],&[0;5])).arc_count()==2*g.arc_count()
    &&split_nodes(&reverse(&g)).arc_count()==4+g.arc_count()}
pub fn main()->i32{
    if check_reverse_digraph()&&check_sub_digraph()&&check_filter_nodes1()
        &&check_filter_arcs()&&check_undirector()&&check_residual_digraph()
        &&check_split_nodes()&&check_sub_graph()&&check_filter_nodes2()
        &&check_filter_edges()&&check_orienter()&&check_combining_adaptors(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn adaptors(){assert_eq!(main(),0);}}
