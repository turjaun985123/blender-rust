//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_intersect.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declaration for cutting tessellated faces along their intersections
//! (the exact-boolean front end), leaving resulting edges tagged.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_intersect.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Boolean mode, aligned with the boolean modifier's operation enum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum IsectBooleanMode {
    #[default]
    None = -1,
    Intersect = 0,
    Union = 1,
    Difference = 2,
}

impl IsectBooleanMode {
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            -1 => Some(Self::None),
            0 => Some(Self::Intersect),
            1 => Some(Self::Union),
            2 => Some(Self::Difference),
            _ => None,
        }
    }
}

/// Which side of the intersection a face belongs to, as returned by
/// the caller's test function: skip, tree A, or tree B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FaceSide {
    Skip = -1,
    A = 0,
    B = 1,
}

/// Options for `BM_mesh_intersect`.
#[derive(Clone, Copy, Debug)]
pub struct IntersectParams {
    /// Intersect the mesh with itself (all faces are tree A).
    pub use_self: bool,
    /// Separate vertices along the intersection edges afterwards.
    pub use_separate: bool,
    /// Dissolve vertices created only by triangle tessellation.
    pub use_dissolve: bool,
    /// Connect isolated intersection islands inside a face.
    pub use_island_connect: bool,
    /// Allow partially connecting islands.
    pub use_partial_connect: bool,
    /// Tag the intersection edges.
    pub use_edge_tag: bool,
    pub boolean_mode: IsectBooleanMode,
    pub eps: f32,
}

impl Default for IntersectParams {
    fn default() -> Self {
        Self {
            use_self: false,
            use_separate: false,
            use_dissolve: false,
            use_island_connect: false,
            use_partial_connect: false,
            use_edge_tag: false,
            boolean_mode: IsectBooleanMode::None,
            eps: 1e-6,
        }
    }
}

/// Cut the mesh along face intersections. `looptris` holds, per
/// tessellated triangle, the three loop indices; `test_fn` classifies
/// a face index into a [`FaceSide`]. Returns true when the mesh
/// changed (intersections cut or boolean faces removed/flipped).
pub trait MeshIntersect {
    fn mesh_intersect(
        &mut self,
        looptris: &[[usize; 3]],
        test_fn: &dyn Fn(usize) -> FaceSide,
        params: &IntersectParams,
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_mode_round_trips() {
        for v in -1..=2 {
            assert_eq!(IsectBooleanMode::from_i32(v).unwrap() as i32, v);
        }
        assert!(IsectBooleanMode::from_i32(3).is_none());
    }
}
