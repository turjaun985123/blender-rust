//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_private.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Private grab-bag shared by bmesh internals: the internal `api_flag`
//! bits, element checking, and `poly_rotate_plane`. The structure
//! declarations upstream re-exports live in `bmesh_structure_hh.rs`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_private.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Element header fields this header operates on (`BMHeader` subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Header {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    /// Internal scratch flags; see the `_FLAG_*` constants. Different parts
    /// of the API must not conflict over these bits.
    pub api_flag: u8,
}

/// Internal `api_flag` bits. Note `_FLAG_MF`/`_FLAG_MV` deliberately share
/// a bit: join-faces/make-face never run at the same time.
pub const FLAG_JF: u8 = 1 << 0; // Join faces.
pub const FLAG_MF: u8 = 1 << 1; // Make face.
pub const FLAG_MV: u8 = 1 << 1; // Make face, vertex.
pub const FLAG_OVERLAP: u8 = 1 << 2; // General overlap flag.
pub const FLAG_WALK: u8 = 1 << 3; // General walk flag (keep clean).
pub const FLAG_WALK_ALT: u8 = 1 << 4; // Second walk tag.
pub const FLAG_ELEM_CHECK: u8 = 1 << 7; // Reserved for element checking.

/// `BM_ELEM_API_FLAG_ENABLE`.
pub fn bm_elem_api_flag_enable(head: &mut Header, flag: u8) {
    head.api_flag |= flag;
}

/// `BM_ELEM_API_FLAG_DISABLE`.
pub fn bm_elem_api_flag_disable(head: &mut Header, flag: u8) {
    head.api_flag &= !flag;
}

/// `BM_ELEM_API_FLAG_TEST`.
pub fn bm_elem_api_flag_test(head: &Header, flag: u8) -> bool {
    head.api_flag & flag != 0
}

/// `BM_ELEM_API_FLAG_CLEAR`.
pub fn bm_elem_api_flag_clear(head: &mut Header) {
    head.api_flag = 0;
}

/// What `bmesh_elem_check`/`BM_CHECK_ELEMENT` need from a mesh: validate one
/// element, returning a positive error code or zero. Upstream compiles the
/// check out entirely in release builds; [`check_element`] mirrors that
/// with `debug_assertions`.
pub trait ElemCheck {
    /// `bmesh_elem_check`: `htype` is the expected element type.
    fn bmesh_elem_check(&self, element: usize, htype: u8) -> i32;
    /// `bmesh_radial_length`: loops in the radial cycle through `loop_`.
    fn bmesh_radial_length(&self, loop_: usize) -> i32;
    /// `bmesh_disk_count_at_most`: incident edges of `vert`, capped.
    fn bmesh_disk_count_at_most(&self, vert: usize, count_max: i32) -> i32;
    /// `bmesh_disk_count`: incident edges of `vert`.
    fn bmesh_disk_count(&self, vert: usize) -> i32;
}

/// `BM_CHECK_ELEMENT`: in debug builds, report a failed element check with
/// its code and source location; a no-op in release builds, as upstream.
pub fn check_element<M: ElemCheck>(mesh: &M, element: usize, head: &Header, file: &str, line: u32) {
    if cfg!(debug_assertions) {
        let code = mesh.bmesh_elem_check(element, head.htype);
        if code != 0 {
            eprintln!("check_element failure, with code {code} on line {line} in file\n    \"{file}\"");
        }
    }
}

/// Orthonormal basis whose third axis is `normal` (assumed unit length):
/// rows are the two in-plane axes. Equivalent of the dominant-axis matrix
/// upstream builds, chosen so the projection keeps polygon winding.
pub fn axis_dominant_basis(normal: [f32; 3]) -> [[f32; 3]; 2] {
    // Pick the world axis least aligned with the normal as a seed.
    let seed = if normal[0].abs() <= normal[1].abs() && normal[0].abs() <= normal[2].abs() {
        [1.0, 0.0, 0.0]
    } else if normal[1].abs() <= normal[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = normalize(cross(seed, normal));
    let v = cross(normal, u);
    [u, v]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
    let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if len == 0.0 { a } else { [a[0] / len, a[1] / len, a[2] / len] }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `poly_rotate_plane`: rotate a polygon in place so its normal points
/// along +Z; every vertex ends with `z == 0`.
pub fn poly_rotate_plane(normal: [f32; 3], verts: &mut [[f32; 3]]) {
    let [u, v] = axis_dominant_basis(normalize(normal));
    for vert in verts.iter_mut() {
        *vert = [dot(u, *vert), dot(v, *vert), 0.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_flags_round_trip() {
        let mut head = Header::default();
        bm_elem_api_flag_enable(&mut head, FLAG_WALK | FLAG_OVERLAP);
        assert!(bm_elem_api_flag_test(&head, FLAG_WALK));
        bm_elem_api_flag_disable(&mut head, FLAG_WALK);
        assert!(!bm_elem_api_flag_test(&head, FLAG_WALK));
        assert!(bm_elem_api_flag_test(&head, FLAG_OVERLAP));
        bm_elem_api_flag_clear(&mut head);
        assert_eq!(head.api_flag, 0);
        assert_eq!(FLAG_MF, FLAG_MV);
    }

    #[test]
    fn rotate_plane_flattens_z_and_keeps_lengths() {
        // Triangle in the XZ plane, normal -Y (winding dependent); after
        // rotation it must be flat with the same edge lengths.
        let mut verts = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 0.0, 4.0]];
        poly_rotate_plane([0.0, -1.0, 0.0], &mut verts);
        assert!(verts.iter().all(|v| v[2] == 0.0));
        let d = |a: [f32; 3], b: [f32; 3]| {
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
        };
        assert!((d(verts[0], verts[1]) - 3.0).abs() < 1e-6);
        assert!((d(verts[0], verts[2]) - 4.0).abs() < 1e-6);
        assert!((d(verts[1], verts[2]) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn rotate_plane_z_normal_is_identity_up_to_rotation() {
        let mut verts = [[1.0, 2.0, 5.0], [-1.0, 0.0, 5.0]];
        poly_rotate_plane([0.0, 0.0, 1.0], &mut verts);
        assert!(verts.iter().all(|v| v[2] == 0.0));
        let dist = ((verts[0][0] - verts[1][0]).powi(2)
            + (verts[0][1] - verts[1][1]).powi(2))
        .sqrt();
        assert!((dist - 8.0f32.sqrt()).abs() < 1e-6);
    }
}
