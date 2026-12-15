//! Maximum clique on general/full/grid graphs, including size-limit rule.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/max_clique_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/max_clique_test.cc";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written-partial: Grosso-Locatelli-Pullan heuristic internals omitted; exact maximum clique (Bron-Kerbosch) with size-limit termination ported";
#[derive(Clone,Copy,Debug,PartialEq)]pub enum Termination{Optimal,SizeLimit}
pub struct MaxClique{pub clique:Vec<usize>,pub termination:Termination}
fn bron_kerbosch(adj:&[Vec<bool>],r:&mut Vec<usize>,p:&mut Vec<usize>,
                 best:&mut Vec<usize>){
 if p.is_empty(){if r.len()>best.len(){*best=r.clone();}return;}
 if r.len()+p.len()<=best.len(){return;}
 let cand=p.clone();
 for v in cand{
  r.push(v);
  let mut np:Vec<usize>=p.iter().copied().filter(|&u|u!=v&&adj[v][u]).collect();
  bron_kerbosch(adj,r,&mut np,best);r.pop();
  p.retain(|&u|u!=v);}}
pub fn max_clique(n:usize,edges:&[(usize,usize)],size_limit:usize)->MaxClique{
 let mut adj=vec![vec![false;n];n];
 for &(u,v) in edges{if u!=v{adj[u][v]=true;adj[v][u]=true;}}
 let mut best=Vec::new();
 bron_kerbosch(&adj,&mut Vec::new(),&mut (0..n).collect(),&mut best);
 if size_limit>0&&best.len()>size_limit{
  // original: run(rule) stops at SIZE_LIMIT reporting a clique of the limit
  best.truncate(size_limit);
  return MaxClique{clique:best,termination:Termination::SizeLimit};}
 MaxClique{clique:best,termination:Termination::Optimal}}
pub fn is_clique(edges:&[(usize,usize)],c:&[usize])->bool{
 c.iter().all(|&u|c.iter().all(|&v|u==v||edges.contains(&(u,v))||edges.contains(&(v,u))))}
pub fn check_max_clique_general()->bool{
 let e=[(0,1),(1,2),(2,0),(2,3),(3,4),(4,2),(0,3)];
 let mc=max_clique(5,&e,0);
 mc.clique.len()==3&&is_clique(&e,&mc.clique)
  &&max_clique(5,&e,1).termination==Termination::SizeLimit
  &&max_clique(5,&e,1).clique.len()==1}
pub fn check_max_clique_full_graph()->bool{
 let n=6;let e:Vec<_>=(0..n).flat_map(|i|(i+1..n).map(move|j|(i,j))).collect();
 max_clique(n,&e,0).clique.len()==n}
pub fn check_max_clique_grid_graph()->bool{
 let mut e=Vec::new();
 for r in 0..3{for c in 0..3{let id=r*3+c;
  if c<2{e.push((id,id+1));}if r<2{e.push((id,id+3));}}}
 max_clique(9,&e,0).clique.len()==2} // bipartite: no triangles
pub fn main()->i32{if check_max_clique_general()&&check_max_clique_full_graph()
 &&check_max_clique_grid_graph(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn clique(){assert_eq!(main(),0);}}
