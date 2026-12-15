//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_sound_compressor.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_sound_compressor.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: panel drawing modelled as a property plan; audio DSP lives outside this file upstream too (apply is null)";

//! Sound compressor modifier: data defaults and panel layout.
//! Upstream has no apply callback here; audio processing is elsewhere.

pub const SEQ_MODIFIER_TYPE_COMPRESSOR: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompressorModifierData {
    pub threshold: f32,
    pub ratio: f32,
    pub knee: f32,
    pub attack: f32,
    pub release: f32,
    pub makeup_gain: f32,
}
impl Default for CompressorModifierData {
    fn default() -> Self {
        Self { threshold: -16.0, ratio: 3.0, knee: 15.0,
               attack: 0.006, release: 0.44, makeup_gain: 0.0 }
    }
}
pub fn compressormodifier_init_data() -> CompressorModifierData {
    CompressorModifierData::default()
}

/// One panel row: property name and whether it uses a slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelProp { pub name: &'static str, pub slider: bool }

pub fn compressormodifier_draw() -> Vec<PanelProp> {
    ["threshold", "ratio", "knee", "attack", "release", "makeup_gain"]
        .iter().map(|name| PanelProp { name, slider: true }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_apply: bool, pub has_panel_register: bool,
}
pub const SEQ_MODIFIER_TYPE_COMPRESSOR_INFO: TypeInfo = TypeInfo {
    idname: "Compressor", name: "Compressor", struct_name: "CompressorModifierData",
    has_init_data: true, has_apply: false, has_panel_register: true,
};
/// Panel registration target type.
pub fn compressormodifier_register() -> u32 { SEQ_MODIFIER_TYPE_COMPRESSOR }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_panel() {
        let d = compressormodifier_init_data();
        assert_eq!(d.threshold, -16.0);
        assert_eq!(d.ratio, 3.0);
        assert_eq!(compressormodifier_draw().len(), 6);
        assert!(compressormodifier_draw().iter().all(|p| p.slider));
    }
}
