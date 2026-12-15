//! Rust equivalent of `mathutils_geometry.hh`: module init declaration.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_geometry.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_geometry() -> ModuleDef {
    ModuleDef {
        name: "mathutils.geometry",
        methods: &[
            "intersect_ray_tri", "intersect_point_line", "intersect_point_line_segment",
            "intersect_point_tri", "closest_point_on_tri", "intersect_point_tri_2d",
            "intersect_point_quad_2d", "intersect_line_line", "intersect_line_line_2d",
            "intersect_line_plane", "intersect_plane_plane", "intersect_line_sphere",
            "intersect_line_sphere_2d", "distance_point_to_plane",
            "intersect_sphere_sphere_2d", "intersect_tri_tri_2d", "area_tri",
            "volume_tetrahedron", "normal", "barycentric_transform", "points_in_planes",
            "interpolate_bezier", "tessellate_polygon", "convex_hull_2d",
            "delaunay_2d_cdt", "box_fit_2d", "box_pack_2d",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_surface() {
        let m = py_init_mathutils_geometry();
        assert_eq!(m.methods.len(), 27);
    }
}
