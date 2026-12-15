//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_sound_equalizer.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_sound_equalizer.cc";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: panel drawing modelled as a layout plan; curve-mapping blend IO modelled as record lists (init/free/copy live in sound.cc upstream)";

//! Sound equalizer modifier: per-band curve graphics, panel, blend IO plan.
//! Init/free/copy callbacks are defined in sound.cc upstream, not here.

pub const SEQ_MODIFIER_TYPE_SOUND_EQUALIZER: u32 = 8;

/// One EQ band: a curve mapping over [clip_min_x, clip_max_x] Hz.
#[derive(Clone, Debug, PartialEq)]
pub struct EqCurveMappingData {
    pub clip_min_x: f32,
    pub clip_max_x: f32,
    /// Curve control points (x in Hz range, y in dB-ish gain).
    pub points: Vec<(f32, f32)>,
}
impl EqCurveMappingData {
    pub fn label_min(&self) -> String { format!("{:.2}", self.clip_min_x) }
    pub fn label_max(&self) -> String { format!("{:.2}", self.clip_max_x) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundEqualizerModifierData {
    pub graphics: Vec<EqCurveMappingData>,
}

/// Panel plan: one column per band with Hz labels, curve, and "dB" footer.
#[derive(Clone, Debug, PartialEq)]
pub struct BandPanel {
    pub min_label: String,
    pub unit_label: &'static str,
    pub max_label: String,
    pub curve_property: &'static str,
    pub footer_label: &'static str,
}
pub fn sound_equalizermodifier_draw(data: &SoundEqualizerModifierData) -> Vec<BandPanel> {
    data.graphics.iter().map(|band| BandPanel {
        min_label: band.label_min(),
        unit_label: "Hz",
        max_label: band.label_max(),
        curve_property: "curve_mapping",
        footer_label: "dB",
    }).collect()
}
pub fn sound_equalizermodifier_register() -> u32 { SEQ_MODIFIER_TYPE_SOUND_EQUALIZER }

/// Blend write plan: each band struct followed by its curve mapping.
pub fn sound_equalizermodifier_write(data: &SoundEqualizerModifierData) -> Vec<&'static str> {
    let mut plan = Vec::new();
    for _ in &data.graphics {
        plan.push("EQCurveMappingData");
        plan.push("CurveMapping");
    }
    plan
}
/// Blend read: rebuild bands from the written record sequence.
pub fn sound_equalizermodifier_read(
    records: &[&str], bands: Vec<EqCurveMappingData>,
) -> SoundEqualizerModifierData {
    debug_assert_eq!(records.len(), bands.len() * 2);
    SoundEqualizerModifierData { graphics: bands }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_free_data: bool, pub has_copy_data: bool,
    pub has_apply: bool, pub has_panel_register: bool,
    pub has_blend_write: bool, pub has_blend_read: bool,
}
pub const SEQ_MODIFIER_TYPE_SOUND_EQUALIZER_INFO: TypeInfo = TypeInfo {
    idname: "SoundEqualizer", name: "Equalizer",
    struct_name: "SoundEqualizerModifierData",
    has_init_data: true, has_free_data: true, has_copy_data: true,
    has_apply: false, has_panel_register: true,
    has_blend_write: true, has_blend_read: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_and_io_plan() {
        let data = SoundEqualizerModifierData { graphics: vec![
            EqCurveMappingData { clip_min_x: 20.0, clip_max_x: 200.0, points: vec![] },
            EqCurveMappingData { clip_min_x: 200.0, clip_max_x: 2000.0, points: vec![] },
        ]};
        let panels = sound_equalizermodifier_draw(&data);
        assert_eq!(panels[0].min_label, "20.00");
        assert_eq!(panels[1].footer_label, "dB");
        assert_eq!(sound_equalizermodifier_write(&data).len(), 4);
    }
}
