//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_separate.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! Declaration only, mirroring the header: disconnect every face matching
//! a filter from all other faces, so the two sets share no vertices/edges.
//! The `void *user_data` + function-pointer pair upstream becomes a
//! borrowed `FnMut` closure here; the implementation lives in the
//! companion `bmesh_separate_cc` port.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_separate.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

/// Index of a face in the mesh being separated (upstream: `BMFace *`).
pub type FaceId = usize;

/// Predicate deciding whether a face belongs to the separated set
/// (upstream: `BMFaceFilterFunc` plus its `void *user_data`).
pub type FaceFilter<'a> = &'a mut dyn FnMut(FaceId) -> bool;

/// A mesh that can split off the faces matched by a filter.
///
/// After the call, no vertex (and therefore no edge) is shared between a
/// matched face and an unmatched face; shared vertices are duplicated
/// for the matched side. Faces within each set keep sharing vertices
/// with each other exactly as before.
pub trait MeshSeparateFaces {
    fn bm_mesh_separate_faces(&mut self, filter: FaceFilter<'_>);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TwoFaces {
        separated: Vec<FaceId>,
    }

    impl MeshSeparateFaces for TwoFaces {
        fn bm_mesh_separate_faces(&mut self, filter: FaceFilter<'_>) {
            self.separated = (0..2).filter(|&f| filter(f)).collect();
        }
    }

    #[test]
    fn filter_closure_carries_user_data() {
        let wanted = 1usize;
        let mut mesh = TwoFaces { separated: Vec::new() };
        mesh.bm_mesh_separate_faces(&mut |f| f == wanted);
        assert_eq!(mesh.separated, vec![1]);
    }
}
