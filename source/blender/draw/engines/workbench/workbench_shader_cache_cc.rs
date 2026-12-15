//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_shader_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_shader_cache.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written";

//! Shader-name cache construction: every permutation name is built exactly
//! as upstream concatenates its suffix tables.

pub const GEOMETRIES: [&str; 4] = ["_mesh", "_curves", "_ptcloud", "_gsplat"];
pub const PIPELINES: [&str; 2] = ["_opaque", "_transparent"];
pub const LIGHTINGS: [&str; 3] = ["_flat", "_studio", "_matcap"];
pub const SHADERS: [&str; 2] = ["_material", "_texture"];
pub const CLIP: [&str; 2] = ["_no_clip", "_clip"];
pub const CAVITY: [&str; 2] = ["_no_cavity", "_cavity"];
pub const CURVATURE: [&str; 2] = ["_no_curvature", "_curvature"];
pub const SHADOW: [&str; 2] = ["_no_shadow", "_shadow"];
pub const PASS: [&str; 2] = ["_fail", "_pass"];
pub const MANIFOLD: [&str; 2] = ["_no_manifold", "_manifold"];
pub const CAPS: [&str; 2] = ["_no_caps", "_caps"];
pub const SMOKE: [&str; 2] = ["_object", "_smoke"];
pub const INTERPOLATION: [&str; 3] = ["_linear", "_cubic", "_closest"];
pub const COBA: [&str; 2] = ["_no_coba", "_coba"];
pub const SLICE: [&str; 2] = ["_no_slice", "_slice"];
pub const DEBUG_SHADOW_VOLUME: bool = false;

#[derive(Clone, Debug)]
pub struct ShaderCacheNames {
    /// [geometry][pipeline][lighting][shader][clip] = 4*2*3*2*2 = 96
    pub prepass: Vec<String>,
    /// [lighting][cavity][curvature][shadow] = 24
    pub resolve: Vec<String>,
    /// [pass][manifold][caps] = 8
    pub shadow: Vec<String>,
    /// [smoke][interpolation][coba][slice] = 24
    pub volume: Vec<String>,
}

impl ShaderCacheNames {
    pub fn new() -> Self {
        let mut prepass = Vec::with_capacity(96);
        for g in GEOMETRIES { for p in PIPELINES { for l in LIGHTINGS {
            for s in SHADERS { for c in CLIP {
                prepass.push(format!("workbench_prepass{g}{p}{l}{s}{c}"));
            } }
        } } }
        let mut resolve = Vec::with_capacity(24);
        for l in LIGHTINGS { for ca in CAVITY { for cu in CURVATURE { for s in SHADOW {
            resolve.push(format!("workbench_resolve_opaque{l}{ca}{cu}{s}"));
        } } } }
        let mut shadow = Vec::with_capacity(8);
        for p in PASS { for m in MANIFOLD { for c in CAPS {
            shadow.push(format!("workbench_shadow{p}{m}{c}{}",
                                if DEBUG_SHADOW_VOLUME { "_debug" } else { "" }));
        } } }
        let mut volume = Vec::with_capacity(24);
        for sm in SMOKE { for i in INTERPOLATION { for c in COBA { for sl in SLICE {
            volume.push(format!("workbench_volume{sm}{i}{c}{sl}"));
        } } } }
        Self { prepass, resolve, shadow, volume }
    }
    pub fn prepass_get(&self, g: usize, p: usize, l: usize, s: usize, clip: bool) -> &str {
        &self.prepass[(((g * 2 + p) * 3 + l) * 2 + s) * 2 + clip as usize]
    }
    pub fn resolve_get(&self, l: usize, cavity: bool, curvature: bool, shadow: bool) -> &str {
        &self.resolve[((l * 2 + cavity as usize) * 2 + curvature as usize) * 2 + shadow as usize]
    }
    pub fn shadow_get(&self, depth_pass: bool, manifold: bool, cap: bool) -> &str {
        &self.shadow[(depth_pass as usize * 2 + manifold as usize) * 2 + cap as usize]
    }
    pub fn volume_get(&self, smoke: bool, interpolation: usize, coba: bool, slice: bool) -> &str {
        &self.volume[((smoke as usize * 3 + interpolation) * 2 + coba as usize) * 2 + slice as usize]
    }
}
impl Default for ShaderCacheNames { fn default() -> Self { Self::new() } }

/// Fixed (non-permuted) shader names declared alongside the cache.
pub const FIXED_SHADERS: &[(&str, &str)] = &[
    ("transparent_resolve", "workbench_transparent_resolve"),
    ("merge_depth", "workbench_merge_depth"),
    ("shadow_visibility_dynamic", "workbench_shadow_visibility_compute_dynamic_pass_type"),
    ("shadow_visibility_static", "workbench_shadow_visibility_compute_static_pass_type"),
    ("outline", "workbench_effect_outline"),
    ("dof_prepare", "workbench_effect_dof_prepare"),
    ("dof_downsample", "workbench_effect_dof_downsample"),
    ("dof_blur1", "workbench_effect_dof_blur1"),
    ("dof_blur2", "workbench_effect_dof_blur2"),
    ("dof_resolve", "workbench_effect_dof_resolve"),
    ("taa_accumulation", "workbench_taa"),
    ("smaa_edge_detect", "workbench_smaa_stage_0"),
    ("smaa_aa_weight", "workbench_smaa_stage_1"),
    ("smaa_resolve", "workbench_smaa_stage_2"),
    ("overlay_depth", "workbench_overlay_depth"),
    ("shadow_raytrace", "workbench_shadow_rt_raytrace"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names() {
        let c = ShaderCacheNames::new();
        assert_eq!((c.prepass.len(), c.resolve.len(), c.shadow.len(), c.volume.len()), (96, 24, 8, 24));
        assert_eq!(c.prepass_get(0, 0, 1, 0, false), "workbench_prepass_mesh_opaque_studio_material_no_clip");
        assert_eq!(c.resolve_get(2, true, false, true), "workbench_resolve_opaque_matcap_cavity_no_curvature_shadow");
        assert_eq!(c.shadow_get(true, true, true), "workbench_shadow_pass_manifold_caps");
        assert_eq!(c.volume_get(true, 1, true, false), "workbench_volume_smoke_cubic_coba_no_slice");
    }
}
