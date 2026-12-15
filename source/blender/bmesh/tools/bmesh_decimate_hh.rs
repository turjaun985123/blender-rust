//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_decimate.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declarations for the three BMesh decimators: collapse, un-subdivide
//! and planar dissolve. Implementations live in the matching `_cc` ports;
//! this header port carries the parameter types and the mesh trait they
//! operate on, so callers do not depend on a concrete mesh layout.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_decimate.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

/// Delimiter flags for planar dissolve (upstream `BMO_Delimit` bits).
/// An edge carrying any enabled delimiter is never dissolved across.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delimit(pub u32);

impl Delimit {
    pub const NONE: Self = Self(0);
    pub const NORMAL: Self = Self(1 << 0);
    pub const MATERIAL: Self = Self(1 << 1);
    pub const SEAM: Self = Self(1 << 2);
    pub const SHARP: Self = Self(1 << 3);
    pub const UV: Self = Self(1 << 4);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Delimit {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Delimit {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Parameters of `BM_mesh_decimate_collapse`.
#[derive(Clone, Debug)]
pub struct DecimateCollapseParams {
    /// Face-count multiplier in `[0, 1]`.
    pub factor: f32,
    /// Optional per-vertex weights in `[0, 1]` (usually a vertex group).
    /// A zero weight forbids collapsing any edge touching that vertex.
    pub vertex_weights: Option<Vec<f32>>,
    pub vertex_weight_factor: f32,
    pub triangulate: bool,
    /// Mirror axis `0..=2`, or `None` to disable symmetric decimation.
    pub symmetry_axis: Option<usize>,
    /// Distance threshold when matching mirrored vertices/edges.
    pub symmetry_eps: f32,
}

impl Default for DecimateCollapseParams {
    fn default() -> Self {
        Self {
            factor: 1.0,
            vertex_weights: None,
            vertex_weight_factor: 0.0,
            triangulate: true,
            symmetry_axis: None,
            symmetry_eps: 0.0,
        }
    }
}

/// Parameters of `BM_mesh_decimate_dissolve` / `_ex`.
#[derive(Clone, Copy, Debug)]
pub struct DecimateDissolveParams {
    /// Maximum angle (radians) between faces/edges that may dissolve.
    pub angle_limit: f32,
    pub dissolve_boundaries: bool,
    pub delimit: Delimit,
}

/// The three decimators, as implemented by a concrete BMesh type.
///
/// Caller is responsible for recalculating face and vertex normals
/// afterwards: vertex normals are maintained (approximately) during
/// collapse, face normals are not maintained at all.
pub trait MeshDecimate {
    /// Quadric edge-collapse decimation towards `params.factor` of the
    /// original face count.
    fn decimate_collapse(&mut self, params: &DecimateCollapseParams);

    /// Grid un-subdivide. With `tag_only`, only the vertices that would
    /// be dissolved are tagged (for operator use) and nothing is removed.
    fn decimate_unsubdivide(&mut self, iterations: i32, tag_only: bool);

    /// Dissolve near-planar faces into n-gons, then near-straight
    /// two-edge vertices. The `_ex` form restricts work to the given
    /// vertex/edge index subsets and flags output faces with `oflag_out`.
    fn decimate_dissolve(&mut self, params: &DecimateDissolveParams);
    fn decimate_dissolve_ex(
        &mut self,
        params: &DecimateDissolveParams,
        verts: &[usize],
        edges: &[usize],
        oflag_out: u16,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimit_bits_combine() {
        let d = Delimit::SEAM | Delimit::UV;
        assert!(d.contains(Delimit::SEAM));
        assert!(d.contains(Delimit::UV));
        assert!(!d.contains(Delimit::SHARP));
        assert!(!Delimit::NONE.contains(Delimit::NORMAL));
    }

    #[test]
    fn collapse_defaults_keep_mesh() {
        let p = DecimateCollapseParams::default();
        assert_eq!(p.factor, 1.0);
        assert!(p.symmetry_axis.is_none());
    }
}
