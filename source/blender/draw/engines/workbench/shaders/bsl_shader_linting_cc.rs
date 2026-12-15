//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/bsl_shader_linting.cc` (write-only conversion, commit 7d892b4e).
//! BSL linting TU including workbench shaders as C++.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/bsl_shader_linting.cc";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

pub const INCLUDED_SHADERS: &[&str] = &[
    "workbench_cavity.bsl.hh", "workbench_common.bsl.hh", "workbench_composite.bsl.hh",
    "workbench_curvature.bsl.hh", "workbench_fx_dof.bsl.hh", "workbench_fx_outline.bsl.hh",
    "workbench_fx_taa.bsl.hh", "workbench_image.bsl.hh", "workbench_matcap.bsl.hh",
    "workbench_material.bsl.hh", "workbench_prepass.bsl.hh", "workbench_shadow.bsl.hh",
    "workbench_shadow_raytrace.bsl.hh", "workbench_shadow_visibility.bsl.hh",
    "workbench_volume.bsl.hh", "workbench_world_light.bsl.hh"];
pub fn main() {}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lint() { assert_eq!(INCLUDED_SHADERS.len(), 16); main(); }
}
