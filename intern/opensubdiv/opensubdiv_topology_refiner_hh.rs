//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_topology_refiner.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_topology_refiner.hh";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written";

//! TopologyRefinerImpl: owns the OpenSubdiv refiner (stand-in here) plus a
//! verbatim copy of the base-mesh topology from the converter, which is
//! what later converters are compared against. Stored values are copied
//! from the converter, never read back from the refiner, because
//! refinement rearranges face verts and forces creases.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenSubdivTopologyRefinerSettings {
    pub is_adaptive: bool,
    pub level: i32,
}

/// Stand-in for OpenSubdiv::Far::TopologyRefiner: only the facts the
/// bridge reads back (scheme, fvar interpolation, base-level UV channels).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopologyRefinerStandIn {
    pub scheme_type: i32,
    pub fvar_linear_interpolation: i32,
    /// Per UV channel: (num fvar values, per-face corner UV indices flat).
    pub fvar_channels: Vec<(i32, Vec<i32>)>,
    pub num_base_faces: i32,
}

#[derive(Clone, Debug, Default)]
pub struct TopologyRefinerImpl {
    pub topology_refiner: Option<Box<TopologyRefinerStandIn>>,
    pub settings: OpenSubdivTopologyRefinerSettings,
    pub base_verts_num: i32,
    /// Edge vertex pairs only up to the last sharp edge; empty when no
    /// edge is sharp (sharpness is the only per-edge data not derivable
    /// from faces).
    pub base_edges_sparse: Vec<(i32, i32)>,
    /// Dense per-edge sharpness, or empty when no edge is sharp. Its
    /// length therefore also compares the edge count.
    pub base_edge_sharpness: Vec<f32>,
    pub base_face_offsets: Vec<i32>,
    pub base_corner_verts: Vec<i32>,
    /// Per-vertex sharpness (base_verts_num entries) or empty.
    pub base_vert_sharpness: Vec<f32>,
}

impl TopologyRefinerImpl {
    pub fn new() -> Self { Self::default() }
    pub fn has_refiner(&self) -> bool { self.topology_refiner.is_some() }
    /// base_level(): GetLevel(0) upstream; here the stand-in itself.
    pub fn base_level(&self) -> Option<&TopologyRefinerStandIn> {
        self.topology_refiner.as_deref()
    }
    pub fn faces_num(&self) -> usize {
        if self.base_face_offsets.is_empty() { 0 } else { self.base_face_offsets.len() - 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_impl() {
        let r = TopologyRefinerImpl::new();
        assert!(!r.has_refiner());
        assert_eq!(r.faces_num(), 0);
        assert_eq!(r.settings.level, 0);
    }
}
