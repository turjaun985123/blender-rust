//! Rust port of upstream Blender file `source/blender/blenlib/intern/ordered_edge.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! The translation unit contains only the stream-output operator for
//! `OrderedEdge` (declared in `BLI_ordered_edge.hh`): it prints
//! `OrderedEdge(v_low, v_high)`. The type is reproduced minimally here
//! (order-normalised vertex pair) so the `Display` impl stands alone.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/ordered_edge.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mesh edge key agnostic of vertex order (upstream `OrderedEdge`):
/// the two vertex indices, stored low-first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OrderedEdge {
    pub v_low: i32,
    pub v_high: i32,
}

impl OrderedEdge {
    /// Normalising constructor: smaller index first.
    pub fn new(v1: i32, v2: i32) -> Self {
        if v1 < v2 {
            Self { v_low: v1, v_high: v2 }
        } else {
            Self { v_low: v2, v_high: v1 }
        }
    }
    /// From an `int2`-style pair.
    pub fn from_pair(edge: [i32; 2]) -> Self {
        Self::new(edge[0], edge[1])
    }
    /// From unsigned indices (upstream casts to `int`).
    pub fn from_unsigned(v1: u32, v2: u32) -> Self {
        Self::new(v1 as i32, v2 as i32)
    }
    /// Back to an `int2`-style pair (upstream conversion operator).
    pub fn to_pair(self) -> [i32; 2] {
        [self.v_low, self.v_high]
    }
    /// Upstream hash: `(v_low << 8) ^ v_high`, widened to `u64`.
    pub fn hash(self) -> u64 {
        ((self.v_low << 8) ^ self.v_high) as u64
    }
}

/// The one function of the original file: `operator<<` prints
/// `OrderedEdge(v_low, v_high)`.
impl std::fmt::Display for OrderedEdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OrderedEdge({}, {})", self.v_low, self.v_high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_and_normalisation() {
        assert_eq!(OrderedEdge::new(3, 7).to_string(), "OrderedEdge(3, 7)");
        assert_eq!(OrderedEdge::new(7, 3).to_string(), "OrderedEdge(3, 7)");
        assert_eq!(OrderedEdge::from_pair([5, 5]).to_pair(), [5, 5]);
        assert_eq!(OrderedEdge::from_unsigned(9, 2), OrderedEdge::new(2, 9));
        assert_eq!(OrderedEdge::new(1, 2).hash(), ((1 << 8) ^ 2) as u64);
        assert!(OrderedEdge::new(1, 9) < OrderedEdge::new(2, 3));
    }
}
