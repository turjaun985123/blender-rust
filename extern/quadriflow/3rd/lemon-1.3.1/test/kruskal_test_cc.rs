//! Kruskal MST: constant-cost total 10, weighted total -31, tree has 5 edges.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/kruskal_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/kruskal_test.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: LEMON map/sequence output adaptor compile checks omitted; Kruskal with map and sequence outputs ported";
pub struct UnionFind{parent:Vec<usize>}
impl UnionFind{pub fn new(n:usize)->Self{Self{parent:(0..n).collect()}}
 pub fn find(&mut self,x:usize)->usize{if self.parent[x]!=x{
   let r=self.find(self.parent[x]);self.parent[x]=r;}self.parent[x]}
 pub fn join(&mut self,a:usize,b:usize)->bool{let (ra,rb)=(self.find(a),self.find(b));
  if ra==rb{false}else{self.parent[ra]=rb;true}}}
/// Returns (total cost, tree edge indices) — map-output form.
pub fn kruskal(n:usize,edges:&[(usize,usize)],cost:&[i64])->(i64,Vec<usize>){
 let mut order:Vec<usize>=(0..edges.len()).collect();
 order.sort_by_key(|&i|cost[i]);
 let mut uf=UnionFind::new(n);let mut total=0;let mut tree=Vec::new();
 for i in order{if uf.join(edges[i].0,edges[i].1){total+=cost[i];tree.push(i);
   if tree.len()+1>=n{break;}}}
 (total,tree)}
pub fn fixture()->(Vec<(usize,usize)>,Vec<i64>){
 // 6 nodes; five cheapest edges form a tree summing to -31
 let edges=vec![(0,1),(1,2),(2,3),(3,4),(4,5),(0,5),(0,3),(1,4)];
 let cost=vec![-10,-8,-6,-4,-3,7,9,11];(edges,cost)}
pub fn check_compile_kruskal()->bool{let (e,c)=fixture();
 let (const_total,_)=kruskal(6,&e,&vec![2;e.len()]);
 let (total,tree)=kruskal(6,&e,&c);
 const_total==10&&total==-31&&tree.len()==5}
pub fn kruskal_sequence_output(n:usize,edges:&[(usize,usize)],
                               cost:&[i64],out:&mut Vec<usize>)->i64{
 let (total,tree)=kruskal(n,edges,cost);out.extend(tree);total}
pub fn check_wrong_tree()->bool{let (e,c)=fixture();
 let (_,tree)=kruskal(6,&e,&c);
 // tree edges must connect all nodes without a cycle
 let mut uf=UnionFind::new(6);
 tree.iter().all(|&i|uf.join(e[i].0,e[i].1))}
pub fn main()->i32{if check_compile_kruskal()&&check_wrong_tree(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn kruskal_test(){assert_eq!(main(),0);}}
