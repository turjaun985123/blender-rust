//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_coloring.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_coloring.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";


/// Indices within one color are independent and may run in parallel.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ConstraintColoring{pub colors:Vec<Vec<usize>>}
impl ConstraintColoring{
 pub fn colors_num(&self)->usize{self.colors.len()}
 pub fn constraints_num(&self)->usize{self.colors.iter().map(|c|c.len()).sum()}
 pub fn is_valid_partition(&self,n:usize)->bool{
  let mut seen=vec![false;n];
  for c in &self.colors{for &i in c{if i>=n||seen[i]{return false;}seen[i]=true;}}
  seen.iter().all(|s|*s)}}
#[cfg(test)]mod tests{use super::*;#[test]fn partition(){let c=ConstraintColoring{colors:vec![vec![0,2],vec![1]]};assert!(c.is_valid_partition(3));assert_eq!(c.constraints_num(),3);}}
