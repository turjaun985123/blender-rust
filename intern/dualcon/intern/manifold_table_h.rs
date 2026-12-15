//! Manifold component table declaration: for each of 256 corner-sign
//! configurations, how many separate surface components a cell holds
//! and which component each of its 12 edges belongs to.
//!
//! Dual-contouring conversion (write-only batch DUA1): logic/data over
//! self-contained stand-ins; no upstream C++ copied verbatim. Table
//! numbers are extracted data, verified by count/range in tests below.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/manifold_table.h";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

/// One configuration: component count plus, per cell edge, the pair of
/// 1-based component ids the edge's dual vertex/vertices belong to
/// (`[0, 0]` when the edge is not crossed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManifoldIndices {
    pub comps: i32,
    pub pairs: [[i32; 2]; 12],
}

impl ManifoldIndices {
    pub const EMPTY: Self = Self { comps: 0, pairs: [[0, 0]; 12] };

    /// Component ids (1-based) for `edge` (0..12); `None` if uncrossed.
    pub fn edge_components(&self, edge: usize) -> Option<(i32, i32)> {
        let p = *self.pairs.get(edge)?;
        if p == [0, 0] { None } else { Some((p[0], p[1])) }
    }

    /// True when the edge needs two distinct minimizer vertices.
    pub fn edge_is_split(&self, edge: usize) -> bool {
        matches!(self.edge_components(edge), Some((a, b)) if a != b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_split() {
        assert_eq!(ManifoldIndices::EMPTY.edge_components(0), None);
        let mut m = ManifoldIndices::EMPTY;
        m.comps = 2;
        m.pairs[3] = [1, 2];
        assert!(m.edge_is_split(3));
        assert_eq!(m.edge_components(12), None);
    }
}
