//! Rust port of `source/blender/bmesh/CMakeLists.txt` (commit 7d892b4e).
//! Build description of the `bf_bmesh` library as Rust constants:
//! sources, include dirs, link deps, conditional options and tests.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 213;
/// Conversion status of this file.
pub const STATUS: &str = "written";


pub const LIBRARY_NAME: &str = "bf_bmesh";
pub const LIBRARY_ALIAS: &str = "bf::bmesh";
pub const INCLUDE_DIRS: &[&str] = &[".", "../../../intern/eigen", "../../../extern/rangetree"];
pub const INCLUDE_DIRS_SYS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "operators/bmo_beautify.cc",
    "operators/bmo_bevel.cc",
    "operators/bmo_bisect_plane.cc",
    "operators/bmo_bridge.cc",
    "operators/bmo_circularize.cc",
    "operators/bmo_connect.cc",
    "operators/bmo_connect_concave.cc",
    "operators/bmo_connect_nonplanar.cc",
    "operators/bmo_connect_pair.cc",
    "operators/bmo_create.cc",
    "operators/bmo_curve_edge_loops_between_selected.cc",
    "operators/bmo_dissolve.cc",
    "operators/bmo_dupe.cc",
    "operators/bmo_edgenet.cc",
    "operators/bmo_extrude.cc",
    "operators/bmo_fill_attribute.cc",
    "operators/bmo_fill_edgeloop.cc",
    "operators/bmo_fill_grid.cc",
    "operators/bmo_fill_holes.cc",
    "operators/bmo_flatten.cc",
    "operators/bmo_hull.cc",
    "operators/bmo_inset.cc",
    "operators/bmo_join_triangles.cc",
    "operators/bmo_mesh_convert.cc",
    "operators/bmo_mirror.cc",
    "operators/bmo_normals.cc",
    "operators/bmo_offset_edgeloops.cc",
    "operators/bmo_planar_faces.cc",
    "operators/bmo_poke.cc",
    "operators/bmo_primitive.cc",
    "operators/bmo_relax_edge_loops.cc",
    "operators/bmo_removedoubles.cc",
    "operators/bmo_rotate_edges.cc",
    "operators/bmo_smooth_laplacian.cc",
    "operators/bmo_space_edge_loops_evenly.cc",
    "operators/bmo_split_edges.cc",
    "operators/bmo_subdivide.cc",
    "operators/bmo_subdivide_edgering.cc",
    "operators/bmo_symmetrize.cc",
    "operators/bmo_fit_edge_loops_to_annotation.cc",
    "operators/bmo_triangulate.cc",
    "operators/bmo_unsubdivide.cc",
    "operators/bmo_utils.cc",
    "operators/bmo_wireframe.cc",
    "intern/bmesh_callback_generic.cc",
    "intern/bmesh_callback_generic.hh",
    "intern/bmesh_construct.cc",
    "intern/bmesh_construct.hh",
    "intern/bmesh_core.cc",
    "intern/bmesh_core.hh",
    "intern/bmesh_delete.cc",
    "intern/bmesh_delete.hh",
    "intern/bmesh_edgeloop.cc",
    "intern/bmesh_edgeloop.hh",
    "intern/bmesh_inline.hh",
    "intern/bmesh_interp.cc",
    "intern/bmesh_interp.hh",
    "intern/bmesh_iterators.cc",
    "intern/bmesh_iterators.hh",
    "intern/bmesh_iterators_inline.hh",
    "intern/bmesh_iterators_parallel.hh",
    "intern/bmesh_log.cc",
    "intern/bmesh_log.hh",
    "intern/bmesh_marking.cc",
    "intern/bmesh_marking.hh",
    "intern/bmesh_mesh.cc",
    "intern/bmesh_mesh.hh",
    "intern/bmesh_mesh_convert.cc",
    "intern/bmesh_mesh_convert.hh",
    "intern/bmesh_mesh_debug.cc",
    "intern/bmesh_mesh_debug.hh",
    "intern/bmesh_mesh_duplicate.cc",
    "intern/bmesh_mesh_duplicate.hh",
    "intern/bmesh_mesh_normals.cc",
    "intern/bmesh_mesh_normals.hh",
    "intern/bmesh_mesh_partial_update.cc",
    "intern/bmesh_mesh_partial_update.hh",
    "intern/bmesh_mesh_tessellate.cc",
    "intern/bmesh_mesh_tessellate.hh",
    "intern/bmesh_mesh_validate.cc",
    "intern/bmesh_mesh_validate.hh",
    "intern/bmesh_mods.cc",
    "intern/bmesh_mods.hh",
    "intern/bmesh_opdefines.cc",
    "intern/bmesh_operator_api_inline.hh",
    "intern/bmesh_operators.cc",
    "intern/bmesh_operators.hh",
    "intern/bmesh_operators_private.hh",
    "intern/bmesh_polygon.cc",
    "intern/bmesh_polygon.hh",
    "intern/bmesh_polygon_edgenet.cc",
    "intern/bmesh_polygon_edgenet.hh",
    "intern/bmesh_private.hh",
    "intern/bmesh_query.cc",
    "intern/bmesh_query.hh",
    "intern/bmesh_query_inline.hh",
    "intern/bmesh_query_uv.cc",
    "intern/bmesh_query_uv.hh",
    "intern/bmesh_structure.cc",
    "intern/bmesh_structure.hh",
    "intern/bmesh_structure_inline.hh",
    "intern/bmesh_uvselect.cc",
    "intern/bmesh_uvselect.hh",
    "intern/bmesh_walkers.cc",
    "intern/bmesh_walkers.hh",
    "intern/bmesh_walkers_impl.cc",
    "intern/bmesh_walkers_private.hh",
    "intern/bmesh_error.hh",
    "intern/bmesh_operator_api.hh",
    "tools/bmesh_beautify.cc",
    "tools/bmesh_beautify.hh",
    "tools/bmesh_bevel.cc",
    "tools/bmesh_bevel.hh",
    "tools/bmesh_bisect_plane.cc",
    "tools/bmesh_bisect_plane.hh",
    "tools/bmesh_boolean.cc",
    "tools/bmesh_boolean.hh",
    "tools/bmesh_decimate.hh",
    "tools/bmesh_decimate_collapse.cc",
    "tools/bmesh_decimate_dissolve.cc",
    "tools/bmesh_decimate_unsubdivide.cc",
    "tools/bmesh_edgenet.cc",
    "tools/bmesh_edgenet.hh",
    "tools/bmesh_edgesplit.cc",
    "tools/bmesh_edgesplit.hh",
    "tools/bmesh_intersect.cc",
    "tools/bmesh_intersect.hh",
    "tools/bmesh_intersect_edges.cc",
    "tools/bmesh_intersect_edges.hh",
    "tools/bmesh_path.cc",
    "tools/bmesh_path.hh",
    "tools/bmesh_path_region.cc",
    "tools/bmesh_path_region.hh",
    "tools/bmesh_path_region_uv.cc",
    "tools/bmesh_path_region_uv.hh",
    "tools/bmesh_path_uv.cc",
    "tools/bmesh_path_uv.hh",
    "tools/bmesh_region_match.cc",
    "tools/bmesh_region_match.hh",
    "tools/bmesh_separate.cc",
    "tools/bmesh_separate.hh",
    "tools/bmesh_triangulate.cc",
    "tools/bmesh_triangulate.hh",
    "tools/bmesh_wireframe.cc",
    "tools/bmesh_wireframe.hh",
    "bmesh_class.hh",
    "bmesh.hh",
    "bmesh_tools.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::depsgraph",
    "bf::dna", "bf::intern::clog", "bf::intern::guardedalloc", "extern_rangetree",
];
pub const OPTIONAL_LINK_LIBRARIES: &[&str] = &[
    "bf::dependencies::optional::gmp", "bf::dependencies::optional::tbb",
    "bf::dependencies::optional::bullet",
];
pub const TEST_SOURCES: &[&str] = &["tests/bmesh_core_test.cc"];
pub const TEST_LIBRARY_NAME: &str = "bmesh";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions { pub with_bullet: bool, pub with_freestyle: bool, pub with_gtests: bool, pub msvc_non_clang: bool }
impl BuildOptions {
    pub fn include_dirs(&self) -> Vec<&'static str> {
        let mut v = INCLUDE_DIRS.to_vec();
        if self.with_bullet { v.push("../../../intern/rigidbody"); }
        v
    }
    pub fn compile_definitions(&self) -> Vec<&'static str> {
        if self.with_freestyle { vec!["WITH_FREESTYLE"] } else { Vec::new() }
    }
    pub fn compile_options(&self) -> Vec<&'static str> {
        if self.msvc_non_clang { vec!["/WX", "/wd4101"] } else { Vec::new() }
    }
    pub fn test_sources(&self) -> &'static [&'static str] {
        if self.with_gtests { TEST_SOURCES } else { &[] }
    }
}
pub fn operator_sources() -> Vec<&'static str> { SOURCES.iter().copied().filter(|s| s.starts_with("operators/")).collect() }
pub fn intern_sources() -> Vec<&'static str> { SOURCES.iter().copied().filter(|s| s.starts_with("intern/")).collect() }
pub fn tool_sources() -> Vec<&'static str> { SOURCES.iter().copied().filter(|s| s.starts_with("tools/")).collect() }
pub fn public_headers() -> Vec<&'static str> { vec!["bmesh.hh", "bmesh_tools.hh", "bmesh_class.hh"] }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sources_cover_areas() {
        assert!(operator_sources().len() > 40);
        assert!(intern_sources().iter().any(|s| *s == "intern/bmesh_core.cc"));
        assert!(tool_sources().iter().any(|s| *s == "tools/bmesh_boolean.cc"));
        assert_eq!(SOURCES.len(), operator_sources().len() + intern_sources().len() + tool_sources().len() + 3);
    }
    #[test] fn options_gate_extras() {
        let o = BuildOptions { with_bullet: true, with_freestyle: true, with_gtests: true, msvc_non_clang: true };
        assert!(o.include_dirs().contains(&"../../../intern/rigidbody"));
        assert_eq!(o.compile_definitions(), vec!["WITH_FREESTYLE"]);
        assert_eq!(o.compile_options(), vec!["/WX", "/wd4101"]);
        assert_eq!(o.test_sources().len(), 1);
        assert!(BuildOptions::default().test_sources().is_empty());
    }
}
