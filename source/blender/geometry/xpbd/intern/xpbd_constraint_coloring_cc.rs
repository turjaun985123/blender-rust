//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/intern/xpbd_constraint_coloring.cc` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/intern/xpbd_constraint_coloring.cc";
pub const ORIGINAL_LINES: u32 = 98;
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

use std::collections::HashMap;
/// Greedy graph coloring: constraints sharing a point get different colors,
/// each constraint taking the smallest color unused by earlier neighbours.
pub fn color_constraints(groups:&[Vec<i32>])->(Vec<usize>,usize){
 let mut by_point:HashMap<i32,Vec<usize>>=HashMap::new();
 for(i,g)in groups.iter().enumerate(){for p in g{by_point.entry(*p).or_default().push(i);}}
 let mut colors=vec![0usize;groups.len()];let mut colors_num=0;
 for i in 0..groups.len(){
  let mut used=Vec::new();
  for p in &groups[i]{for &other in &by_point[p]{if other<i&&!used.contains(&colors[other]){used.push(colors[other]);}}}
  let mut best=0;while used.contains(&best){best+=1;}
  colors[i]=best;colors_num=colors_num.max(best+1);}
 (colors,colors_num)}
pub fn generic_constraint_coloring(groups:&[Vec<i32>])->ConstraintColoring{
 if groups.is_empty(){return ConstraintColoring::default();}
 let (assigned,n)=color_constraints(groups);
 let mut colors=vec![Vec::new();n];
 for(i,c)in assigned.into_iter().enumerate(){colors[c].push(i);}
 ConstraintColoring{colors}}
pub fn color_constraints_unary(affected:&[i32])->ConstraintColoring{
 generic_constraint_coloring(&affected.iter().map(|p|vec![*p]).collect::<Vec<_>>())}
pub fn color_constraints_binary(affected:&[[i32;2]])->ConstraintColoring{
 generic_constraint_coloring(&affected.iter().map(|p|p.to_vec()).collect::<Vec<_>>())}
pub fn color_constraints_n_ary(affected:&[Vec<i32>])->ConstraintColoring{generic_constraint_coloring(affected)}
pub fn color_constraints_all_independent(n:usize)->ConstraintColoring{
 ConstraintColoring{colors:vec![(0..n).collect()]}}
#[cfg(test)]mod tests{use super::*;
#[test]fn greedy(){assert_eq!(color_constraints_unary(&[0,0,1]).colors,vec![vec![0,2],vec![1]]);}
#[test]fn empty(){assert!(color_constraints_n_ary(&[]).colors.is_empty());}
#[test]fn independent(){assert_eq!(color_constraints_all_independent(3).colors,vec![vec![0,1,2]]);}}
