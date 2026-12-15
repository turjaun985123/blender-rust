//! Rust counterpart of audaspace C-binding header `AUD_Sound.h`.
//! Audaspace © Jörg Müller, Apache-2.0.
//!
//! The largest C-binding header: constructors for sounds (from file,
//! memory buffer, generators) and a factory of effect wrappers —
//! each `AUD_Sound_<effect>(sound, ...)` returns a new sound that
//! processes its input. Also file writing (`AUD_Sound_write`, with
//! container/codec/bitrate), raw sample extraction, sound lists, and
//! — behind build flags — convolution/binaural/equalize
//! (`WITH_CONVOLUTION`) and Rubber Band time-stretch
//! (`WITH_RUBBERBAND`). Enums come from `AUD_Types.h`.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Sound.h";
pub const ORIGINAL_LINES: u32 = 512;
pub const STATUS: &str = "written";

/// `AUD_Container`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Container {
    #[default]
    Invalid = 0,
    Ac3 = 1,
    Flac = 2,
    Matroska = 3,
    Mp2 = 4,
    Mp3 = 5,
    Ogg = 6,
    Wav = 7,
    Aac = 8,
}

impl Container {
    /// File extension conventionally used for the container.
    pub fn extension(self) -> Option<&'static str> {
        Some(match self {
            Self::Invalid => return None,
            Self::Ac3 => "ac3",
            Self::Flac => "flac",
            Self::Matroska => "mka",
            Self::Mp2 => "mp2",
            Self::Mp3 => "mp3",
            Self::Ogg => "ogg",
            Self::Wav => "wav",
            Self::Aac => "aac",
        })
    }
    /// Guess from a filename extension (case-insensitive), as file
    /// loading does when probing a sound file.
    pub fn from_filename(name: &str) -> Self {
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "ac3" => Self::Ac3,
            "flac" => Self::Flac,
            "mka" | "mkv" => Self::Matroska,
            "mp2" => Self::Mp2,
            "mp3" => Self::Mp3,
            "ogg" | "oga" => Self::Ogg,
            "wav" | "wave" => Self::Wav,
            "aac" | "m4a" => Self::Aac,
            _ => Self::Invalid,
        }
    }
}

/// `AUD_Codec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Codec {
    #[default]
    Invalid = 0,
    Aac = 1,
    Ac3 = 2,
    Flac = 3,
    Mp2 = 4,
    Mp3 = 5,
    Pcm = 6,
    Vorbis = 7,
    Opus = 8,
}

impl Codec {
    /// Lossy codecs take a bitrate in `AUD_Sound_write`; lossless
    /// (FLAC/PCM) ignore it.
    pub fn is_lossy(self) -> bool {
        matches!(self, Self::Aac | Self::Ac3 | Self::Mp2 | Self::Mp3 | Self::Vorbis | Self::Opus)
    }
    /// Default container for the codec when writing.
    pub fn default_container(self) -> Container {
        match self {
            Self::Invalid => Container::Invalid,
            Self::Aac => Container::Aac,
            Self::Ac3 => Container::Ac3,
            Self::Flac => Container::Flac,
            Self::Mp2 => Container::Mp2,
            Self::Mp3 => Container::Mp3,
            Self::Pcm => Container::Wav,
            Self::Vorbis | Self::Opus => Container::Ogg,
        }
    }
}

/// `AUD_SampleFormat` (packed: low nibble bytes, high nibble type).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum SampleFormat {
    #[default]
    Invalid = 0x00,
    U8 = 0x01,
    S16 = 0x12,
    S24 = 0x13,
    S32 = 0x14,
    Float32 = 0x24,
    Float64 = 0x28,
}

impl SampleFormat {
    pub fn bytes_per_sample(self) -> usize {
        (self as i32 & 0x0f) as usize
    }
}

/// `AUD_Channels`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Channels {
    #[default]
    Invalid = 0,
    Mono = 1,
    Stereo = 2,
    StereoLfe = 3,
    Surround4 = 4,
    Surround5 = 5,
    Surround51 = 6,
    Surround61 = 7,
    Surround71 = 8,
}

/// `AUD_ResampleQuality`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum ResampleQuality {
    /// Linear resample, very fast but lowest quality.
    #[default]
    Fastest = 0,
    Low = 1,
    Medium = 2,
    High = 3,
}

/// `AUD_StretcherQuality` (Rubber Band).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum StretcherQuality {
    #[default]
    High = 0,
    Fast = 1,
    Consistent = 2,
}

/// Named sample rates (`AUD_DefaultSampleRate`); `AUD_SampleRate`
/// itself is a plain double, so arbitrary rates are allowed.
pub const RATE_8000: f64 = 8000.0;
pub const RATE_11025: f64 = 11025.0;
pub const RATE_16000: f64 = 16000.0;
pub const RATE_22050: f64 = 22050.0;
pub const RATE_32000: f64 = 32000.0;
pub const RATE_44100: f64 = 44100.0;
pub const RATE_48000: f64 = 48000.0;
pub const RATE_88200: f64 = 88200.0;
pub const RATE_96000: f64 = 96000.0;
pub const RATE_192000: f64 = 192000.0;

/// `AUD_Specs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: Channels,
}

impl Specs {
    pub fn is_valid(&self) -> bool {
        self.rate.is_finite() && self.rate > 0.0 && self.channels != Channels::Invalid
    }
    /// Seconds occupied by `frames` interleaved frames.
    pub fn duration_of_frames(&self, frames: usize) -> f64 {
        if self.rate > 0.0 {
            frames as f64 / self.rate
        } else {
            0.0
        }
    }
}

/// `AUD_StreamInfo`: one stream inside a (possibly multi-stream) file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamInfo {
    pub start: f64,
    pub duration: f64,
    pub format: SampleFormat,
    pub specs: Specs,
}

/// Parameters of `AUD_Sound_write`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WriteParams {
    pub rate: f64,
    pub channels: Channels,
    pub format: SampleFormat,
    pub container: Container,
    pub codec: Codec,
    /// Bits per second for lossy codecs; ignored otherwise.
    pub bitrate: i32,
    pub buffersize: i32,
}

impl WriteParams {
    pub fn is_valid(&self) -> bool {
        self.rate > 0.0
            && self.channels != Channels::Invalid
            && self.format != SampleFormat::Invalid
            && self.container != Container::Invalid
            && self.codec != Codec::Invalid
            && (!self.codec.is_lossy() || self.bitrate > 0)
    }
}

/// The `AUD_Sound_*` factory surface. Every effect takes ownership
/// of (a reference to) its input and returns a new sound; `None`
/// mirrors a C null return on failure. Generator/effect parameter
/// validation helpers follow the trait.
pub trait SoundFactory: Sized {
    // Inspection / extraction.
    fn specs(&self) -> Specs;
    /// Length in samples per channel, -1/unknown in C for streams.
    fn length(&self) -> i32;
    fn file_streams(&self) -> Vec<StreamInfo>;
    /// `AUD_Sound_data`: decode fully to interleaved float samples.
    fn data(&self) -> Option<(Vec<f32>, Specs)>;
    /// `AUD_Sound_write`: returns an error string on failure (C
    /// returns `const char*`, null on success).
    fn write(&self, filename: &str, params: WriteParams) -> Option<String>;

    // Sources.
    fn buffer(data: Vec<f32>, specs: Specs) -> Option<Self>;
    fn buffer_file(bytes: &[u8]) -> Option<Self>;
    fn buffer_file_stream(bytes: &[u8], stream: i32) -> Option<Self>;
    fn file(filename: &str) -> Option<Self>;
    fn file_stream(filename: &str, stream: i32) -> Option<Self>;
    fn sawtooth(frequency: f32, rate: f64) -> Self;
    fn silence(rate: f64) -> Self;
    fn sine(frequency: f32, rate: f64) -> Self;
    fn square(frequency: f32, rate: f64) -> Self;
    fn triangle(frequency: f32, rate: f64) -> Self;

    // Single-input effects.
    fn accumulate(self, additive: bool) -> Self;
    fn adsr(self, attack: f32, decay: f32, sustain: f32, release: f32) -> Self;
    fn delay(self, delay: f32) -> Self;
    fn envelope(self, attack: f32, release: f32, threshold: f32, arthreshold: f32) -> Self;
    fn fadein(self, start: f32, length: f32) -> Self;
    fn fadeout(self, start: f32, length: f32) -> Self;
    /// IIR filter with feedforward `b` and feedback `a` coefficients.
    fn filter(self, b: &[f32], a: &[f32]) -> Self;
    fn highpass(self, frequency: f32, q: f32) -> Self;
    fn lowpass(self, frequency: f32, q: f32) -> Self;
    fn limit(self, start: f32, end: f32) -> Self;
    /// `count` < 0 loops forever.
    fn loop_count(self, count: i32) -> Self;
    fn pitch(self, factor: f32) -> Self;
    fn rechannel(self, channels: Channels) -> Self;
    fn resample(self, rate: f64, quality: ResampleQuality) -> Self;
    fn reverse(self) -> Self;
    fn sum(self) -> Self;
    fn threshold(self, threshold: f32) -> Self;
    fn volume(self, volume: f32) -> Self;
    fn pingpong(self) -> Self;
    fn cache(self) -> Self;
    fn mutable(self) -> Self;
    fn copy(&self) -> Self;
    fn echo(self, delay: f32, feedback: f32, mix: f32, reset_buffer: bool) -> Self;
    fn peak_detector(self) -> Self;

    // Two-input effects.
    fn modulate(first: Self, second: Self) -> Self;
    fn join(first: Self, second: Self) -> Self;
    fn mix(first: Self, second: Self) -> Self;
    fn compress(
        self,
        sidechain: Option<Self>,
        threshold: f32,
        ratio: f32,
        attack: f32,
        release: f32,
        makeup_gain: f32,
        knee: f32,
    ) -> Self;

    // Sound list (plays entries in order, or randomly).
    fn list(random: bool) -> Self;
    fn list_add(&mut self, sound: Self) -> bool;
}

/// Generator frequency must be positive and below Nyquist to mean
/// anything; audaspace itself does not check, callers should.
pub fn valid_frequency(frequency: f32, rate: f64) -> bool {
    frequency.is_finite() && frequency > 0.0 && (frequency as f64) < rate * 0.5
}

/// Fade/limit windows: start >= 0, length/duration >= 0.
pub fn valid_window(start: f32, length: f32) -> bool {
    start.is_finite() && length.is_finite() && start >= 0.0 && length >= 0.0
}

/// ADSR parameters: times non-negative, sustain a level in [0, 1].
pub fn valid_adsr(attack: f32, decay: f32, sustain: f32, release: f32) -> bool {
    [attack, decay, release].iter().all(|t| t.is_finite() && *t >= 0.0)
        && sustain.is_finite()
        && (0.0..=1.0).contains(&sustain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_detection() {
        assert_eq!(Container::from_filename("take01.WAV"), Container::Wav);
        assert_eq!(Container::from_filename("song.ogg"), Container::Ogg);
        assert_eq!(Container::from_filename("noext"), Container::Invalid);
        assert_eq!(Codec::Pcm.default_container(), Container::Wav);
        assert!(Codec::Mp3.is_lossy() && !Codec::Flac.is_lossy());
    }

    #[test]
    fn write_params_validation() {
        let mut p = WriteParams {
            rate: RATE_48000,
            channels: Channels::Stereo,
            format: SampleFormat::S16,
            container: Container::Mp3,
            codec: Codec::Mp3,
            bitrate: 192_000,
            buffersize: 4096,
        };
        assert!(p.is_valid());
        p.bitrate = 0;
        assert!(!p.is_valid());
        p.codec = Codec::Pcm;
        p.container = Container::Wav;
        assert!(p.is_valid()); // lossless ignores bitrate
    }

    #[test]
    fn parameter_validators() {
        assert!(valid_frequency(440.0, RATE_48000));
        assert!(!valid_frequency(30_000.0, RATE_48000));
        assert!(valid_window(1.0, 2.0) && !valid_window(-1.0, 2.0));
        assert!(valid_adsr(0.01, 0.1, 0.7, 0.2));
        assert!(!valid_adsr(0.01, 0.1, 1.7, 0.2));
    }
}
