//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_edgesplit.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declaration for edge splitting (vertex separation along edges).

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_edgesplit.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// Options for `BM_mesh_edgesplit`.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgesplitParams {
    /// Split at flagged vertices instead of flagged edges.
    pub use_verts: bool,
    /// Only split tagged edges (otherwise every edge is tagged first).
    pub tag_only: bool,
    /// Copy selection history entries onto the split-off vertices/edges.
    pub copy_select: bool,
}

/// Separate vertices along the chosen edges, duplicating vertices so
/// each connected face fan gets its own copy.
pub trait MeshEdgesplit {
    fn mesh_edgesplit(&mut self, params: EdgesplitParams);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_split_all_edges() {
        let p = EdgesplitParams::default();
        assert!(!p.use_verts && !p.tag_only && !p.copy_select);
    }
}
