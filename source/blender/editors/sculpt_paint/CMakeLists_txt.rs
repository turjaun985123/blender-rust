//! Build definition for bf_editor_sculpt_paint (CMakeLists.txt mirror).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_editor_sculpt_paint";
pub const TEST_SUITE_NAME: &str = "editor_sculpt_paint";
/// add_dependencies(bf_editor_sculpt_paint bf_rna) for RNA_prototypes.hh.
pub const EXTRA_DEPENDENCIES: &[&str] = &["bf_rna"];
pub const INCLUDE_DIRS: &[&str] = &[
    "../..",
    "../asset",
    "../include",
    "../mesh",
    "../uvedit",
    "../../blenlib",
    "../../makesrna",
    "../../../../intern/eigen",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const INCLUDE_SYSTEM_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "brush_asset_ops.cc",
    "paint_cursor.cc",
    "paint_curve.cc",
    "paint_curve_undo.cc",
    "paint_ops.cc",
    "paint_sample_color.cc",
    "paint_stroke.cc",
    "paint_utils.cc",
    "palette.cc",
    "sculpt_uv.cc",
    "curves/sculpt_add.cc",
    "curves/sculpt_brush.cc",
    "curves/sculpt_comb.cc",
    "curves/sculpt_cut.cc",
    "curves/sculpt_delete.cc",
    "curves/sculpt_density.cc",
    "curves/sculpt_grow_shrink.cc",
    "curves/sculpt_ops.cc",
    "curves/sculpt_pinch.cc",
    "curves/sculpt_puff.cc",
    "curves/sculpt_selection.cc",
    "curves/sculpt_selection_paint.cc",
    "curves/sculpt_slide.cc",
    "curves/sculpt_smooth.cc",
    "curves/sculpt_snake_hook.cc",
    "grease_pencil/draw_ops.cc",
    "grease_pencil/erase.cc",
    "grease_pencil/fill.cc",
    "grease_pencil/interpolate.cc",
    "grease_pencil/paint.cc",
    "grease_pencil/paint_common.cc",
    "grease_pencil/paint_cursor.cc",
    "grease_pencil/sculpt_clone.cc",
    "grease_pencil/sculpt_grab.cc",
    "grease_pencil/sculpt_pinch.cc",
    "grease_pencil/sculpt_push.cc",
    "grease_pencil/sculpt_randomize.cc",
    "grease_pencil/sculpt_smooth.cc",
    "grease_pencil/sculpt_strength.cc",
    "grease_pencil/sculpt_thickness.cc",
    "grease_pencil/sculpt_twist.cc",
    "grease_pencil/tint.cc",
    "grease_pencil/trace.cc",
    "grease_pencil/trace_util.cc",
    "grease_pencil/vertex_average.cc",
    "grease_pencil/vertex_blur.cc",
    "grease_pencil/vertex_paint.cc",
    "grease_pencil/vertex_replace.cc",
    "grease_pencil/vertex_smear.cc",
    "grease_pencil/weight_average.cc",
    "grease_pencil/weight_blur.cc",
    "grease_pencil/weight_draw.cc",
    "grease_pencil/weight_smear.cc",
    "mesh/mesh_paint.cc",
    "mesh/paint_canvas.cc",
    "mesh/paint_cursor.cc",
    "mesh/paint_hide.cc",
    "mesh/paint_image.cc",
    "mesh/paint_image_2d.cc",
    "mesh/paint_image_2d_curve_mask.cc",
    "mesh/paint_image_3d.cc",
    "mesh/paint_image_ops_paint.cc",
    "mesh/paint_image_proj.cc",
    "mesh/paint_mask.cc",
    "mesh/paint_vertex.cc",
    "mesh/paint_vertex_color_ops.cc",
    "mesh/paint_vertex_weight_ops.cc",
    "mesh/paint_vertex_weight_utils.cc",
    "mesh/paint_weight.cc",
    "mesh/sculpt.cc",
    "mesh/sculpt_automasking.cc",
    "mesh/sculpt_boundary.cc",
    "mesh/sculpt_cloth.cc",
    "mesh/sculpt_detail.cc",
    "mesh/sculpt_dyntopo.cc",
    "mesh/sculpt_expand.cc",
    "mesh/sculpt_face_set.cc",
    "mesh/sculpt_filter_color.cc",
    "mesh/sculpt_filter_mask.cc",
    "mesh/sculpt_filter_mesh.cc",
    "mesh/sculpt_flood_fill.cc",
    "mesh/sculpt_geodesic.cc",
    "mesh/sculpt_gesture.cc",
    "mesh/sculpt_hide.cc",
    "mesh/sculpt_mask_extract.cc",
    "mesh/sculpt_mask_init.cc",
    "mesh/sculpt_ops.cc",
    "mesh/sculpt_paint_color.cc",
    "mesh/sculpt_pose.cc",
    "mesh/sculpt_project.cc",
    "mesh/sculpt_smooth.cc",
    "mesh/sculpt_transform.cc",
    "mesh/sculpt_trim.cc",
    "mesh/sculpt_undo.cc",
    "paint_cursor.hh",
    "paint_intern.hh",
    "curves/sculpt_intern.hh",
    "grease_pencil/grease_pencil_intern.hh",
    "grease_pencil/trace_util.hh",
    "grease_pencil/weight_paint.hh",
    "mesh/image_paint_intern.hh",
    "mesh/mesh_brush_common.hh",
    "mesh/mesh_paint.hh",
    "mesh/paint_hide.hh",
    "mesh/paint_mask.hh",
    "mesh/sculpt_automask.hh",
    "mesh/sculpt_boundary.hh",
    "mesh/sculpt_cloth.hh",
    "mesh/sculpt_color.hh",
    "mesh/sculpt_dyntopo.hh",
    "mesh/sculpt_expand.hh",
    "mesh/sculpt_face_set.hh",
    "mesh/sculpt_filter.hh",
    "mesh/sculpt_flood_fill.hh",
    "mesh/sculpt_geodesic.hh",
    "mesh/sculpt_gesture.hh",
    "mesh/sculpt_hide.hh",
    "mesh/sculpt_intern.hh",
    "mesh/sculpt_islands.hh",
    "mesh/sculpt_pose.hh",
    "mesh/sculpt_smooth.hh",
    "mesh/sculpt_undo.hh",
    "mesh/vw_paint_intern.hh",
    "mesh/brushes/bmesh_topology_rake.cc",
    "mesh/brushes/clay.cc",
    "mesh/brushes/clay_strips.cc",
    "mesh/brushes/clay_thumb.cc",
    "mesh/brushes/crease.cc",
    "mesh/brushes/draw.cc",
    "mesh/brushes/draw_face_sets.cc",
    "mesh/brushes/draw_sharp.cc",
    "mesh/brushes/draw_vector_displacement.cc",
    "mesh/brushes/elastic_deform.cc",
    "mesh/brushes/enhance_details.cc",
    "mesh/brushes/grab.cc",
    "mesh/brushes/inflate.cc",
    "mesh/brushes/layer.cc",
    "mesh/brushes/mask.cc",
    "mesh/brushes/multiplane_scrape.cc",
    "mesh/brushes/multires_displacement_eraser.cc",
    "mesh/brushes/multires_displacement_smear.cc",
    "mesh/brushes/pinch.cc",
    "mesh/brushes/plane.cc",
    "mesh/brushes/relax.cc",
    "mesh/brushes/rotate.cc",
    "mesh/brushes/scene_project.cc",
    "mesh/brushes/smooth.cc",
    "mesh/brushes/smooth_mask.cc",
    "mesh/brushes/snake_hook.cc",
    "mesh/brushes/surface_smooth.cc",
    "mesh/brushes/thumb.cc",
    "mesh/brushes/topology_slide.cc",
    "mesh/brushes/brushes.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::asset_system",
    "bf::blenkernel",
    "bf::animrig",
    "bf::blenlib",
    "bf::blenloader",
    "bf::blentranslation",
    "bf::bmesh",
    "bf::depsgraph",
    "bf::dna",
    "bf::draw",
    "bf::functions",
    "bf::geometry",
    "bf::gpu",
    "bf::imbuf",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::nodes",
    "bf::render",
    "bf::windowmanager",
    "bf::dependencies::zstd",
    "bf::dependencies::optional::potrace",
];
pub const TEST_SOURCES: &[&str] = &[
    "mesh/mesh_brush_common_tests.cc",
    "mesh/paint_test.cc",
    "mesh/sculpt_boundary_tests.cc",
    "mesh/sculpt_detail_test.cc",
    "mesh/sculpt_undo_test.cc",
];
pub const TEST_LINK_LIBRARIES: &[&str] = &["bf_rna"]; // plus LINK_LIBRARIES

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildOptions { pub with_gtests: bool, pub with_tbb: bool, pub msvc_clang: bool }
/// Conditional compile flags: /D_LIBCPP_VERSION only for MSVC clang + TBB.
pub fn extra_cxx_flags(opts: BuildOptions) -> Vec<&'static str> {
    if opts.with_tbb && opts.msvc_clang { vec!["/D_LIBCPP_VERSION"] } else { Vec::new() }
}
pub fn test_suite_enabled(opts: BuildOptions) -> bool { opts.with_gtests }
pub fn sources_with_extension(ext: &str) -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(ext)).collect()
}
pub fn sources_in_dir(dir: &str) -> Vec<&'static str> {
    let prefix = format!("{dir}/"); 
    SOURCES.iter().copied().filter(|s| s.starts_with(&prefix)).collect()
}
pub fn is_linked(lib: &str) -> bool { LINK_LIBRARIES.contains(&lib) }
/// blender_add_lib invocation summary.
pub fn library_definition() -> (&'static str, usize, usize, usize) {
    (LIBRARY_NAME, SOURCES.len(), INCLUDE_DIRS.len(), LINK_LIBRARIES.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists_nonempty_and_unique() {
        assert!(SOURCES.len() > 100);
        let mut sorted = SOURCES.to_vec(); sorted.sort_unstable(); sorted.dedup();
        assert_eq!(sorted.len(), SOURCES.len());
        assert!(SOURCES.contains(&"brush_asset_ops.cc"));
        assert!(SOURCES.contains(&"curves/sculpt_add.cc"));
    }
    #[test] fn dirs_and_exts() {
        assert!(!sources_in_dir("curves").is_empty());
        assert!(!sources_in_dir("grease_pencil").is_empty());
        assert!(!sources_in_dir("mesh/brushes").is_empty());
        assert!(sources_with_extension(".hh").iter().all(|s| s.ends_with(".hh")));
        assert!(sources_with_extension(".cc").len() > sources_with_extension(".hh").len());
    }
    #[test] fn libs_and_flags() {
        assert!(is_linked("bf::blenkernel")); assert!(is_linked("bf::gpu"));
        assert!(!is_linked("bf::nonexistent"));
        let on = BuildOptions { with_gtests: true, with_tbb: true, msvc_clang: true };
        assert_eq!(extra_cxx_flags(on), vec!["/D_LIBCPP_VERSION"]);
        assert!(test_suite_enabled(on));
        let off = BuildOptions { with_gtests: false, with_tbb: true, msvc_clang: false };
        assert!(extra_cxx_flags(off).is_empty()); assert!(!test_suite_enabled(off));
        assert_eq!(TEST_SOURCES.len(), 5);
    }
}
