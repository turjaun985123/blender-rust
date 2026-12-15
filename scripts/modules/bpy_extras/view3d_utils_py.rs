//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/view3d_utils.py`.
//!
//! Module API (4 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/view3d_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy region/view3d data omitted; projection/unprojection math implemented over stand-in matrices";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('region_2d_to_vector_3d', 'region_2d_to_origin_3d', 'region_2d_to_location_3d', 'location_3d_to_region_2d')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("region_2d_to_vector_3d", "region, rv3d, coord"),
    ("region_2d_to_origin_3d", "region, rv3d, coord, clamp"),
    ("region_2d_to_location_3d", "region, rv3d, coord, depth_location"),
    ("location_3d_to_region_2d", "region, rv3d, coord, default"),
];

/// 2D region coordinate.
pub type Region2d = (f64, f64);
/// 3D world coordinate.
pub type Vector3d = (f64, f64, f64);

/// Project a world point to region coordinates with a 4x4
/// perspective matrix (stand-in for `location_3d_to_region_2d`).
pub fn location_3d_to_region_2d(
    region_size: (f64, f64),
    perspective: [[f64; 4]; 4],
    location: Vector3d,
) -> Option<Region2d> {
    let (x, y, z) = location;
    let clip_x = perspective[0][0] * x + perspective[0][1] * y + perspective[0][2] * z + perspective[0][3];
    let clip_y = perspective[1][0] * x + perspective[1][1] * y + perspective[1][2] * z + perspective[1][3];
    let clip_w = perspective[3][0] * x + perspective[3][1] * y + perspective[3][2] * z + perspective[3][3];
    if clip_w == 0.0 {
        return None;
    }
    let ndc_x = clip_x / clip_w;
    let ndc_y = clip_y / clip_w;
    Some(((ndc_x * 0.5 + 0.5) * region_size.0, (ndc_y * 0.5 + 0.5) * region_size.1))
}

/// Ray through a region coordinate given view origin and basis vectors
/// (stand-in for `region_2d_to_origin_3d` + `region_2d_to_vector_3d`).
pub fn region_2d_to_ray(
    region_size: (f64, f64),
    coord: Region2d,
    origin: Vector3d,
    right: Vector3d,
    up: Vector3d,
    forward: Vector3d,
    focal: f64,
) -> (Vector3d, Vector3d) {
    let ndc_x = (coord.0 / region_size.0) * 2.0 - 1.0;
    let ndc_y = (coord.1 / region_size.1) * 2.0 - 1.0;
    let dir = (
        right.0 * ndc_x + up.0 * ndc_y + forward.0 * focal,
        right.1 * ndc_x + up.1 * ndc_y + forward.1 * focal,
        right.2 * ndc_x + up.2 * ndc_y + forward.2 * focal,
    );
    let len = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt();
    let dir = if len > 0.0 { (dir.0 / len, dir.1 / len, dir.2 / len) } else { dir };
    (origin, dir)
}

/// Point where a region ray crosses the plane through `plane_point`
/// with `plane_normal` (stand-in for `region_2d_to_location_3d`).
pub fn ray_plane_intersection(
    origin: Vector3d,
    direction: Vector3d,
    plane_point: Vector3d,
    plane_normal: Vector3d,
) -> Option<Vector3d> {
    let denom = direction.0 * plane_normal.0 + direction.1 * plane_normal.1 + direction.2 * plane_normal.2;
    if denom.abs() < 1e-12 {
        return None;
    }
    let diff = (plane_point.0 - origin.0, plane_point.1 - origin.1, plane_point.2 - origin.2);
    let t = (diff.0 * plane_normal.0 + diff.1 * plane_normal.1 + diff.2 * plane_normal.2) / denom;
    Some((origin.0 + direction.0 * t, origin.1 + direction.1 * t, origin.2 + direction.2 * t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_projection_maps_center() {
        let identity = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        assert_eq!(location_3d_to_region_2d((800.0, 600.0), identity, (0.0, 0.0, 0.0)), Some((400.0, 300.0)));
    }

    #[test]
    fn ray_hits_plane() {
        let (origin, dir) = region_2d_to_ray(
            (100.0, 100.0), (50.0, 50.0), (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, -1.0), 1.0,
        );
        let hit = ray_plane_intersection(origin, dir, (0.0, 0.0, -5.0), (0.0, 0.0, 1.0)).unwrap();
        assert!((hit.2 + 5.0).abs() < 1e-9);
    }
}
