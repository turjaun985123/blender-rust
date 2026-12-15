//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_modifier.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: panel registration, blend I/O and compositor node interface are state records.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_modifier.hh";
pub const ORIGINAL_LINES: u32 = 124;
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

pub const MODIFIER_NONE: u32 = 0;
pub const MODIFIER_COLOR_BALANCE: u32 = 1;
pub const MODIFIER_CURVES: u32 = 2;
pub const MODIFIER_HUE_CORRECT: u32 = 3;
pub const MODIFIER_BRIGHT_CONTRAST: u32 = 4;
pub const MODIFIER_MASK: u32 = 5;
pub const MODIFIER_WHITE_BALANCE: u32 = 6;
pub const MODIFIER_TONEMAP: u32 = 7;
pub const MODIFIER_SOUND_EQUALIZER: u32 = 8;
pub const MODIFIER_COMPOSITOR: u32 = 9;
pub const MODIFIER_PITCH: u32 = 10;
pub const MODIFIER_ECHO: u32 = 11;
pub const MODIFIER_COMPRESSOR: u32 = 12;
pub const NUM_STRIP_MODIFIER_TYPES: u32 = 13;
pub const STRIP_MODIFIER_FLAG_NONE: u32 = 0;
pub const STRIP_MODIFIER_FLAG_MUTE: u32 = 1 << 0;
pub const STRIP_MODIFIER_FLAG_EXPANDED: u32 = 1 << 1;
pub const STRIP_MODIFIER_FLAG_ACTIVE: u32 = 1 << 2;
pub const STRIP_MODIFIER_FLAG_SHOW_PREVIEW: u32 = 1 << 3;
pub const STRIP_MODIFIER_TYPE_PANEL_PREFIX: &str = "STRIPMOD_PT_";
pub const MAX_NAME: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct StripModifierTypeInfo {
    pub idname: String,
    pub name: String,
    pub struct_name: String,
    pub struct_size: i32,
    pub is_sound: bool,
}
pub fn modifier_type_info_get(mod_type: u32) -> Option<StripModifierTypeInfo> {
    let (idname, name, struct_name, size, sound) = match mod_type {
        MODIFIER_NONE => ("None", "None", "StripModifierData", 0, false),
        MODIFIER_COLOR_BALANCE => ("ColorBalance", "Color Balance", "ColorBalanceModifierData", 0, false),
        MODIFIER_CURVES => ("Curves", "Curves", "CurvesModifierData", 0, false),
        MODIFIER_HUE_CORRECT => ("HueCorrect", "Hue Correct", "HueCorrectModifierData", 0, false),
        MODIFIER_BRIGHT_CONTRAST => ("BrightContrast", "Brightness/Contrast", "BrightContrastModifierData", 0, false),
        MODIFIER_MASK => ("Mask", "Mask", "MaskModifierData", 0, false),
        MODIFIER_WHITE_BALANCE => ("WhiteBalance", "White Balance", "WhiteBalanceModifierData", 0, false),
        MODIFIER_TONEMAP => ("Tonemap", "Tonemap", "TonemapModifierData", 0, false),
        MODIFIER_SOUND_EQUALIZER => ("SoundEqualizer", "Sound Equalizer", "SoundEqualizerModifierData", 0, true),
        MODIFIER_COMPOSITOR => ("Compositor", "Compositor", "SequencerCompositorModifierData", 0, false),
        MODIFIER_PITCH => ("Pitch", "Pitch", "PitchModifierData", 0, true),
        MODIFIER_ECHO => ("Echo", "Echo", "EchoModifierData", 0, true),
        MODIFIER_COMPRESSOR => ("Compressor", "Compressor", "CompressorModifierData", 0, true),
        _ => return None,
    };
    Some(StripModifierTypeInfo { idname: idname.into(), name: name.into(),
                                 struct_name: struct_name.into(), struct_size: size,
                                 is_sound: sound })
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripModifierDataRuntime {
    pub last_sound_in: Option<u64>,
    pub last_sound_out: Option<u64>,
    pub params_hash: u64,
    pub flag: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct StripModifierData {
    pub name: String,
    pub mod_type: u32,
    pub flag: u32,
    pub persistent_uid: u64,
    pub runtime: StripModifierDataRuntime,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModifierList { pub modifiers: Vec<StripModifierData> }
pub fn modifiers_init() -> Vec<StripModifierTypeInfo> {
    (0..NUM_STRIP_MODIFIER_TYPES).filter_map(modifier_type_info_get).collect()
}
pub fn modifier_unique_name(list: &ModifierList, wanted: &str) -> String {
    if !list.modifiers.iter().any(|m| m.name == wanted) { return wanted.to_string(); }
    for i in 1.. {
        let candidate = format!("{wanted}.{i:03}");
        if !list.modifiers.iter().any(|m| m.name == candidate) { return candidate; }
    }
    unreachable!()
}
pub fn modifier_new(list: &mut ModifierList, name: &str, mod_type: u32)
    -> Option<usize> {
    let info = modifier_type_info_get(mod_type)?;
    let base = if name.is_empty() { info.name.as_str() } else { name };
    let unique = modifier_unique_name(list, base);
    list.modifiers.push(StripModifierData { name: unique, mod_type,
        flag: STRIP_MODIFIER_FLAG_EXPANDED, persistent_uid: 0,
        runtime: StripModifierDataRuntime::default() });
    Some(list.modifiers.len() - 1)
}
pub fn modifier_remove(list: &mut ModifierList, index: usize) -> bool {
    if index < list.modifiers.len() { list.modifiers.remove(index); true } else { false }
}
pub fn modifier_clear(list: &mut ModifierList) { list.modifiers.clear(); }
pub fn modifier_find_by_name<'a>(list: &'a ModifierList, name: &str)
    -> Option<&'a StripModifierData> {
    list.modifiers.iter().find(|m| m.name == name)
}
pub fn modifier_copy(dst: &mut ModifierList, src: &StripModifierData) -> usize {
    let mut copy = src.clone();
    copy.name = modifier_unique_name(dst, &src.name);
    dst.modifiers.push(copy);
    dst.modifiers.len() - 1
}
pub fn modifier_list_copy(dst: &mut ModifierList, src: &ModifierList) {
    for m in &src.modifiers { modifier_copy(dst, m); }
}
pub fn strip_supports_modifiers(strip: &Strip) -> bool {
    !matches!(strip.strip_type, STRIP_TYPE_META)
}
pub fn modifier_persistent_uid_init(strip_id: u64, smd: &mut StripModifierData, counter: u64) {
    if smd.persistent_uid == 0 { smd.persistent_uid = (strip_id << 32) | counter; }
}
pub fn modifier_move_to_index(list: &mut ModifierList, index: usize, new_index: usize) -> bool {
    if index >= list.modifiers.len() || new_index >= list.modifiers.len() { return false; }
    let item = list.modifiers.remove(index);
    list.modifiers.insert(new_index, item);
    true
}
pub fn modifier_get_active(list: &ModifierList) -> Option<usize> {
    list.modifiers.iter().position(|m| m.flag & STRIP_MODIFIER_FLAG_ACTIVE != 0)
}
pub fn modifier_set_active(list: &mut ModifierList, index: Option<usize>) {
    for (i, m) in list.modifiers.iter_mut().enumerate() {
        if Some(i) == index { m.flag |= STRIP_MODIFIER_FLAG_ACTIVE; }
        else { m.flag &= !STRIP_MODIFIER_FLAG_ACTIVE; }
    }
}
pub fn modifier_type_panel_id(mod_type: u32) -> String {
    let idname = modifier_type_info_get(mod_type).map(|i| i.idname).unwrap_or_default();
    format!("{STRIP_MODIFIER_TYPE_PANEL_PREFIX}{idname}")
}
/// IDs referenced by modifiers (mask/compositor) as state ids.
pub fn foreach_strip_modifier_id(list: &ModifierList, referenced: &[Option<u64>]) -> Vec<u64> {
    list.modifiers.iter().zip(referenced).filter_map(|(_, id)| *id).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_ops() {
        let mut list = ModifierList::default();
        modifier_new(&mut list, "", MODIFIER_CURVES).unwrap();
        modifier_new(&mut list, "Curves", MODIFIER_CURVES).unwrap();
        assert_eq!(list.modifiers[1].name, "Curves.001");
        modifier_set_active(&mut list, Some(1));
        assert_eq!(modifier_get_active(&list), Some(1));
        assert!(modifier_move_to_index(&mut list, 1, 0));
        assert_eq!(modifier_type_panel_id(MODIFIER_MASK), "STRIPMOD_PT_Mask");
    }
}
