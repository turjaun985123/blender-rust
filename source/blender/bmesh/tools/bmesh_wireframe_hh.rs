//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_wireframe.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! Declaration only, mirroring the header: build a solid wireframe from
//! connected faces (behaviour matches the solidify modifier's wireframe
//! mode). The fifteen upstream parameters become one struct. The
//! implementation lives in the companion `bmesh_wireframe_cc` port.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_wireframe.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

/// Parameters of `BM_mesh_wireframe`.
///
/// Note: all edge tags must be cleared before the call; the routine
/// uses the edge tag to mark boundary edges. Face/vertex tags are
/// likewise used as scratch (and, with `use_tag`, as input selection).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireframeParams {
    /// Thickness of the wire (distance between the two shells).
    pub offset: f32,
    /// Where the original surface sits within the thickness:
    /// 0 = centred, 1 = original surface on the outer shell,
    /// -1 = on the inner shell.
    pub offset_fac: f32,
    /// How much the vertex-group weight is allowed to shrink the
    /// offset: the effective factor is blended towards 1 by this.
    pub offset_fac_vg: f32,
    /// Remove the original geometry, leaving only the wire.
    pub use_replace: bool,
    /// Also build wire along boundary edges (edges used by only one
    /// of the faces being wired).
    pub use_boundary: bool,
    /// Scale the inset by corner angle so the wire keeps even width.
    pub use_even_offset: bool,
    /// Scale the offset per vertex by the mean length of its edges
    /// to tagged neighbours.
    pub use_relative_offset: bool,
    /// Write `crease_weight` into the `crease_edge` layer on the
    /// edges where wire walls meet the shells.
    pub use_crease: bool,
    pub crease_weight: f32,
    /// Vertex group index, -1 for no vertex groups.
    pub defgrp_index: i32,
    pub defgrp_invert: bool,
    /// Added to the material index of the new faces (clamped to
    /// `0..=mat_max`); 0 keeps the source material.
    pub mat_offset: i16,
    pub mat_max: i32,
    /// Only wire faces carrying the element tag (for operators);
    /// otherwise every face is wired.
    pub use_tag: bool,
}

impl Default for WireframeParams {
    fn default() -> Self {
        Self {
            offset: 0.0,
            offset_fac: 0.0,
            offset_fac_vg: 0.0,
            use_replace: false,
            use_boundary: false,
            use_even_offset: false,
            use_relative_offset: false,
            use_crease: false,
            crease_weight: 0.0,
            defgrp_index: -1,
            defgrp_invert: false,
            mat_offset: 0,
            mat_max: 0,
            use_tag: false,
        }
    }
}

/// A mesh that can grow a solid wireframe from its faces.
pub trait MeshWireframe {
    fn bm_mesh_wireframe(&mut self, params: &WireframeParams);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_neutral() {
        let p = WireframeParams::default();
        assert_eq!(p.defgrp_index, -1);
        assert_eq!(p.offset, 0.0);
        assert!(!p.use_replace && !p.use_boundary && !p.use_tag);
    }
}
