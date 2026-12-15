//! The `aud` Python module: type registration order and exported constants.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyAPI.cpp` (249 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyAPI.cpp";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: CPython module creation and plugin loading not ported; constant table and initialization order implemented";

pub const MODULE_NAME: &str = "aud";
pub const MODULE_DOC: &str = "Audaspace (pronounced \"outer space\") is a high level audio library.";
pub const ERROR_TYPE_NAME: &str = "aud.error";
/// Types initialized (in this order) before the module object is created;
/// any failure aborts module creation, as in PyInit_aud.
pub const INIT_ORDER: &[&str] = &[
    "Sound", "Device", "Handle", "SequenceEntry", "Sequence", "DynamicMusic",
    "PlaybackManager", "ThreadPool", "Source", "AnimateableProperty",
];
/// Extra types present only in convolution builds.
pub const CONVOLUTION_INIT_ORDER: &[&str] = &["ImpulseResponse", "HRTF"];
/// Order types are added to the module (differs from init order).
pub const MODULE_ADD_ORDER: &[&str] = &[
    "AnimateableProperty", "Sound", "Handle", "Device", "SequenceEntry",
    "Sequence", "DynamicMusic", "PlaybackManager", "ThreadPool", "Source",
];
/// Integer constants exported on the module (formats, channels, rates,
/// containers, codecs, distance models, status and stretcher quality).
pub const CONSTANTS: &[(&str, i64)] = &[
    ("AP_VOLUME", 0), ("AP_PANNING", 1), ("AP_PITCH", 2), ("AP_LOCATION", 3),
    ("AP_ORIENTATION", 4), ("AP_TIME_STRETCH", 5), ("AP_PITCH_SCALE", 6),
    ("FORMAT_INVALID", 0x00), ("FORMAT_U8", 0x01), ("FORMAT_S16", 0x12),
    ("FORMAT_S24", 0x13), ("FORMAT_S32", 0x14), ("FORMAT_FLOAT32", 0x24),
    ("FORMAT_FLOAT64", 0x28),
    ("CHANNELS_INVALID", 0), ("CHANNELS_MONO", 1), ("CHANNELS_STEREO", 2),
    ("CHANNELS_STEREO_LFE", 3), ("CHANNELS_SURROUND4", 4), ("CHANNELS_SURROUND5", 5),
    ("CHANNELS_SURROUND51", 6), ("CHANNELS_SURROUND61", 7), ("CHANNELS_SURROUND71", 8),
    ("RATE_INVALID", 0), ("RATE_8000", 8000), ("RATE_11025", 11025),
    ("RATE_16000", 16000), ("RATE_22050", 22050), ("RATE_32000", 32000),
    ("RATE_44100", 44100), ("RATE_48000", 48000), ("RATE_88200", 88200),
    ("RATE_96000", 96000), ("RATE_192000", 192000),
    ("CONTAINER_INVALID", 0), ("CONTAINER_AC3", 1), ("CONTAINER_FLAC", 2),
    ("CONTAINER_MATROSKA", 3), ("CONTAINER_MP2", 4), ("CONTAINER_MP3", 5),
    ("CONTAINER_OGG", 6), ("CONTAINER_WAV", 7), ("CONTAINER_AAC", 8),
    ("CODEC_INVALID", 0), ("CODEC_AAC", 1), ("CODEC_AC3", 2), ("CODEC_FLAC", 3),
    ("CODEC_MP2", 4), ("CODEC_MP3", 5), ("CODEC_PCM", 6), ("CODEC_VORBIS", 7),
    ("CODEC_OPUS", 8),
    ("DISTANCE_MODEL_INVALID", 0), ("DISTANCE_MODEL_INVERSE", 1),
    ("DISTANCE_MODEL_INVERSE_CLAMPED", 2), ("DISTANCE_MODEL_LINEAR", 3),
    ("DISTANCE_MODEL_LINEAR_CLAMPED", 4), ("DISTANCE_MODEL_EXPONENT", 5),
    ("DISTANCE_MODEL_EXPONENT_CLAMPED", 6),
    ("STATUS_INVALID", 0), ("STATUS_PLAYING", 1), ("STATUS_PAUSED", 2), ("STATUS_STOPPED", 3),
    ("STRETCHER_QUALITY_HIGH", 0), ("STRETCHER_QUALITY_FAST", 1),
    ("STRETCHER_QUALITY_CONSISTENT", 2),
];
pub fn constant(name: &str) -> Option<i64> {
    CONSTANTS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleInit { pub initialized: Vec<String>, pub added: Vec<String>, pub convolution: bool }
/// Simulate PyInit_aud: initialize each type (failing fast), then add types.
/// `init_ok` reports whether a named type initialized successfully.
pub fn init_module(convolution: bool, init_ok: &dyn Fn(&str) -> bool) -> Result<ModuleInit, String> {
    let mut initialized = Vec::new();
    let order: Vec<&str> = INIT_ORDER.iter().copied()
        .chain(if convolution { CONVOLUTION_INIT_ORDER.iter().copied().collect::<Vec<_>>() } else { Vec::new() })
        .collect();
    for name in &order {
        if !init_ok(name) { return Err(format!("failed to initialize aud.{name}")); }
        initialized.push(name.to_string());
    }
    let mut added: Vec<String> = MODULE_ADD_ORDER.iter().map(|s| s.to_string()).collect();
    if convolution { added.extend(CONVOLUTION_INIT_ORDER.iter().map(|s| s.to_string())); }
    Ok(ModuleInit { initialized, added, convolution })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init_and_constants() {
        let m = init_module(true, &|_| true).unwrap();
        assert_eq!(m.initialized.len(), 12);
        assert_eq!(m.added[0], "AnimateableProperty");
        assert!(init_module(false, &|n| n != "Device").is_err());
        assert_eq!(constant("RATE_44100"), Some(44100));
        assert_eq!(constant("FORMAT_S24"), Some(0x13));
        // No duplicate constant names.
        let mut names: Vec<_> = CONSTANTS.iter().map(|(n, _)| *n).collect();
        names.sort(); names.dedup();
        assert_eq!(names.len(), CONSTANTS.len());
    }
}
