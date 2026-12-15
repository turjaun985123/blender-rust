//! Port of `source/blender/makesrna/intern/rna_sound.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_sound.cc";
pub const ORIGINAL_LINES: usize = 131;
pub const STATUS: &str = "written-partial: sequencer media-presence invalidation and depsgraph audio/strips tagging recorded as events";

/// One RNA enum entry: value, identifier, icon name, label, description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
    FloatArray,
    IntArray,
}

/// RNA struct definition as registered by the upstream `rna_def_*` code.
/// Owners written as `<helper>` are property groups a helper registers on
/// several structs; see the expansion notes in this file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub options: &'static str,
}

/// RNA property (or function parameter) definition with its metadata.
/// `options` carries the remaining builder flags verbatim
/// (editable/animatable/required/no_deg_update/...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub array_len: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: &'static str,
    pub precision: &'static str,
    pub default: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub options: &'static str,
}

/// RNA function definition with its parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static str,
    pub params: &'static [PropertyDef],
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn find_property(owner: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.identifier == identifier)
}

pub fn properties_of(owner: &str) -> Vec<&'static PropertyDef> {
    PROPERTIES.iter().filter(|p| p.owner == owner).collect()
}

pub fn enum_by_identifier(items: &'static [EnumItem], identifier: &str) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &'static [EnumItem], value: i64) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty())
}

/// Clamp a numeric value to a property's hard range, if it has one.
pub fn clamp_to_range(prop: &PropertyDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Enum items from `rna_enum_audio_channels_items`.
pub const RNA_ENUM_AUDIO_CHANNELS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "INVALID", icon: "ICON_NONE", name: "Invalid", description: "Invalid" },
    EnumItem { value: 1, identifier: "MONO", icon: "ICON_NONE", name: "Mono", description: "Mono" },
    EnumItem { value: 2, identifier: "STEREO", icon: "ICON_NONE", name: "Stereo", description: "Stereo" },
    EnumItem { value: 3, identifier: "STEREO_LFE", icon: "ICON_NONE", name: "Stereo LFE", description: "Stereo FX" },
    EnumItem { value: 4, identifier: "CHANNELS_4", icon: "ICON_NONE", name: "4 Channels", description: "4 Channels" },
    EnumItem { value: 5, identifier: "CHANNELS_5", icon: "ICON_NONE", name: "5 Channels", description: "5 Channels" },
    EnumItem { value: 6, identifier: "SURROUND_51", icon: "ICON_NONE", name: "5.1 Surround", description: "5.1 Surround" },
    EnumItem { value: 7, identifier: "SURROUND_61", icon: "ICON_NONE", name: "6.1 Surround", description: "6.1 Surround" },
    EnumItem { value: 8, identifier: "SURROUND_71", icon: "ICON_NONE", name: "7.1 Surround", description: "7.1 Surround" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "Sound", base: "ID", label: "Sound", description: "Sound data-block referencing an external or packed sound file", sdna: "\"bSound\"", options: "icon(ICON_SOUND)" },
];

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { owner: "Sound", identifier: "filepath", kind: PropKind::String, subtype: "PROP_FILEPATH", array_len: "", label: "File Path", description: "Sound sample file used by this Sound data-block", sdna: "\"filepath\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_Sound_update\"", funcs: "", items: "", struct_type: "", options: "path_supports_blend_relative()" },
    PropertyDef { owner: "Sound", identifier: "packed_file", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Packed File", description: "", sdna: "\"packedfile\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Sound", identifier: "use_memory_cache", kind: PropKind::Bool, subtype: "", array_len: "", label: "Caching", description: "The sound file is decoded and loaded into RAM", sdna: "\"flags\", SOUND_FLAGS_CACHING", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_Sound_caching_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Sound", identifier: "use_mono", kind: PropKind::Bool, subtype: "", array_len: "", label: "Mono", description: "If the file contains multiple audio channels they are rendered to a single one", sdna: "\"flags\", SOUND_FLAGS_MONO", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_Sound_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Sound", identifier: "track_index", kind: PropKind::Int, subtype: "", array_len: "", label: "Track Index", description: "For files with several audio tracks, use the track with the given index", sdna: "\"stream_index\"", range: Some((0.0, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_Sound_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Sound", identifier: "samplerate", kind: PropKind::Int, subtype: "", array_len: "", label: "Sample Rate", description: "Sample rate of the audio in Hz", sdna: "\"samplerate\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Sound", identifier: "channels", kind: PropKind::Enum, subtype: "", array_len: "", label: "Audio channels", description: "Definition of audio channels", sdna: "\"audio_channels\"", range: None, soft_range: None, step: "", precision: "", default: "SOUND_CHANNELS_INVALID", update: "", funcs: "", items: "rna_enum_audio_channels_items", struct_type: "", options: "editable(false)" },
];

pub const FUNCTIONS: &[FunctionDef] = &[
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Depsgraph tagging / sequencer media invalidation are recorded as events.
// ---------------------------------------------------------------------------

pub const SOUND_FLAGS_CACHING: i32 = 1 << 4;
pub const SOUND_FLAGS_MONO: i32 = 1 << 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundEvent {
    MediaPresenceInvalidate,
    AudioTag,
    SequencerStripsTag,
}

#[derive(Debug, Clone, Default)]
pub struct Sound {
    pub filepath: String,
    pub packed_file: bool,
    pub flags: i32,
    pub stream_index: i32,
    pub samplerate: i32,
    pub audio_channels: i32,
    pub events: Vec<SoundEvent>,
}

impl Sound {
    pub fn use_memory_cache(&self) -> bool {
        self.flags & SOUND_FLAGS_CACHING != 0
    }
    pub fn set_use_memory_cache(&mut self, value: bool) {
        set_flag(&mut self.flags, SOUND_FLAGS_CACHING, value);
        self.caching_update();
    }
    pub fn use_mono(&self) -> bool {
        self.flags & SOUND_FLAGS_MONO != 0
    }
    pub fn set_use_mono(&mut self, value: bool) {
        set_flag(&mut self.flags, SOUND_FLAGS_MONO, value);
        self.update();
    }
    /// Track index property range is 0..=20.
    pub fn set_track_index(&mut self, value: i32) {
        self.stream_index = value.clamp(0, 20);
        self.update();
    }
    pub fn set_filepath(&mut self, value: &str) {
        self.filepath = value.to_string();
        self.update();
    }
    /// `rna_Sound_update`.
    pub fn update(&mut self) {
        self.events.push(SoundEvent::MediaPresenceInvalidate);
        self.events.push(SoundEvent::AudioTag);
    }
    /// `rna_Sound_caching_update`: plain update plus a strips recalc tag.
    pub fn caching_update(&mut self) {
        self.update();
        self.events.push(SoundEvent::SequencerStripsTag);
    }
}

fn set_flag(flags: &mut i32, flag: i32, value: bool) {
    if value { *flags |= flag } else { *flags &= !flag }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_accessors_and_updates() {
        let mut sound = Sound::default();
        sound.set_use_mono(true);
        assert!(sound.use_mono());
        assert_eq!(sound.events, vec![SoundEvent::MediaPresenceInvalidate, SoundEvent::AudioTag]);
        sound.set_use_memory_cache(true);
        assert!(sound.use_memory_cache());
        assert_eq!(sound.events.last(), Some(&SoundEvent::SequencerStripsTag));
        sound.set_track_index(99);
        assert_eq!(sound.stream_index, 20);
    }

    #[test]
    fn metadata_present() {
        assert!(find_struct("Sound").is_some());
        let prop = find_property("Sound", "track_index").unwrap();
        assert_eq!(prop.range, Some((0.0, 20.0)));
        assert_eq!(enum_by_identifier(RNA_ENUM_AUDIO_CHANNELS_ITEMS, "SURROUND_71").unwrap().value, 8);
    }
}
