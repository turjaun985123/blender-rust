//! Storm Hydra render engine definition: identity/flags as data, the
//! render-settings dictionary construction and render-pass registration
//! logic over plain stand-ins.
//! SPDX-License-Identifier: Apache-2.0
pub const ORIGINAL_PATH: &str = "scripts/addons_core/hydra_storm/engine.py";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: bpy HydraRenderEngine subclassing/registration and scene access are caller responsibilities";

pub const BL_IDNAME: &str = "HYDRA_STORM";
pub const BL_LABEL: &str = "Hydra Storm";
pub const BL_INFO_TEXT: &str = "USD's high performance rasterizing renderer";
pub const BL_USE_PREVIEW: bool = true;
pub const BL_USE_GPU_CONTEXT: bool = true;
pub const BL_USE_MATERIALX: bool = true;
pub const BL_DELEGATE_ID: &str = "HdStormRendererPlugin";
pub const REGISTER_CLASSES: &[&str] = &["StormHydraRenderEngine"];

/// Stand-in for one `RenderProperties` group (viewport or final).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettingsInput {
    pub use_tiny_prim_culling: bool,
    pub max_lights: i32,
    pub volume_raymarching_step_size: f64,
    pub volume_raymarching_step_size_lighting: f64,
    pub volume_max_texture_memory_per_field: f64,
}
impl Default for RenderSettingsInput {
    fn default() -> Self {
        Self { use_tiny_prim_culling: false, max_lights: 16,
               volume_raymarching_step_size: 1.0,
               volume_raymarching_step_size_lighting: 10.0,
               volume_max_texture_memory_per_field: 128.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EngineType { Viewport, Final }
impl EngineType {
    pub fn from_str(s: &str) -> Self {
        if s == "VIEWPORT" { EngineType::Viewport } else { EngineType::Final }
    }
}

/// One entry of the settings dictionary handed to the Hydra delegate;
/// values keep their distinct types instead of being stringified.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue { Bool(bool), Int(i32), Float(f64), Text(&'static str) }

/// `get_render_settings`: viewport reads the viewport property group, any
/// other engine type reads the final group; non-viewport additionally
/// maps the Combined/Depth AOV tokens.
pub fn get_render_settings(
    engine_type: EngineType,
    viewport: &RenderSettingsInput,
    final_: &RenderSettingsInput,
) -> Vec<(&'static str, SettingValue)> {
    let s = if engine_type == EngineType::Viewport { viewport } else { final_ };
    let mut result = vec![
        ("enableTinyPrimCulling", SettingValue::Bool(s.use_tiny_prim_culling)),
        ("maxLights", SettingValue::Int(s.max_lights)),
        ("volumeRaymarchingStepSize", SettingValue::Float(s.volume_raymarching_step_size)),
        ("volumeRaymarchingStepSizeLighting", SettingValue::Float(s.volume_raymarching_step_size_lighting)),
        ("volumeMaxTextureMemoryPerField", SettingValue::Float(s.volume_max_texture_memory_per_field)),
    ];
    if engine_type != EngineType::Viewport {
        result.push(("aovToken:Combined", SettingValue::Text("color")));
        result.push(("aovToken:Depth", SettingValue::Text("depth")));
    }
    result
}

/// One `register_pass(scene, render_layer, name, channels, chan_id, type)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderPass {
    pub name: &'static str, pub channels: u32,
    pub channel_id: &'static str, pub pass_type: &'static str,
}

/// `update_render_passes` over the view-layer pass toggles.
pub fn update_render_passes(use_pass_combined: bool, use_pass_z: bool) -> Vec<RenderPass> {
    let mut passes = Vec::new();
    if use_pass_combined {
        passes.push(RenderPass { name: "Combined", channels: 4, channel_id: "RGBA", pass_type: "COLOR" });
    }
    if use_pass_z {
        passes.push(RenderPass { name: "Depth", channels: 1, channel_id: "Z", pass_type: "VALUE" });
    }
    passes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_has_no_aov_tokens_final_does() {
        let vp = RenderSettingsInput { max_lights: 4, ..Default::default() };
        let fin = RenderSettingsInput { max_lights: 9, ..Default::default() };
        let v = get_render_settings(EngineType::Viewport, &vp, &fin);
        assert_eq!(v.len(), 5);
        assert_eq!(v[1].1, SettingValue::Int(4));
        let f = get_render_settings(EngineType::Final, &vp, &fin);
        assert_eq!(f.len(), 7);
        assert_eq!(f[1].1, SettingValue::Int(9));
        assert_eq!(f[5], ("aovToken:Combined", SettingValue::Text("color")));
    }
    #[test]
    fn passes_follow_toggles() {
        assert_eq!(update_render_passes(true, true).len(), 2);
        assert_eq!(update_render_passes(false, true)[0].name, "Depth");
        assert!(update_render_passes(false, false).is_empty());
    }
}
