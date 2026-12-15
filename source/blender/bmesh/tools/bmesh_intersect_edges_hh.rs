//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_intersect_edges.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declaration for auto-merge / split-at-intersections of edges.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_intersect_edges.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Element flag bits used to select the "active" vertices.
pub mod hflag {
    pub const SELECT: u8 = 1 << 0;
    pub const HIDDEN: u8 = 1 << 1;
    pub const TAG: u8 = 1 << 2;
}

/// Find vertex/edge pairs closer than `dist`, split edges at the
/// intersections and (optionally) split faces along the resulting
/// edge-nets. Returns whether anything was paired, and fills
/// `target_map` with weld targets: every key vertex should be merged
/// into its value vertex, chains already resolved to a single target.
pub trait MeshIntersectEdges {
    fn mesh_intersect_edges(
        &mut self,
        hflag: u8,
        dist: f32,
        split_faces: bool,
        target_map: Option<&mut HashMap<usize, usize>>,
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::hflag;

    #[test]
    fn hflag_bits_are_distinct() {
        assert_eq!(hflag::SELECT & hflag::HIDDEN, 0);
        assert_eq!(hflag::SELECT & hflag::TAG, 0);
        assert_eq!(hflag::HIDDEN & hflag::TAG, 0);
    }
}
