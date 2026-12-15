//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_sound_pitch.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_sound_pitch.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: panel drawing modelled as a property plan; audio DSP lives outside this file upstream too (apply is null)";

//! Sound pitch modifier: data defaults and mode-dependent panel layout.

pub const SEQ_MODIFIER_TYPE_PITCH: u32 = 10;
pub const PITCH_MODE_SEMITONES: u32 = 0;
pub const PITCH_MODE_RATIO: u32 = 1;
pub const PITCH_QUALITY_HIGH: u32 = 0;
pub const PITCH_QUALITY_FAST: u32 = 1;
pub const PITCH_QUALITY_CONSISTENT: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitchModifierData {
    pub mode: u32,
    pub semitones: i32,
    pub cents: i32,
    pub ratio: f32,
    pub preserve_formant: bool,
    pub quality: u32,
}
impl Default for PitchModifierData {
    fn default() -> Self {
        Self { mode: PITCH_MODE_SEMITONES, semitones: 0, cents: 0,
               ratio: 1.0, preserve_formant: false, quality: PITCH_QUALITY_HIGH }
    }
}
impl PitchModifierData {
    /// Effective pitch ratio: direct in ratio mode, else from semitones+cents.
    pub fn effective_ratio(&self) -> f32 {
        if self.mode == PITCH_MODE_RATIO {
            self.ratio
        } else {
            let semis = self.semitones as f32 + self.cents as f32 / 100.0;
            2.0f32.powf(semis / 12.0)
        }
    }
}
pub fn pitchmodifier_init_data() -> PitchModifierData { PitchModifierData::default() }

/// Panel rows depend on the mode, as upstream.
pub fn pitchmodifier_draw(mode: u32) -> Vec<&'static str> {
    let mut rows = vec!["mode"];
    if mode == PITCH_MODE_SEMITONES {
        rows.extend(["semitones", "cents"]);
    } else if mode == PITCH_MODE_RATIO {
        rows.push("ratio");
    }
    rows.extend(["preserve_formant", "quality"]);
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_apply: bool, pub has_panel_register: bool,
}
pub const SEQ_MODIFIER_TYPE_PITCH_INFO: TypeInfo = TypeInfo {
    idname: "Pitch", name: "Pitch", struct_name: "PitchModifierData",
    has_init_data: true, has_apply: false, has_panel_register: true,
};
pub fn pitchmodifier_register() -> u32 { SEQ_MODIFIER_TYPE_PITCH }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratio_from_semitones() {
        let mut d = pitchmodifier_init_data();
        d.semitones = 12;
        assert!((d.effective_ratio() - 2.0).abs() < 1e-6);
        assert_eq!(pitchmodifier_draw(PITCH_MODE_RATIO),
                   ["mode", "ratio", "preserve_formant", "quality"]);
    }
}
