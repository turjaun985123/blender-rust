//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_polygon_edgenet.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Splitting a face by an edge-net, and connecting isolated edge-net
//! islands (holes) beforehand. Implementation is
//! `bmesh_polygon_edgenet_cc.rs`. Upstream's `MemArena` scratch allocator
//! becomes owned buffers returned to the caller, so no arena parameter
//! remains; clear/reuse is the caller's `Vec` handling.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_polygon_edgenet.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type EdgeId = usize;
pub type FaceId = usize;

/// Edge-net face splitting operations a mesh type provides.
pub trait BMeshFaceSplitEdgenet {
    /// `BM_face_split_edgenet`: split `f` into the smaller faces defined
    /// by `edge_net`, handling custom data and degenerate cases. Isolated
    /// holes and unsupported configurations are ignored. Returns the new
    /// faces (including `f` itself, which takes over one region), or
    /// `None` when the net is empty. Custom-data weights are computed per
    /// vertex, which is not efficient.
    fn bm_face_split_edgenet(&mut self, f: FaceId, edge_net: &[EdgeId]) -> Option<Vec<FaceId>>;

    /// `BM_face_split_edgenet_connect_islands`: connect holes in the net so
    /// it forms legal regions. `use_partial_connect` also handles islands
    /// joined by a single edge; it is quite slow, avoid where possible.
    /// Returns the extended edge net, or `None` when there was a single
    /// island and nothing needed connecting (upstream returns false and
    /// leaves the output unset in that case).
    fn bm_face_split_edgenet_connect_islands(
        &mut self,
        f: FaceId,
        edge_net_init: &[EdgeId],
        use_partial_connect: bool,
    ) -> Option<Vec<EdgeId>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records calls, proving the contract shape: empty net splits to
    /// nothing, single island connects to nothing.
    #[derive(Default)]
    struct Recorder {
        split_calls: usize,
        connect_calls: usize,
    }

    impl BMeshFaceSplitEdgenet for Recorder {
        fn bm_face_split_edgenet(&mut self, f: FaceId, edge_net: &[EdgeId]) -> Option<Vec<FaceId>> {
            self.split_calls += 1;
            if edge_net.is_empty() { None } else { Some(vec![f]) }
        }
        fn bm_face_split_edgenet_connect_islands(
            &mut self,
            _f: FaceId,
            edge_net_init: &[EdgeId],
            _use_partial_connect: bool,
        ) -> Option<Vec<EdgeId>> {
            self.connect_calls += 1;
            let _ = edge_net_init;
            None
        }
    }

    #[test]
    fn contract_shapes() {
        let mut recorder = Recorder::default();
        assert_eq!(recorder.bm_face_split_edgenet(3, &[]), None);
        assert_eq!(recorder.bm_face_split_edgenet(3, &[1, 2]), Some(vec![3]));
        assert_eq!(recorder.bm_face_split_edgenet_connect_islands(3, &[1], true), None);
        assert_eq!((recorder.split_calls, recorder.connect_calls), (2, 1));
    }
}
