//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_edgenet.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declaration for edge-net face filling.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_edgenet.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// Options for `BM_mesh_edgenet`.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgenetParams {
    /// Only fill cycles made of tagged edges.
    pub use_edge_tag: bool,
    /// Tag every newly created face.
    pub use_new_face_tag: bool,
}

/// Fill in faces from an edgenet of boundary and wire edges.
///
/// New faces do not have calculated normals and may be flipped
/// arbitrarily; the caller must orient them.
pub trait MeshEdgenet {
    fn mesh_edgenet(&mut self, params: EdgenetParams);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_fill_everything_untagged() {
        let p = EdgenetParams::default();
        assert!(!p.use_edge_tag);
        assert!(!p.use_new_face_tag);
    }
}
