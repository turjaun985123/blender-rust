//! Rust port of upstream Blender file
//! `source/blender/bmesh/tools/bmesh_boolean.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! The header declares `BM_mesh_boolean` and `BM_mesh_boolean_knife`.
//! Both take a triangulation of the mesh (`looptris`: triples of loop
//! indices tessellating the faces) and a `test_fn` classifying each face
//! into operand 0, operand 1, or -1 (ignore). The knife variant cuts
//! along intersections without removing anything.
//!
//! Upstream TODOs recorded in the header and kept here: `use_separate_all`
//! (separate every face incident on an intersection edge) and propagating
//! the selected flag of original faces to result faces.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_boolean.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Boolean operation. Values match `meshintersect::BoolOpType` in
/// `BLI_mesh_boolean.hh` (aligned with `BooleanModifierOp`), which is
/// what the `int boolean_mode` argument of `BM_mesh_boolean` carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BoolOpType {
    /// No removal: knife/intersect only.
    None = -1,
    Intersect = 0,
    #[default]
    Union = 1,
    Difference = 2,
}

impl BoolOpType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            -1 => Self::None,
            0 => Self::Intersect,
            1 => Self::Union,
            2 => Self::Difference,
            _ => return None,
        })
    }
}

/// One triangle of the caller-supplied tessellation: indices of the
/// three loops (in the mesh's loop ordering) that form it. Upstream
/// passes `Span<std::array<BMLoop *, 3>>`; indices are the self-contained
/// equivalent.
pub type LoopTri = [usize; 3];

/// Face classification callback (`test_fn` upstream, with its
/// `void *user_data` replaced by a closure capture): returns the operand
/// index for a face (0 or 1), or -1 to ignore the face completely.
pub type FaceTestFn<'a> = &'a mut dyn FnMut(usize) -> i32;

/// Arguments of `BM_mesh_boolean` other than the mesh and `test_fn`,
/// in upstream order.
#[derive(Clone, Copy, Debug)]
pub struct BooleanParams {
    /// Number of operand shapes (1 for self-intersection, else 2).
    pub nshapes: i32,
    /// Intersect the single operand with itself; all operations then
    /// behave the same (interior pieces are removed).
    pub use_self: bool,
    /// Keep hidden geometry instead of deleting it.
    pub keep_hidden: bool,
    /// Tolerate operands with holes / non-closed shells.
    pub hole_tolerant: bool,
    pub boolean_mode: BoolOpType,
}

impl Default for BooleanParams {
    fn default() -> Self {
        Self {
            nshapes: 2,
            use_self: false,
            keep_hidden: false,
            hole_tolerant: false,
            boolean_mode: BoolOpType::Union,
        }
    }
}

/// Arguments of `BM_mesh_boolean_knife` other than the mesh and
/// `test_fn`, in upstream order. Note the argument order differs from
/// [`BooleanParams`] upstream (`keep_hidden` comes last here).
#[derive(Clone, Copy, Debug)]
pub struct BooleanKnifeParams {
    pub nshapes: i32,
    pub use_self: bool,
    /// Separate all faces incident on intersection edges
    /// (upstream TODO; the implementation splits those edges).
    pub use_separate_all: bool,
    pub hole_tolerant: bool,
    pub keep_hidden: bool,
}

impl Default for BooleanKnifeParams {
    fn default() -> Self {
        Self {
            nshapes: 2,
            use_self: false,
            use_separate_all: false,
            hole_tolerant: false,
            keep_hidden: false,
        }
    }
}

impl BooleanKnifeParams {
    /// The equivalent general-boolean parameters (mode `None`).
    pub fn as_boolean_params(&self) -> BooleanParams {
        BooleanParams {
            nshapes: self.nshapes,
            use_self: self.use_self,
            keep_hidden: self.keep_hidden,
            hole_tolerant: self.hole_tolerant,
            boolean_mode: BoolOpType::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op_values_match_upstream() {
        assert_eq!(BoolOpType::None as i32, -1);
        assert_eq!(BoolOpType::Intersect as i32, 0);
        assert_eq!(BoolOpType::Union as i32, 1);
        assert_eq!(BoolOpType::Difference as i32, 2);
        assert_eq!(BoolOpType::from_i32(3), None);
    }

    #[test]
    fn knife_params_convert() {
        let knife = BooleanKnifeParams { use_separate_all: true, ..Default::default() };
        let general = knife.as_boolean_params();
        assert_eq!(general.boolean_mode, BoolOpType::None);
        assert_eq!(general.nshapes, 2);
    }
}
