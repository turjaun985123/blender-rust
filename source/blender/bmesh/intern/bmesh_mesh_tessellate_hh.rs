//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_tessellate.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Tessellation entry-point declarations; a loop triangle is three loop
//! indices (upstream `std::array<BMLoop *, 3>`). Implementation is in the
//! `.cc` port. Original behaviour reimplemented idiomatically; no copied
//! upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_tessellate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One tessellated triangle: three loop indices, in face winding order.
pub type BmLoopTri = [usize; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmeshCalcTessellationParams {
    /// Also (re)calculate face normals. When set, normals are calculated
    /// as part of tessellation, which is faster than doing both passes.
    pub face_normals: bool,
}

/// Triangles produced by tessellating `totface` faces with `totloop`
/// loops in total: `totloop - 2 * totface` (upstream `poly_to_tri_count`).
/// Saturates at zero for degenerate counts instead of wrapping.
pub fn poly_to_tri_count(totface: usize, totloop: usize) -> usize {
    totloop.saturating_sub(2 * totface)
}

/// Offset of face `face_index`'s first triangle in a looptri array, given
/// the index of its first loop: `first_loop - 2 * face_index`. This is
/// the identity the threaded/partial paths rely on.
pub fn looptri_offset(first_loop_index: usize, face_index: usize) -> usize {
    first_loop_index - 2 * face_index
}

/// Triangles for one face of length `len` (`len - 2`, zero below 3).
pub fn face_tri_count(len: usize) -> usize {
    len.saturating_sub(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        assert_eq!(poly_to_tri_count(1, 4), 2);
        assert_eq!(poly_to_tri_count(6, 24), 12);
        assert_eq!(poly_to_tri_count(0, 0), 0);
        assert_eq!(face_tri_count(3), 1);
        assert_eq!(face_tri_count(2), 0);
        assert_eq!(looptri_offset(4, 1), 2);
        assert!(!BmeshCalcTessellationParams::default().face_normals);
    }
}
