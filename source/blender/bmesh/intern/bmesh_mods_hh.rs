//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mods.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Declarations for local topology modification (dissolve, join, split,
//! collapse, edge rotate, rip). Implementations are in the `.cc` port on
//! an index-based polygon-soup model; this header carries the shared
//! flag type and option bundles. Original behaviour reimplemented
//! idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mods.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 285;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Flags for edge rotation (`BM_EDGEROT_CHECK_*`), as a bitmask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmEdgeRotCheck(pub i16);

impl BmEdgeRotCheck {
    /// Disallow rotating when the new edge matches an existing one.
    pub const EXISTS: Self = Self(1 << 0);
    /// Override the exists check: rotate and merge with the existing edge.
    pub const SPLICE: Self = Self(1 << 1);
    /// Disallow creating bow-tie, concave or zero-area faces.
    pub const DEGENERATE: Self = Self(1 << 2);
    /// Disallow rotating into ugly topology (longer diagonal).
    pub const BEAUTY: Self = Self(1 << 3);
    pub const NONE: Self = Self(0);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for BmEdgeRotCheck {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Options for collapsing a two-valence vertex (`BM_vert_collapse_faces`
/// / `BM_vert_collapse_edge`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BmVertCollapseOptions {
    /// Interpolation factor along the killed edge (1.0 = onto the other
    /// vertex, as `BM_vert_collapse_edge` uses).
    pub fac: f32,
    pub do_del: bool,
    /// Join faces around the vertex before re-splitting, rather than
    /// simply merging its two edges into one.
    pub join_faces: bool,
    pub kill_degenerate_faces: bool,
    pub kill_duplicate_faces: bool,
}

impl Default for BmVertCollapseOptions {
    fn default() -> Self {
        Self {
            fac: 1.0,
            do_del: true,
            join_faces: false,
            kill_degenerate_faces: true,
            kill_duplicate_faces: true,
        }
    }
}

/// Names of the operations declared by this header, for parity checks.
pub const BM_MODS_OPERATIONS: &[&str] = &[
    "BM_vert_dissolve",
    "BM_disk_dissolve",
    "BM_faces_join_pair",
    "BM_face_split",
    "BM_face_split_n",
    "BM_vert_collapse_faces",
    "BM_vert_collapse_edge",
    "BM_edge_collapse",
    "BM_edge_split",
    "BM_edge_split_n",
    "BM_edge_verts_swap",
    "BM_edge_calc_rotate",
    "BM_edge_rotate_check",
    "BM_edge_rotate_check_degenerate",
    "BM_edge_rotate_check_beauty",
    "BM_edge_rotate",
    "BM_face_loop_separate",
    "BM_face_loop_separate_multi_isolated",
    "BM_face_loop_separate_multi",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags() {
        let f = BmEdgeRotCheck::EXISTS | BmEdgeRotCheck::DEGENERATE;
        assert!(f.contains(BmEdgeRotCheck::EXISTS));
        assert!(!f.contains(BmEdgeRotCheck::BEAUTY));
        assert_eq!(BmEdgeRotCheck::NONE.0, 0);
        assert_eq!(BM_MODS_OPERATIONS.len(), 19);
        assert_eq!(BmVertCollapseOptions::default().fac, 1.0);
    }
}
