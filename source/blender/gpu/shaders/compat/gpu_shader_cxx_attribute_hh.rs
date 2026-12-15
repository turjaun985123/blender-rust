//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/compat/gpu_shader_cxx_attribute.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/compat/gpu_shader_cxx_attribute.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 170;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ template/operator and backend type surface not fully mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#if !defined(_MSC_VER) || defined(__clang__)

#  define compute maybe_unused

#  define vertex maybe_unused

#  define fragment maybe_unused

#  define local_size(...) maybe_unused

#  define early_fragment_tests maybe_unused

#  define metal_max_total_threads_per_threadgroup(count) maybe_unused

#  define clip_control maybe_unused

#  define texture_atomic maybe_unused

#  define no_fast_math maybe_unused

#  define local_invocation_id maybe_unused

#  define global_invocation_id maybe_unused

#  define local_invocation_index maybe_unused

#  define work_group_id maybe_unused

#  define num_work_groups maybe_unused

#  define attribute(slot) maybe_unused

#  define flat maybe_unused
#  define smooth maybe_unused
#  define no_perspective maybe_unused

#  define position maybe_unused

#  define point_size maybe_unused

#  define clip_distance maybe_unused

#  define layer maybe_unused

#  define viewport_index maybe_unused

#  define vertex_id maybe_unused

#  define instance_id maybe_unused

#  define instance_index maybe_unused

#  define base_instance maybe_unused

#  define frag_coord maybe_unused
#  define point_coord maybe_unused
#  define front_facing maybe_unused

#  define bary_coord maybe_unused

#  define subpass_input(index, sampler_type) maybe_unused

#  define frag_color(slot) maybe_unused

#  define frag_depth(mode) maybe_unused

#  define frag_stencil_ref maybe_unused

#  define index(i) maybe_unused

#  define raster_order_group(i) maybe_unused

#  define in maybe_unused
#  define out maybe_unused
#  define subpass_in maybe_unused

#  define legacy_info maybe_unused

#  define sampler(slot) maybe_unused

#  define uniform(slot) maybe_unused

#  define storage(slot, qualifiers) maybe_unused

#  define image(slot, qualifiers, format) maybe_unused

#  define acceleration_structure(slot) maybe_unused
#  define compilation_constant maybe_unused
#  define specialization_constant(default_value) maybe_unused
#  define push_constant maybe_unused

#  define resource_table maybe_unused

#  define condition(cond) maybe_unused

#  define frequency(freq) maybe_unused

#  define capacity(const) maybe_unused

#  define host_shared

#  define node maybe_unused

#  define static_branch likely

#  define unroll likely

#  define unroll_n(N) likely

#  define force_inline maybe_unused
#else

#  if defined(__GNUC__) || defined(__clang__)
#    pragma GCC diagnostic push
#    pragma GCC diagnostic ignored "-Wattributes"
#  elif defined(_MSC_VER)
#    pragma warning(push)
#    pragma warning(disable : 5030)
#    pragma warning(disable : 5222)
#  endif
#endif
"###;

pub const INCLUDES: &[&str] = &[];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "# define compute maybe_unused",
    "# define vertex maybe_unused",
    "# define fragment maybe_unused",
    "# define local_size(...) maybe_unused",
    "# define early_fragment_tests maybe_unused",
    "# define metal_max_total_threads_per_threadgroup(count) maybe_unused",
    "# define clip_control maybe_unused",
    "# define texture_atomic maybe_unused",
    "# define no_fast_math maybe_unused",
    "# define local_invocation_id maybe_unused",
    "# define global_invocation_id maybe_unused",
    "# define local_invocation_index maybe_unused",
    "# define work_group_id maybe_unused",
    "# define num_work_groups maybe_unused",
    "# define attribute(slot) maybe_unused",
    "# define flat maybe_unused",
    "# define smooth maybe_unused",
    "# define no_perspective maybe_unused",
    "# define position maybe_unused",
    "# define point_size maybe_unused",
    "# define clip_distance maybe_unused",
    "# define layer maybe_unused",
    "# define viewport_index maybe_unused",
    "# define vertex_id maybe_unused",
    "# define instance_id maybe_unused",
    "# define instance_index maybe_unused",
    "# define base_instance maybe_unused",
    "# define frag_coord maybe_unused",
    "# define point_coord maybe_unused",
    "# define front_facing maybe_unused",
    "# define bary_coord maybe_unused",
    "# define subpass_input(index, sampler_type) maybe_unused",
    "# define frag_color(slot) maybe_unused",
    "# define frag_depth(mode) maybe_unused",
    "# define frag_stencil_ref maybe_unused",
    "# define index(i) maybe_unused",
    "# define raster_order_group(i) maybe_unused",
    "# define in maybe_unused",
    "# define out maybe_unused",
    "# define subpass_in maybe_unused",
    "# define legacy_info maybe_unused",
    "# define sampler(slot) maybe_unused",
    "# define uniform(slot) maybe_unused",
    "# define storage(slot, qualifiers) maybe_unused",
    "# define image(slot, qualifiers, format) maybe_unused",
    "# define acceleration_structure(slot) maybe_unused",
    "# define compilation_constant maybe_unused",
    "# define specialization_constant(default_value) maybe_unused",
    "# define push_constant maybe_unused",
    "# define resource_table maybe_unused",
    "# define condition(cond) maybe_unused",
    "# define frequency(freq) maybe_unused",
    "# define capacity(const) maybe_unused",
    "# define host_shared",
    "# define node maybe_unused",
    "# define static_branch likely",
    "# define unroll likely",
    "# define unroll_n(N) likely",
    "# define force_inline maybe_unused",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }

pub fn attribute_location(index: u32, stride: u32) -> u32 { index * stride }
pub fn is_flat_interpolation(name: &str) -> bool { name == "flat" }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}
