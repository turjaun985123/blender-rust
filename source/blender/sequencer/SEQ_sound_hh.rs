//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_sound.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: Audaspace sound graph recreation modelled as parameter-hash state.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_sound.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial";

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: u32 = 15;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_TRANSFORM_LEGACY: u32 = 27;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;

/// Stand-in for DNA `Strip` (identity by `id`, inputs by id).
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub start: f32,
    pub length: f32,
    pub start_offset: f32,
    pub end_offset: f32,
    pub anim_start_offset: f32,
    pub input1: Option<u64>,
    pub input2: Option<u64>,
    pub selected: bool,
    pub muted: bool,
    pub locked: bool,
    pub seqbase: Vec<Strip>,
}
impl Strip {
    pub fn new(id: u64, name: &str, strip_type: u32, start: f32, channel: i32, length: f32) -> Self {
        Self { id, name: name.to_string(), strip_type, channel, start, length,
               start_offset: 0.0, end_offset: 0.0, anim_start_offset: 0.0,
               input1: None, input2: None, selected: false, muted: false,
               locked: false, seqbase: Vec::new() }
    }
    pub fn end(&self) -> f32 { self.start + self.length }
    pub fn content_start(&self) -> f32 { self.start + self.start_offset }
    pub fn content_end(&self) -> f32 { self.end() - self.end_offset }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.content_start() && frame < self.content_end()
    }
    pub fn is_effect(&self) -> bool {
        matches!(self.strip_type, 8..=16 | 25..=31 | 40..=42)
    }
    pub fn has_path(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE
                 | STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD)
    }
}
pub type SeqBase = Vec<Strip>;

pub const MODIFIER_SOUND_EQUALIZER: u32 = 8;
pub const MODIFIER_PITCH: u32 = 10;
pub const MODIFIER_ECHO: u32 = 11;
pub const MODIFIER_COMPRESSOR: u32 = 12;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundStrip {
    pub strip_id: u64,
    pub start: f32,
    pub length: f32,
    pub volume: f32,
    pub pitch: f32,
    pub sound_length_frames: f32,
    pub bounds: [i32; 2],
}
pub fn sound_bounds_get(strip: &SoundStrip) -> [i32; 2] {
    [strip.start.floor() as i32, (strip.start + strip.length).ceil() as i32]
}
pub fn sound_update_bounds(strip: &mut SoundStrip) {
    strip.bounds = sound_bounds_get(strip);
}
pub fn sound_update_bounds_all(strips: &mut [SoundStrip]) {
    for s in strips { sound_update_bounds(s); }
}
pub fn sound_update_length(strips: &mut [SoundStrip]) {
    for s in strips {
        if s.sound_length_frames > 0.0 {
            s.length = s.length.min(s.sound_length_frames);
        }
        sound_update_bounds(s);
    }
}
pub fn sound_pitch_get(strip: &SoundStrip, scene_fps: f32, sound_fps: f32) -> f32 {
    if sound_fps <= 0.0 { return strip.pitch; }
    strip.pitch * scene_fps / sound_fps
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqCurveMappingData {
    pub min_x: f32,
    pub max_x: f32,
    pub gain: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundEqualizerModifierData {
    pub graphs: Vec<EqCurveMappingData>,
}
pub fn sound_equalizer_add(semd: &mut SoundEqualizerModifierData, min_x: f32, max_x: f32)
    -> usize {
    semd.graphs.push(EqCurveMappingData { min_x, max_x, gain: 1.0 });
    semd.graphs.len() - 1
}
pub fn sound_equalizermodifier_add_graph(semd: &mut SoundEqualizerModifierData,
                                         min_freq: f32, max_freq: f32) -> usize {
    sound_equalizer_add(semd, min_freq, max_freq)
}
pub fn sound_equalizermodifier_set_graphs(semd: &mut SoundEqualizerModifierData, number: usize) {
    semd.graphs.resize(number, EqCurveMappingData { min_x: 20.0, max_x: 20000.0, gain: 1.0 });
}
pub fn sound_equalizermodifier_init_data(semd: &mut SoundEqualizerModifierData) {
    if semd.graphs.is_empty() { sound_equalizermodifier_set_graphs(semd, 1); }
}
pub fn sound_equalizermodifier_free(semd: &mut SoundEqualizerModifierData) {
    semd.graphs.clear();
}
pub fn sound_equalizermodifier_copy_data(target: &mut SoundEqualizerModifierData,
                                         src: &SoundEqualizerModifierData) {
    *target = src.clone();
}
/// Recreator state: needs_update when the parameter hash changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundModifierState {
    pub mod_type: u32,
    pub params_hash: u64,
    pub sound_id: Option<u64>,
}
pub fn sound_modifier_recreator(state: &mut SoundModifierState, new_hash: u64) -> bool {
    let needs_update = state.params_hash != new_hash || state.sound_id.is_none();
    if needs_update {
        state.params_hash = new_hash;
        state.sound_id = Some(new_hash | 1);
    }
    needs_update
}
pub fn pitchmodifier_recreator(state: &mut SoundModifierState, pitch_bits: u32) -> bool {
    sound_modifier_recreator(state, pitch_bits as u64)
}
pub fn echomodifier_recreator(state: &mut SoundModifierState, delay_bits: u32) -> bool {
    sound_modifier_recreator(state, (delay_bits as u64) << 1)
}
pub fn compressormodifier_recreator(state: &mut SoundModifierState, threshold_bits: u32)
    -> bool {
    sound_modifier_recreator(state, (threshold_bits as u64) << 2)
}
pub fn sound_equalizermodifier_recreator(state: &mut SoundModifierState,
                                         semd: &SoundEqualizerModifierData) -> bool {
    let hash = semd.graphs.iter().fold(0u64, |acc, g| {
        acc ^ (g.min_x.to_bits() as u64) ^ ((g.max_x.to_bits() as u64) << 17)
            ^ ((g.gain.to_bits() as u64) << 33)
    });
    sound_modifier_recreator(state, hash)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundModifierWorkerInfo { pub mod_type: u32, pub name: &'static str }
pub fn sound_modifier_worker_info_get(mod_type: u32) -> Option<SoundModifierWorkerInfo> {
    let name = match mod_type {
        MODIFIER_SOUND_EQUALIZER => "SoundEqualizer",
        MODIFIER_PITCH => "Pitch",
        MODIFIER_ECHO => "Echo",
        MODIFIER_COMPRESSOR => "Compressor",
        _ => return None,
    };
    Some(SoundModifierWorkerInfo { mod_type, name })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_recreator() {
        let mut s = SoundStrip { start: 10.2, length: 20.5, pitch: 1.0, ..Default::default() };
        sound_update_bounds(&mut s);
        assert_eq!(s.bounds, [10, 31]);
        let mut state = SoundModifierState::default();
        assert!(pitchmodifier_recreator(&mut state, 1065353216));
        assert!(!pitchmodifier_recreator(&mut state, 1065353216));
    }
}
