//! Build manifest for the geometry module (bf_geometry), transcribed as data.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written";

pub const INCLUDE_DIRS: &[&str] = &[
    "PUBLIC .",
    "PUBLIC xpbd",
    "../makesrna",
    "../../../intern/eigen",
    "../draw/intern",
    "../gpu",
];
pub const SOURCES: &[&str] = &[
    "intern/add_curves_on_mesh.cc",
    "intern/curve_constraints.cc",
    "intern/curves_remove_and_split.cc",
    "intern/extend_curves.cc",
    "intern/extract_elements.cc",
    "intern/fillet_curves.cc",
    "intern/fit_curves.cc",
    "intern/foreach_geometry.cc",
    "intern/interpolate_curves.cc",
    "intern/join_geometries.cc",
    "intern/merge_curves.cc",
    "intern/merge_layers.cc",
    "intern/mesh_bevel.cc",
    "intern/mesh_boolean.cc",
    "intern/mesh_boolean_manifold.cc",
    "intern/mesh_copy_selection.cc",
    "intern/mesh_from_bmesh_operator.cc",
    "intern/mesh_merge_verts.cc",
    "intern/mesh_primitive_cuboid.cc",
    "intern/mesh_primitive_cylinder_cone.cc",
    "intern/mesh_primitive_grid.cc",
    "intern/mesh_primitive_line.cc",
    "intern/mesh_primitive_uv_sphere.cc",
    "intern/mesh_primitive_ico_sphere.cc",
    "intern/mesh_selection.cc",
    "intern/mesh_split_edges.cc",
    "intern/mesh_to_curve_convert.cc",
    "intern/mesh_to_volume.cc",
    "intern/mesh_triangulate.cc",
    "intern/mix_geometries.cc",
    "intern/point_merge.cc",
    "intern/points_to_volume.cc",
    "intern/randomize.cc",
    "intern/realize_instances.cc",
    "intern/reorder.cc",
    "intern/resample_curves.cc",
    "intern/reverse_uv_sampler.cc",
    "intern/separate_geometry.cc",
    "intern/set_curve_type.cc",
    "intern/simplify_curves.cc",
    "intern/smooth_curves.cc",
    "intern/subdivide_curves.cc",
    "intern/transform.cc",
    "intern/trim_curves.cc",
    "intern/uv_pack.cc",
    "intern/uv_parametrizer.cc",
    "intern/volume_grid_resample.cc",
    "xpbd/intern/xpbd_constraint_coloring.cc",
    "GEO_add_curves_on_mesh.hh",
    "GEO_curve_constraints.hh",
    "GEO_curves_remove_and_split.hh",
    "GEO_extend_curves.hh",
    "GEO_extract_elements.hh",
    "GEO_fillet_curves.hh",
    "GEO_fit_curves.hh",
    "GEO_foreach_geometry.hh",
    "GEO_grid_samplers.hh",
    "GEO_interpolate_curves.hh",
    "GEO_join_geometries.hh",
    "GEO_merge_curves.hh",
    "GEO_merge_layers.hh",
    "GEO_mesh_bevel.hh",
    "GEO_mesh_boolean.hh",
    "GEO_mesh_copy_selection.hh",
    "GEO_mesh_from_bmesh_operator.hh",
    "GEO_mesh_merge_verts.hh",
    "GEO_mesh_primitive_cuboid.hh",
    "GEO_mesh_primitive_cylinder_cone.hh",
    "GEO_mesh_primitive_grid.hh",
    "GEO_mesh_primitive_line.hh",
    "GEO_mesh_primitive_ico_sphere.hh",
    "GEO_mesh_primitive_uv_sphere.hh",
    "GEO_mesh_selection.hh",
    "GEO_mesh_split_edges.hh",
    "GEO_mesh_to_curve.hh",
    "GEO_mesh_to_volume.hh",
    "GEO_mesh_triangulate.hh",
    "GEO_mix_geometries.hh",
    "GEO_point_merge.hh",
    "GEO_points_to_volume.hh",
    "GEO_randomize.hh",
    "GEO_realize_instances.hh",
    "GEO_reorder.hh",
    "GEO_resample_curves.hh",
    "GEO_reverse_uv_sampler.hh",
    "GEO_separate_geometry.hh",
    "GEO_set_curve_type.hh",
    "GEO_simplify_curves.hh",
    "GEO_smooth_curves.hh",
    "GEO_subdivide_curves.hh",
    "GEO_transform.hh",
    "GEO_trim_curves.hh",
    "GEO_uv_pack.hh",
    "GEO_uv_parametrizer.hh",
    "GEO_volume_grid_resample.hh",
    "xpbd/GEO_xpbd_constraint_align_rotations.hh",
    "xpbd/GEO_xpbd_constraint_collision_edge.hh",
    "xpbd/GEO_xpbd_constraint_collision_face.hh",
    "xpbd/GEO_xpbd_constraint_coloring.hh",
    "xpbd/GEO_xpbd_constraint_coloring_utils.hh",
    "xpbd/GEO_xpbd_constraint_damping_angular.hh",
    "xpbd/GEO_xpbd_constraint_damping_linear.hh",
    "xpbd/GEO_xpbd_constraint_distance.hh",
    "xpbd/GEO_xpbd_constraint_friction_edge.hh",
    "xpbd/GEO_xpbd_constraint_friction_face.hh",
    "xpbd/GEO_xpbd_constraint_math.hh",
    "xpbd/GEO_xpbd_constraint_pin_position.hh",
    "xpbd/GEO_xpbd_constraint_pin_rotation.hh",
    "xpbd/GEO_xpbd_constraint_rod_bend_twist.hh",
    "xpbd/GEO_xpbd_constraint_rod_stretch_shear.hh",
    "xpbd/GEO_xpbd_constraint_set.hh",
    "xpbd/GEO_xpbd_constraint_set_params.hh",
    "xpbd/GEO_xpbd_constraint_set_templated.hh",
    "xpbd/GEO_xpbd_geometry_ref.hh",
    "xpbd/GEO_xpbd_updater_gauss_seidel.hh",
    "xpbd/GEO_xpbd_updater_velocity.hh",
    "intern/mesh_boolean_intern.hh",
    "intern/mesh_boolean_manifold.hh",
];
pub const LIBRARIES: &[&str] = &[
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::bmesh",
    "PRIVATE bf::dna",
    "PRIVATE bf::functions",
    "PRIVATE bf::nodes",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::intern::profile",
    "PRIVATE bf::extern::curve_fit_nd",
    "PRIVATE bf::dependencies::optional::manifold",
    "PRIVATE bf::dependencies::optional::gmp",
];
pub const TEST_SOURCES: &[&str] = &[

];

pub const LIBRARY_NAME: &str = "bf_geometry";
pub const LIBRARY_ALIAS: &str = "bf::geometry";
pub const TEST_LIBRARY_NAME: &str = "bf_geometry_tests";
/// Optional build features mirroring the CMake conditionals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions { pub with_uv_slim: bool, pub with_manifold: bool, pub with_gtests: bool }
impl BuildOptions {
    pub fn definitions(&self) -> Vec<&'static str> {
        let mut d = Vec::new();
        if self.with_uv_slim { d.push("WITH_UV_SLIM"); }
        if self.with_manifold { d.push("WITH_MANIFOLD"); }
        d
    }
    pub fn include_dirs(&self) -> Vec<&'static str> {
        let mut v: Vec<_> = INCLUDE_DIRS.to_vec();
        if self.with_uv_slim { v.push("../../../intern/slim"); }
        v
    }
    pub fn test_sources(&self) -> &'static [&'static str] {
        if self.with_gtests { TEST_SOURCES } else { &[] }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists_nonempty() { assert!(SOURCES.len() > 100); assert!(LIBRARIES.iter().any(|l| l.contains("blenkernel"))); }
    #[test] fn options_gate_tests() { assert!(BuildOptions::default().test_sources().is_empty()); }
}
