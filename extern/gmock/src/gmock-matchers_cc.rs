//! Port of upstream Blender file `extern/gmock/src/gmock-matchers.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 478 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock-matchers.cc";
pub const ORIGINAL_LINES: u32 = 478;
pub const STATUS: &str = "written-partial: UnorderedElementsAre DescribeTo/negation ostream text and MatchMatrix Randomize/NextGraph permutation search simplified; bipartite matching ported";

pub type MatchMatrix = Vec<Vec<bool>>;
pub type ElementMatcherPairs = Vec<(usize,usize)>;
/// FindMaxBipartiteMatching (Kuhn's augmenting-path algorithm).
pub fn find_max_bipartite_matching(g:&MatchMatrix)->ElementMatcherPairs{
 let n_right=g.iter().map(|r|r.len()).max().unwrap_or(0);
 let mut match_r:Vec<Option<usize>>=vec![None;n_right];
 fn try_k(u:usize,g:&MatchMatrix,seen:&mut Vec<bool>,match_r:&mut Vec<Option<usize>>)->bool{
  for v in 0..g[u].len(){ if g[u][v] && !seen[v]{seen[v]=true;
   if match_r[v].is_none()||try_k(match_r[v].unwrap(),g,seen,match_r){match_r[v]=Some(u);return true;}}}
  false}
 for u in 0..g.len(){let mut seen=vec![false;n_right];try_k(u,g,&mut seen,&mut match_r);}
 let mut pairs:Vec<(usize,usize)>=match_r.iter().enumerate().filter_map(|(v,u)|u.map(|u|(u,v))).collect();
 pairs.sort(); pairs}
pub fn format_matcher_description(matcher:&str,negation:bool)->String{
 if negation{format!("not ({})",matcher)}else{matcher.to_string()}}
#[derive(Clone,Debug)] pub struct UnorderedElementsAre { pub element_descriptions:Vec<String> }
impl UnorderedElementsAre{
 pub fn new(d:Vec<String>)->Self{Self{element_descriptions:d}}
 pub fn describe_to(&self)->String{format!("has {} elements where each element matches one of: {}",self.element_descriptions.len(),self.element_descriptions.join(", "))}
 pub fn describe_negation_to(&self)->String{format!("does not have {} elements matching in any order",self.element_descriptions.len())}
 /// VerifyMatchMatrix + FindPairing: full pairing exists iff matching covers all rows.
 pub fn verify(&self,g:&MatchMatrix)->bool{
   g.len()==self.element_descriptions.len() && find_max_bipartite_matching(g).len()==g.len()}
}
pub fn match_matrix_debug_string(g:&MatchMatrix)->String{
 g.iter().map(|r|r.iter().map(|&b|if b{'1'}else{'0'}).collect::<String>()).collect::<Vec<_>>().join("\n")}
/// Deterministic pseudo-random shuffle of matrix rows (Randomize analogue, seeded).
pub fn randomize_matrix(g:&mut MatchMatrix,mut seed:u64){
 for i in (1..g.len()).rev(){seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  let j=(seed>>33) as usize%(i+1); g.swap(i,j);}}
#[cfg(test)] mod tests{use super::*;#[test]fn bipartite(){
 let g=vec![vec![true,false],vec![true,true]];
 assert_eq!(find_max_bipartite_matching(&g).len(),2);
 let u=UnorderedElementsAre::new(vec!["a".into(),"b".into()]);assert!(u.verify(&g));
 assert!(!u.verify(&vec![vec![true,false],vec![true,false]]));}}
