//! Rust port of upstream Blender file `source/blender/blenlib/BLI_ordered_edge.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_ordered_edge.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Order-agnostic mesh edge key for hash maps: the two vertex indices
//! are stored low-first so (a, b) and (b, a) are the same key.

use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrderedEdge {
    pub v_low: i32,
    pub v_high: i32,
}

impl OrderedEdge {
    pub fn new(v1: i32, v2: i32) -> Self {
        if v1 < v2 {
            Self { v_low: v1, v_high: v2 }
        } else {
            Self { v_low: v2, v_high: v1 }
        }
    }
    pub fn from_int2(edge: [i32; 2]) -> Self {
        Self::new(edge[0], edge[1])
    }
    pub fn from_uints(v1: u32, v2: u32) -> Self {
        Self::new(v1 as i32, v2 as i32)
    }
    pub fn to_int2(&self) -> [i32; 2] {
        [self.v_low, self.v_high]
    }
    /// Upstream hash: `(v_low << 8) ^ v_high` (wrapping, as in C++).
    pub fn hash_value(&self) -> u64 {
        ((self.v_low << 8) ^ self.v_high) as u64
    }
}

impl From<[i32; 2]> for OrderedEdge {
    fn from(edge: [i32; 2]) -> Self {
        Self::from_int2(edge)
    }
}
impl From<OrderedEdge> for [i32; 2] {
    fn from(edge: OrderedEdge) -> [i32; 2] {
        edge.to_int2()
    }
}
impl Hash for OrderedEdge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash_value());
    }
}
impl fmt::Display for OrderedEdge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.v_low, self.v_high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn order_agnostic_key() {
        assert_eq!(OrderedEdge::new(5, 2), OrderedEdge::new(2, 5));
        assert_eq!(OrderedEdge::new(5, 2).to_int2(), [2, 5]);
        assert_eq!(OrderedEdge::from_uints(9, 1).v_low, 1);
        let mut set = HashSet::new();
        set.insert(OrderedEdge::new(1, 2));
        assert!(set.contains(&OrderedEdge::new(2, 1)));
        assert!(OrderedEdge::new(1, 9) < OrderedEdge::new(2, 3));
        assert_eq!(format!("{}", OrderedEdge::new(3, 1)), "(1, 3)");
    }
}
