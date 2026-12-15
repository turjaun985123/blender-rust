//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_coloring_utils.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_coloring_utils.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)]
pub struct ConstraintColoring{pub colors:Vec<Vec<usize>>}
pub fn color_greedy(groups:&[Vec<i32>])->ConstraintColoring{
 if groups.is_empty(){return ConstraintColoring::default();}
 let mut assigned=vec![usize::MAX;groups.len()];
 for i in 0..groups.len(){
  let mut used=Vec::new();
  for j in 0..i{if groups[i].iter().any(|p|groups[j].contains(p))&&!used.contains(&assigned[j]){used.push(assigned[j]);}}
  let mut c=0;while used.contains(&c){c+=1;}assigned[i]=c;
 }
 let n=assigned.iter().max().map(|m|m+1).unwrap_or(0);
 let mut colors=vec![Vec::new();n];
 for(i,c)in assigned.into_iter().enumerate(){colors[c].push(i);}
 ConstraintColoring{colors}}
pub fn color_unary(points:&[i32])->ConstraintColoring{color_greedy(&points.iter().map(|p|vec![*p]).collect::<Vec<_>>())}
pub fn color_binary(pairs:&[[i32;2]])->ConstraintColoring{color_greedy(&pairs.iter().map(|p|p.to_vec()).collect::<Vec<_>>())}
pub fn color_all_independent(n:usize)->ConstraintColoring{ConstraintColoring{colors:vec![(0..n).collect()]}}

pub fn color_constraints_unary(affected:&[i32])->ConstraintColoring{color_unary(affected)}
pub fn color_constraints_binary(affected:&[[i32;2]])->ConstraintColoring{color_binary(affected)}
pub fn color_constraints_n_ary(affected:&[Vec<i32>])->ConstraintColoring{color_greedy(affected)}
pub fn color_constraints_all_independent(n:usize)->ConstraintColoring{color_all_independent(n)}
#[cfg(test)]mod tests{use super::*;#[test]fn binary(){let c=color_constraints_binary(&[[0,1],[1,2],[3,4]]);assert_eq!(c.colors,vec![vec![0,2],vec![1]]);}}
