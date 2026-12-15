//! Cycles preset operators (integrator / sampling / viewport
//! sampling / performance). bpy `AddPresetBase` is a stand-in; the
//! preset tables are extracted in full.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/presets.py";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: bpy AddPresetBase/Operator registration is a stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetOperator {
    pub class_name: &'static str,
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub preset_menu: &'static str,
    pub preset_defines: &'static [&'static str],
    pub preset_values: &'static [&'static str],
    pub preset_subdir: &'static str,
}

pub const ADD_PRESET_INTEGRATOR: PresetOperator = PresetOperator {
    class_name: "AddPresetIntegrator", doc: "Add an Integrator Preset",
    bl_idname: "render.cycles_integrator_preset_add",
    bl_label: "Add Integrator Preset",
    preset_menu: "CYCLES_PT_integrator_presets",
    preset_defines: &["cycles = bpy.context.scene.cycles"],
    preset_values: &[
        "cycles.max_bounces", "cycles.diffuse_bounces",
        "cycles.glossy_bounces", "cycles.transmission_bounces",
        "cycles.volume_bounces", "cycles.transparent_max_bounces",
        "cycles.caustics_reflective", "cycles.caustics_refractive",
        "cycles.blur_glossy", "cycles.use_fast_gi", "cycles.ao_bounces",
        "cycles.ao_bounces_render",
    ],
    preset_subdir: "cycles/integrator",
};

pub const ADD_PRESET_SAMPLING: PresetOperator = PresetOperator {
    class_name: "AddPresetSampling", doc: "Add a Sampling Preset",
    bl_idname: "render.cycles_sampling_preset_add",
    bl_label: "Add Sampling Preset",
    preset_menu: "CYCLES_PT_sampling_presets",
    preset_defines: &["cycles = bpy.context.scene.cycles"],
    preset_values: &[
        "cycles.use_adaptive_sampling", "cycles.samples",
        "cycles.adaptive_threshold", "cycles.adaptive_min_samples",
        "cycles.time_limit", "cycles.use_denoising", "cycles.denoiser",
        "cycles.denoising_input_passes", "cycles.denoising_prefilter",
        "cycles.denoising_quality",
    ],
    preset_subdir: "cycles/sampling",
};

pub const ADD_PRESET_VIEWPORT_SAMPLING: PresetOperator = PresetOperator {
    class_name: "AddPresetViewportSampling",
    doc: "Add a Viewport Sampling Preset",
    bl_idname: "render.cycles_viewport_sampling_preset_add",
    bl_label: "Add Viewport Sampling Preset",
    preset_menu: "CYCLES_PT_viewport_sampling_presets",
    preset_defines: &["cycles = bpy.context.scene.cycles"],
    preset_values: &[
        "cycles.use_preview_adaptive_sampling", "cycles.preview_samples",
        "cycles.preview_adaptive_threshold",
        "cycles.preview_adaptive_min_samples",
        "cycles.use_preview_denoising", "cycles.preview_denoiser",
        "cycles.preview_denoising_input_passes",
        "cycles.preview_denoising_prefilter",
        "cycles.preview_denoising_quality",
        "cycles.preview_denoising_start_sample",
    ],
    preset_subdir: "cycles/viewport_sampling",
};

pub const ADD_PRESET_PERFORMANCE: PresetOperator = PresetOperator {
    class_name: "AddPresetPerformance", doc: "Add an Performance Preset",
    bl_idname: "render.cycles_performance_preset_add",
    bl_label: "Add Performance Preset",
    preset_menu: "CYCLES_PT_performance_presets",
    preset_defines: &[
        "render = bpy.context.scene.render",
        "cycles = bpy.context.scene.cycles",
    ],
    preset_values: &[
        "render.threads_mode", "render.use_persistent_data",
        "cycles.debug_use_spatial_splits", "cycles.debug_use_compact_bvh",
        "cycles.debug_use_hair_bvh", "cycles.debug_bvh_time_steps",
        "cycles.tile_size",
    ],
    preset_subdir: "cycles/performance",
};

pub const CLASSES: &[PresetOperator] = &[
    ADD_PRESET_INTEGRATOR, ADD_PRESET_SAMPLING,
    ADD_PRESET_VIEWPORT_SAMPLING, ADD_PRESET_PERFORMANCE,
];

pub fn register() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.class_name).collect()
}
pub fn unregister(registered: &mut Vec<&'static str>) {
    registered.retain(|name| !CLASSES.iter().any(|c| c.class_name == *name));
}

/// Render the preset file body `AddPresetBase` would write: the
/// defines, then one assignment per value read from `values`
/// (dotted path -> Python literal text).
pub fn preset_file_body(operator: &PresetOperator,
                        values: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::from("import bpy\n\n");
    for define in operator.preset_defines {
        out.push_str(define); out.push('\n');
    }
    out.push('\n');
    for value in operator.preset_values {
        if let Some(literal) = values(value) {
            out.push_str(&format!("{value} = {literal}\n"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preset_tables() {
        assert_eq!(CLASSES.len(), 4);
        assert_eq!(ADD_PRESET_INTEGRATOR.preset_values.len(), 12);
        assert_eq!(ADD_PRESET_SAMPLING.preset_values.len(), 10);
        assert_eq!(ADD_PRESET_VIEWPORT_SAMPLING.preset_values.len(), 10);
        assert_eq!(ADD_PRESET_PERFORMANCE.preset_values.len(), 7);
        let mut registered = register();
        unregister(&mut registered);
        assert!(registered.is_empty());
    }
    #[test]
    fn preset_body() {
        let body = preset_file_body(&ADD_PRESET_PERFORMANCE,
            &|path| (path == "cycles.tile_size").then(|| "2048".to_string()));
        assert!(body.contains("cycles = bpy.context.scene.cycles"));
        assert!(body.contains("cycles.tile_size = 2048"));
    }
}
