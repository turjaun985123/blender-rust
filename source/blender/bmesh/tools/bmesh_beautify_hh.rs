//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_beautify.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Declaration header only: restriction flags plus the two entry points
//! implemented in `bmesh_beautify_cc`, declared here against a minimal
//! local mesh model so the header is usable standalone (duplicated types
//! are reconciled at module-wiring time, as in Wave 1).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_beautify.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Vertices' tags must match (special case) for a rotation to be allowed.
pub const VERT_RESTRICT_TAG: u16 = 1 << 0;
/// Don't rotate out of a degenerate state (needed for iterative rotation).
pub const EDGE_RESTRICT_DEGENERATE: u16 = 1 << 1;

/// Beauty method: area-based is upstream method 0; anything else is angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeautifyMethod {
    Area,
    Angle,
}

impl BeautifyMethod {
    pub fn from_short(method: i16) -> Self {
        if method == 0 { Self::Area } else { Self::Angle }
    }
}

/// Minimal mesh for the beautify entry points: positions, per-vertex tags,
/// triangular faces (beautify only rotates edges shared by two triangles).
#[derive(Clone, Debug, Default)]
pub struct BeautifyMesh {
    pub verts: Vec<[f32; 3]>,
    pub vert_tags: Vec<bool>,
    pub faces: Vec<[usize; 3]>,
}

/// Signature of upstream `BM_mesh_beautify_fill`: rotate the given edges
/// (vertex-index pairs) while rotation improves beauty; returns the edges
/// actually rotated, in order. Upstream invalidates edge indices; here
/// indices are values, so nothing is invalidated.
pub type BeautifyFillFn = fn(
    mesh: &mut BeautifyMesh,
    edges: &[(usize, usize)],
    flag: u16,
    method: BeautifyMethod,
) -> Vec<(usize, usize)>;

/// Signature of upstream `BM_verts_calc_rotate_beauty`: two triangles share
/// edge (v2, v4); score replacing it with (v1, v3). Negative means rotate,
/// larger magnitude is better, `f32::MAX` means do not rotate.
pub type VertsCalcRotateBeautyFn = fn(
    v1: [f32; 3],
    v2: [f32; 3],
    v3: [f32; 3],
    v4: [f32; 3],
    flag: u16,
    method: BeautifyMethod,
) -> f32;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_are_distinct_bits() {
        assert_eq!(VERT_RESTRICT_TAG & EDGE_RESTRICT_DEGENERATE, 0);
        assert_eq!(BeautifyMethod::from_short(0), BeautifyMethod::Area);
        assert_eq!(BeautifyMethod::from_short(1), BeautifyMethod::Angle);
    }
}
