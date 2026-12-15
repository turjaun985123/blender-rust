//! Rust port of upstream Blender file
//! `source/blender/bmesh/tools/bmesh_bisect_plane.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! The header declares `BM_mesh_bisect_plane`: cut geometry with a plane
//! by splitting edges that span the plane and then splitting the faces
//! along the resulting on-plane vertices. This port keeps the plane
//! representation (`[a, b, c, d]` with `a*x + b*y + c*z + d = 0`, normal
//! assumed normalized as upstream) and bundles the remaining arguments
//! into [`BisectPlaneParams`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_bisect_plane.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Plane as `[a, b, c, d]`: points with `a*x + b*y + c*z + d == 0` lie
/// on it; the signed distance of a point is the same expression when
/// `(a, b, c)` is unit length.
pub type Plane = [f32; 4];

/// Signed distance from `co` to `plane` (`plane_point_side_v3`).
pub fn plane_point_side(plane: &Plane, co: [f32; 3]) -> f32 {
    plane[0] * co[0] + plane[1] * co[1] + plane[2] * co[2] + plane[3]
}

/// Closest point on `plane` to `co` (`closest_to_plane_v3`).
/// Assumes a unit normal, as upstream does.
pub fn closest_to_plane(plane: &Plane, co: [f32; 3]) -> [f32; 3] {
    let dist = plane_point_side(plane, co);
    [
        co[0] - plane[0] * dist,
        co[1] - plane[1] * dist,
        co[2] - plane[2] * dist,
    ]
}

/// Build a plane from a unit normal and a point on it
/// (`plane_from_point_normal_v3`).
pub fn plane_from_point_normal(point: [f32; 3], normal: [f32; 3]) -> Plane {
    [
        normal[0],
        normal[1],
        normal[2],
        -(normal[0] * point[0] + normal[1] * point[1] + normal[2] * point[2]),
    ]
}

/// Normalize the plane normal in place, scaling `d` to match; returns
/// the original normal length (0 for a degenerate plane, left as-is).
pub fn plane_normalize(plane: &mut Plane) -> f32 {
    let len = (plane[0] * plane[0] + plane[1] * plane[1] + plane[2] * plane[2]).sqrt();
    if len > 0.0 {
        for c in plane.iter_mut() {
            *c /= len;
        }
    }
    len
}

/// Arguments of `BM_mesh_bisect_plane` other than the mesh, in upstream
/// order. The `oflag_*` fields are operator-flag bits (`short` upstream)
/// OR-ed onto the `oflag` field of affected elements.
#[derive(Clone, Copy, Debug)]
pub struct BisectPlaneParams {
    pub plane: Plane,
    /// Snap verts that lie within `eps` of the plane onto it.
    pub use_snap_center: bool,
    /// Only bisect tagged edges and faces. Tagged vertices are also
    /// handled (needed for loose vertices); vertices used by tagged
    /// edges are treated as tagged too.
    pub use_tag: bool,
    /// Operator flag enabled for geometry on the plane (existing and
    /// created).
    pub oflag_center: i16,
    /// Operator flag enabled for newly created geometry.
    pub oflag_new: i16,
    /// Distance within which a vertex counts as on the plane.
    pub eps: f32,
}

impl BisectPlaneParams {
    pub fn new(plane: Plane) -> Self {
        Self {
            plane,
            use_snap_center: false,
            use_tag: false,
            oflag_center: 0,
            oflag_new: 0,
            eps: 1e-6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_math() {
        // Plane x = 2.
        let plane = plane_from_point_normal([2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(plane, [1.0, 0.0, 0.0, -2.0]);
        assert_eq!(plane_point_side(&plane, [5.0, 1.0, 1.0]), 3.0);
        assert_eq!(closest_to_plane(&plane, [5.0, 1.0, 1.0]), [2.0, 1.0, 1.0]);
    }

    #[test]
    fn plane_normalize_scales_d() {
        let mut plane = [0.0, 0.0, 2.0, -4.0];
        assert_eq!(plane_normalize(&mut plane), 2.0);
        assert_eq!(plane, [0.0, 0.0, 1.0, -2.0]);
    }
}
