//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_triangulate.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! Declaration only, mirroring the header: triangulate faces of a mesh.
//! The upstream `int` method codes (from `DNA_modifier_types.h`) become
//! enums with the same discriminants; the operator face-map output slots
//! become returned `(new_face, source_face)` pairs. The implementation
//! lives in the companion `bmesh_triangulate_cc` port.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_triangulate.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// How a quad's diagonal is chosen (`MOD_TRIANGULATE_QUAD_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum QuadMethod {
    /// Diagonal giving the better-shaped triangles, avoiding a
    /// diagonal that falls outside a concave quad.
    Beauty = 0,
    /// Diagonal from the first to the third corner.
    Fixed = 1,
    /// Diagonal from the second to the fourth corner.
    Alternate = 2,
    /// Shorter of the two diagonals (the modifier default).
    #[default]
    ShortEdge = 3,
    /// Longer of the two diagonals.
    LongEdge = 4,
}

impl QuadMethod {
    /// Decode an upstream `int` code; unknown codes fall back to
    /// `Beauty`, matching the upstream `default:` switch arm.
    pub fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Fixed,
            2 => Self::Alternate,
            3 => Self::ShortEdge,
            4 => Self::LongEdge,
            _ => Self::Beauty,
        }
    }
}

/// How an n-gon (5+ corners) is filled (`MOD_TRIANGULATE_NGON_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum NgonMethod {
    /// Ear-clip, then improve triangle shape by flipping diagonals.
    #[default]
    Beauty = 0,
    /// Plain ear clipping.
    EarClip = 1,
}

impl NgonMethod {
    /// Decode an upstream `int` code; anything but ear-clip is beauty,
    /// matching the upstream equality test against the beauty code.
    pub fn from_code(code: i32) -> Self {
        if code == 1 {
            Self::EarClip
        } else {
            Self::Beauty
        }
    }
}

/// Parameters of `BM_mesh_triangulate`, minus the operator slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriangulateParams {
    pub quad_method: QuadMethod,
    pub ngon_method: NgonMethod,
    /// Only faces with at least this many corners are triangulated.
    pub min_vertices: usize,
    /// Only triangulate faces carrying the element tag.
    pub tag_only: bool,
}

impl Default for TriangulateParams {
    fn default() -> Self {
        Self {
            quad_method: QuadMethod::default(),
            ngon_method: NgonMethod::default(),
            min_vertices: 4,
            tag_only: false,
        }
    }
}

/// Face-map output (upstream `slot_facemap_out` /
/// `slot_facemap_double_out`): pairs of `(triangle, source_face)`.
/// `facemap` holds every triangle produced, including the source face
/// itself, which upstream keeps alive holding the last triangle;
/// `facemap_double` holds triangles that duplicate an existing face.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TriangulateFaceMap {
    pub facemap: Vec<(usize, usize)>,
    pub facemap_double: Vec<(usize, usize)>,
}

/// A mesh that can triangulate its faces in place.
pub trait MeshTriangulate {
    /// Triangulate without reporting a face map; duplicate triangles
    /// are removed (upstream path when no output slot is given).
    fn bm_mesh_triangulate(&mut self, params: &TriangulateParams);

    /// Triangulate and report where each triangle came from
    /// (upstream path with `slot_facemap_out` set; duplicates are
    /// reported in `facemap_double` instead of being removed).
    fn bm_mesh_triangulate_mapped(&mut self, params: &TriangulateParams) -> TriangulateFaceMap;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_codes_match_upstream() {
        assert_eq!(QuadMethod::Beauty as i32, 0);
        assert_eq!(QuadMethod::Fixed as i32, 1);
        assert_eq!(QuadMethod::Alternate as i32, 2);
        assert_eq!(QuadMethod::ShortEdge as i32, 3);
        assert_eq!(QuadMethod::LongEdge as i32, 4);
        assert_eq!(NgonMethod::Beauty as i32, 0);
        assert_eq!(NgonMethod::EarClip as i32, 1);
        assert_eq!(QuadMethod::from_code(99), QuadMethod::Beauty);
        assert_eq!(NgonMethod::from_code(7), NgonMethod::Beauty);
    }

    #[test]
    fn defaults_match_modifier() {
        let p = TriangulateParams::default();
        assert_eq!(p.quad_method, QuadMethod::ShortEdge);
        assert_eq!(p.ngon_method, NgonMethod::Beauty);
        assert_eq!(p.min_vertices, 4);
        assert!(!p.tag_only);
    }
}
