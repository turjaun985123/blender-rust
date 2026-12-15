//! Rust conversion of upstream Blender file `scripts/presets/eevee/raytracing/Default.py`.
//!
//! Preset data extracted in full (17 assignments, aliases resolved to dotted bpy paths) with apply/lookup logic over a stand-in property store; no bpy runtime is invoked.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/presets/eevee/raytracing/Default.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// A preset assignment value (stand-in for a bpy RNA property value).
#[derive(Debug, Clone, PartialEq)]
pub enum PresetValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(&'static str),
}

impl PresetValue {
    /// Render the value the way it would appear in a preset script.
    pub fn render(&self) -> String {
        match self {
            PresetValue::Bool(v) => v.to_string(),
            PresetValue::Int(v) => v.to_string(),
            PresetValue::Float(v) => v.to_string(),
            PresetValue::Text(v) => (*v).to_string(),
        }
    }
    /// Numeric view of the value, when it has one.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PresetValue::Int(v) => Some(*v as f64),
            PresetValue::Float(v) => Some(*v),
            PresetValue::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            PresetValue::Text(_) => None,
        }
    }
}

/// One assignment from the preset: dotted target path and its value.
/// `condition` is empty for unconditional assignments; conditional
/// branches (e.g. NTSC vs PAL) carry their branch label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresetAssignment {
    pub target: &'static str,
    pub value: PresetValue,
    pub condition: &'static str,
}

/// Every assignment in the preset, in source order.
pub const ASSIGNMENTS: &[PresetAssignment] = &[
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_method", value: PresetValue::Text("SCREEN"), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.resolution_scale", value: PresetValue::Text("2"), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.trace_max_roughness", value: PresetValue::Float(0.5), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.screen_trace_quality", value: PresetValue::Float(0.25), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.screen_trace_thickness", value: PresetValue::Float(0.20000000298023224), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.use_denoise", value: PresetValue::Bool(true), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.denoise_spatial", value: PresetValue::Bool(true), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.denoise_temporal", value: PresetValue::Bool(true), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.ray_tracing_options.denoise_bilateral", value: PresetValue::Bool(true), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_method", value: PresetValue::Text("GLOBAL_ILLUMINATION"), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_resolution", value: PresetValue::Text("2"), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_ray_count", value: PresetValue::Int(2), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_step_count", value: PresetValue::Int(8), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_quality", value: PresetValue::Float(0.25), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_distance", value: PresetValue::Float(0.0), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_thickness_near", value: PresetValue::Float(0.1), condition: "" },
    PresetAssignment { target: "bpy.context.scene.eevee.fast_gi_bias", value: PresetValue::Float(0.05000000074505806), condition: "" },
];

/// Look up the (first) assignment for a dotted target path.
pub fn get(target: &str) -> Option<&'static PresetAssignment> {
    ASSIGNMENTS.iter().find(|a| a.target == target)
}

/// All assignments whose target starts with `prefix`.
pub fn assignments_under(prefix: &str) -> Vec<&'static PresetAssignment> {
    ASSIGNMENTS.iter().filter(|a| a.target.starts_with(prefix)).collect()
}

/// Apply the preset to a stand-in property store keyed by dotted path.
/// Conditional assignments are applied only when `condition` matches
/// their branch label (pass "" to apply unconditional ones only).
/// Returns the number of assignments applied.
pub fn apply_to(store: &mut HashMap<String, PresetValue>, condition: &str) -> usize {
    let mut applied = 0;
    for assignment in ASSIGNMENTS {
        if assignment.condition.is_empty() || assignment.condition == condition {
            store.insert(assignment.target.to_string(), assignment.value.clone());
            applied += 1;
        }
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_applies_to_stand_in_store() {
        let mut store = HashMap::new();
        let applied = apply_to(&mut store, "");
        assert_eq!(applied, ASSIGNMENTS.iter().filter(|a| a.condition.is_empty()).count());
        for assignment in ASSIGNMENTS.iter().filter(|a| a.condition.is_empty()) {
            assert_eq!(store.get(assignment.target), Some(&assignment.value));
        }
    }

    #[test]
    fn lookup_round_trips_first_assignment() {
        if let Some(first) = ASSIGNMENTS.first() {
            assert_eq!(get(first.target), Some(first));
        }
        assert!(get("no.such.target").is_none());
    }
}
