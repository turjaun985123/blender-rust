//! Maximum, maximum-weight and maximum-weight perfect matching validity and size.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/matching_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/matching_test.cc";
pub const ORIGINAL_LINES: u32 = 449;
pub const STATUS: &str = "written-partial: Edmonds blossom internals and Gallai-Edmonds status computation omitted; exact maximum/weighted/perfect matching by enumeration on test-sized graphs ported";
/// Exact matching by edge-subset enumeration (test-sized graphs); returns
/// chosen edge indices maximising (cardinality, weight) lexicographically,
/// or weight alone when `weighted`, optionally requiring perfection.
pub fn matching(n:usize,edges:&[(usize,usize)],weight:&[i64],
                weighted:bool,perfect:bool)->Option<Vec<usize>>{
 let mut best:Option<(i64,i64,Vec<usize>)>=None;
 for mask in 0..(1usize<<edges.len()){
  let chosen:Vec<usize>=(0..edges.len()).filter(|i|mask>>i&1==1).collect();
  let mut used=vec![false;n];let mut ok=true;
  for &i in &chosen{let (u,v)=edges[i];
   if used[u]||used[v]{ok=false;break;}used[u]=true;used[v]=true;}
  if !ok{continue;}
  if perfect&&used.iter().any(|&x|!x){continue;}
  let w:i64=chosen.iter().map(|&i|weight[i]).sum();
  let key=if weighted{(w,chosen.len() as i64)}else{(chosen.len() as i64,w)};
  if best.as_ref().map_or(true,|(a,b,_)|key>(*a,*b)){
   best=Some((key.0,key.1,chosen));}}
 best.map(|(_,_,c)|c)}
pub fn check_matching_valid(n:usize,edges:&[(usize,usize)],m:&[usize])->bool{
 let mut mate=vec![usize::MAX;n];
 for &i in m{let (u,v)=edges[i];
  if mate[u]!=usize::MAX||mate[v]!=usize::MAX{return false;}
  mate[u]=v;mate[v]=u;}
 m.iter().all(|&i|mate[edges[i].0]==edges[i].1&&mate[edges[i].1]==edges[i].0)}
pub fn fixture()->(usize,Vec<(usize,usize)>,Vec<i64>){
 // 8 nodes: two squares linked; perfect matching exists
 let e=vec![(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(3,4),(0,7)];
 let w=vec![5,1,5,1,5,1,5,1,100,1];(8,e,w)}
pub fn check_max_matching()->bool{let (n,e,w)=fixture();
 let m=matching(n,&e,&w,false,false).unwrap();
 m.len()==4&&check_matching_valid(n,&e,&m)}
pub fn check_weighted_matching()->bool{let (n,e,w)=fixture();
 let m=matching(n,&e,&w,true,false).unwrap();
 check_matching_valid(n,&e,&m)&&m.contains(&8)} // the weight-100 edge
pub fn check_weighted_perfect_matching()->bool{let (n,e,w)=fixture();
 match matching(n,&e,&w,true,true){Some(m)=>m.len()==4
   &&check_matching_valid(n,&e,&m),None=>false}}
pub fn main()->i32{if check_max_matching()&&check_weighted_matching()
 &&check_weighted_perfect_matching(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn matching_test(){assert_eq!(main(),0);}}
