//! Rust equivalent of upstream `source/blender/draw/intern/shaders/bsl_shader_linting.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/bsl_shader_linting.cc";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

pub const LINTED_HEADERS: &[&str] = &[
    "draw_aabb.bsl.hh",
    "draw_colormanagement.bsl.hh",
    "draw_curves_interpolation.bsl.hh",
    "draw_curves_length_intercept.bsl.hh",
    "draw_curves_topology.bsl.hh",
    "draw_debug_draw_display.bsl.hh",
    "draw_gsplat.bsl.hh",
    "draw_gsplat_lib.bsl.hh",
    "draw_math_geom.bsl.hh",
    "draw_mesh_compress.bsl.hh",
    "draw_mesh_to_corner.bsl.hh",
    "draw_model.bsl.hh",
    "draw_resource_finalize.bsl.hh",
    "draw_shape.bsl.hh",
    "draw_transparency_lib.bsl.hh",
    "draw_view.bsl.hh",
    "draw_view_finalize.bsl.hh",
    "draw_visibility.bsl.hh",
    "subdiv_attrib_interp.bsl.hh",
    "subdiv_common.bsl.hh",
    "subdiv_ibo_generate.bsl.hh",
    "subdiv_patch_evaluation.bsl.hh",
    "subdiv_vbo_generate.bsl.hh",
];
/// One translation unit including every header above, for syntax linting
/// and IDE integration. The entry point intentionally does nothing.
pub fn main() {}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn header_list(){
        assert_eq!(LINTED_HEADERS.len(),23);
        assert!(LINTED_HEADERS.iter().all(|h|h.ends_with(".bsl.hh")));
        main();
    }
}
