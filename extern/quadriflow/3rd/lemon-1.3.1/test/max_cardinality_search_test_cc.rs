//! Maximum cardinality search ordering and cardinality bookkeeping.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/max_cardinality_search_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/max_cardinality_search_test.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: LEMON heap/map template variants omitted; weighted maximum cardinality search with processed/cardinality/next-node queries ported";
#[derive(Clone,Debug)]
pub struct MaxCardinalitySearch{pub order:Vec<usize>,pub cardinality:Vec<i64>,
 pub processed:Vec<bool>}
impl MaxCardinalitySearch{
 /// arcs with weights; repeatedly process the unprocessed node of maximum
 /// cardinality (sum of weights from processed neighbours), ties by id.
 pub fn run(n:usize,arcs:&[(usize,usize,i64)],start:usize)->Self{
  let mut card=vec![0i64;n];let mut processed=vec![false;n];let mut order=Vec::new();
  let mut next=Some(start);
  while let Some(u)=next{processed[u]=true;order.push(u);
   for &(a,b,w) in arcs{if a==u&&!processed[b]{card[b]+=w;}
     if b==u&&!processed[a]{card[a]+=w;}}
   next=(0..n).filter(|&x|!processed[x])
     .max_by(|&x,&y|card[x].cmp(&card[y]).then(y.cmp(&x)));}
  Self{order,cardinality:card,processed}}
 pub fn processed(&self,n:usize)->bool{self.processed[n]}
 pub fn cardinality(&self,n:usize)->i64{self.cardinality[n]}}
pub fn check_with_int_map()->bool{
 // s=0 connected to a=1 (w2); a to x=2 (w2), y=3 (w4): order 0,1,3,2
 let arcs=[(0,1,2),(1,2,2),(1,3,4),(2,3,1)];
 let m=MaxCardinalitySearch::run(4,&arcs,0);
 m.order==vec![0,1,3,2]&&m.processed(0)&&m.cardinality(3)>=4}
pub fn check_with_const1_map()->bool{
 let arcs=[(0,1,1),(1,2,1),(1,3,1),(2,3,1)];
 let m=MaxCardinalitySearch::run(4,&arcs,0);
 m.order.len()==4&&m.order[0]==0&&m.order[1]==1}
impl MaxCardinalitySearch{
 pub fn next_node(&self)->Option<usize>{
  self.order.iter().copied().find(|&n|!self.processed[n])
   .or_else(||self.processed.iter().position(|&p|!p))}}
pub fn check_processed_progression()->bool{
 let arcs=[(0,1,1),(1,2,1),(2,3,1)];
 let m=MaxCardinalitySearch::run(4,&arcs,0);
 m.order==vec![0,1,2,3]&&(0..4).all(|n|m.processed(n))}
pub fn main()->i32{if check_with_int_map()&&check_with_const1_map()&&check_processed_progression(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn mcs(){assert_eq!(main(),0);}}
