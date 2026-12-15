//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/adjacent-matrix.cpp";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Link{pub id:i32,pub weight:f64}
pub type AdjacentMatrix=Vec<Vec<Link>>;
pub fn dedge_next_3(e:i32)->i32{(e/3)*3+(e+1)%3}
/// f: faces; v2e/e2e directed-edge tables (-1 = none). Uniform weight 1.
pub fn generate_adjacency_matrix_uniform(f:&[[i32;3]],v2e:&[i32],e2e:&[i32],_non_manifold:&[i32])->AdjacentMatrix{
 let mut adj=vec![Vec::new();v2e.len()];
 for i in 0..v2e.len(){let start=v2e[i];if start==-1{continue}let mut edge=start;loop{
   let base=(edge%3)as usize;let face=(edge/3)as usize;let opp=e2e[edge as usize];let next=if opp==-1{-1}else{dedge_next_3(opp)};
   if adj[i].is_empty(){adj[i].push(Link{id:f[face][(base+2)%3],weight:1.0})}
   if opp==-1||next!=start{adj[i].push(Link{id:f[face][(base+1)%3],weight:1.0});if opp==-1{break}}
   edge=next;if edge==start{break}}}adj}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let f=[[0,1,2]];let adj=generate_adjacency_matrix_uniform(&f,&[0,1,2],&[-1,-1,-1],&[0,0,0]);assert_eq!(adj[0].len(),2);}}
