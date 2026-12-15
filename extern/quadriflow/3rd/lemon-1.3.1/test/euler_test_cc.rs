//! Euler trail tests: directed and undirected, open and closed.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/euler_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/euler_test.cc";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written-partial: DiEulerIt/EulerIt incremental iterator protocol over LEMON graph types omitted; Hierholzer trail construction and eulerian predicates ported";
/// Euler trail iterators (lemon/euler.h): DiEulerIt over a digraph and
/// EulerIt over an undirected graph, plus eulerian() checks.
#[derive(Clone,Debug,Default)]
pub struct DiGraph{pub node_num:usize,pub arcs:Vec<(usize,usize)>}
impl DiGraph{
    pub fn new(n:usize)->Self{Self{node_num:n,arcs:Vec::new()}}
    pub fn add_arc(&mut self,u:usize,v:usize)->usize{
        self.arcs.push((u,v));self.arcs.len()-1}
}
/// Hierholzer trail: arc ids in trail order, empty if none exists.
pub fn di_euler_trail(g:&DiGraph)->Vec<usize>{
    let n=g.node_num;
    let mut out_deg=vec![0i64;n];let mut in_deg=vec![0i64;n];
    let mut adj:Vec<Vec<usize>>=vec![Vec::new();n];
    for (a,&(u,v)) in g.arcs.iter().enumerate(){
        out_deg[u]+=1;in_deg[v]+=1;adj[u].push(a);}
    // start: node with out-in=1, else any node with arcs
    let mut start:Option<usize>=None;let mut diffs=0;
    for i in 0..n{match out_deg[i]-in_deg[i]{
        0=>{},1=>{start=Some(i);diffs+=1;},
        -1=>{diffs+=1;},_=>return Vec::new()}}
    if diffs>2{return Vec::new();}
    let start=start.or_else(||(0..n).find(|&i|out_deg[i]>0));
    let Some(start)=start else{return Vec::new()};
    let mut stack:Vec<(usize,Option<usize>)>=vec![(start,None)];
    let mut trail:Vec<usize>=Vec::new();
    while let Some(&(u,via))=stack.last(){
        if let Some(a)=adj[u].pop(){
            stack.push((g.arcs[a].1,Some(a)));}
        else{stack.pop();if let Some(a)=via{trail.push(a);}}}
    trail.reverse();
    if trail.len()!=g.arcs.len(){return Vec::new();}
    trail}
pub fn di_eulerian(g:&DiGraph)->bool{
    g.arcs.is_empty()||!di_euler_trail(g).is_empty()}
/// Undirected Euler trail over edges (u,v).
pub fn euler_trail(node_num:usize,edges:&[(usize,usize)])->Vec<usize>{
    let mut deg=vec![0usize;node_num];
    let mut adj:Vec<Vec<usize>>=vec![Vec::new();node_num];
    for (e,&(u,v)) in edges.iter().enumerate(){
        deg[u]+=1;deg[v]+=1;adj[u].push(e);adj[v].push(e);}
    let odd:Vec<usize>=(0..node_num).filter(|&i|deg[i]%2==1).collect();
    if odd.len()!=0&&odd.len()!=2{return Vec::new();}
    let start=odd.first().copied()
        .or_else(||(0..node_num).find(|&i|deg[i]>0));
    let Some(start)=start else{return Vec::new()};
    let mut used=vec![false;edges.len()];
    let mut stack:Vec<(usize,Option<usize>)>=vec![(start,None)];
    let mut trail=Vec::new();
    while let Some(&(u,via))=stack.last(){
        let next=adj[u].iter().copied().find(|&e|!used[e]);
        match next{Some(e)=>{used[e]=true;
                let (a,b)=edges[e];
                stack.push((if a==u{b}else{a},Some(e)));}
            None=>{stack.pop();if let Some(e)=via{trail.push(e);}}}}
    trail.reverse();
    if trail.len()!=edges.len(){return Vec::new();}
    trail}
pub fn eulerian(node_num:usize,edges:&[(usize,usize)])->bool{
    edges.is_empty()||!euler_trail(node_num,edges).is_empty()}
fn trail_valid_di(g:&DiGraph,trail:&[usize])->bool{
    trail.len()==g.arcs.len()
    &&trail.windows(2).all(|w|g.arcs[w[0]].1==g.arcs[w[1]].0)}
pub fn check_di_euler_it()->bool{
    // directed cycle: closed Euler trail
    let mut g=DiGraph::new(3);
    g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,0);
    let t=di_euler_trail(&g);
    let ok=di_eulerian(&g)&&trail_valid_di(&g,&t)
        &&g.arcs[t[2]].1==g.arcs[t[0]].0;
    // open trail 0->1->2->1
    let mut g2=DiGraph::new(3);
    g2.add_arc(0,1);g2.add_arc(1,2);g2.add_arc(2,1);
    let t2=di_euler_trail(&g2);
    // non-eulerian: two arcs out of 0, none back
    let mut g3=DiGraph::new(3);
    g3.add_arc(0,1);g3.add_arc(0,2);
    ok&&trail_valid_di(&g2,&t2)&&!di_eulerian(&g3)}
pub fn check_euler_it()->bool{
    // square with a diagonal: exactly two odd-degree nodes
    let edges=[(0,1),(1,2),(2,3),(3,0),(0,2)];
    let t=euler_trail(4,&edges);
    let mut seen=t.clone();seen.sort();
    let ok=eulerian(4,&edges)&&seen==vec![0,1,2,3,4];
    // star K1,3: four odd nodes, no trail
    ok&&!eulerian(4,&[(0,1),(0,2),(0,3)])
        // triangle: closed trail
        &&eulerian(3,&[(0,1),(1,2),(2,0)])}
pub fn main()->i32{if check_di_euler_it()&&check_euler_it(){0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn euler(){assert_eq!(main(),0);}}
