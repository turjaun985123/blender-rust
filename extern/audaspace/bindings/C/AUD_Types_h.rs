//! Shared C API types: containers, codecs, formats, channels, rates, specs.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_Types.h` (224 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Types.h";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written";

macro_rules! c_enum {
    ($name:ident { $($variant:ident = $value:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(i32)]
        pub enum $name { $($variant = $value),+ }
        impl $name {
            pub fn from_i32(v: i32) -> Option<Self> {
                match v { $($value => Some(Self::$variant),)+ _ => None }
            }
            pub fn as_i32(self) -> i32 { self as i32 }
        }
    };
}
c_enum!(AudContainer { Invalid=0, Ac3=1, Flac=2, Matroska=3, Mp2=4, Mp3=5, Ogg=6, Wav=7, Aac=8 });
c_enum!(AudCodec { Invalid=0, Aac=1, Ac3=2, Flac=3, Mp2=4, Mp3=5, Pcm=6, Vorbis=7, Opus=8 });
/// Low nibble of the value is the byte count, as in the original encoding.
c_enum!(AudSampleFormat { Invalid=0x00, U8=0x01, S16=0x12, S24=0x13, S32=0x14, Float32=0x24, Float64=0x28 });
impl AudSampleFormat {
    pub fn byte_count(self) -> u32 { (self as u32) & 0x0f }
    pub fn is_float(self) -> bool { matches!(self, Self::Float32 | Self::Float64) }
    pub fn is_valid(self) -> bool { self != Self::Invalid }
}
c_enum!(AudChannels { Invalid=0, Mono=1, Stereo=2, StereoLfe=3, Surround4=4, Surround5=5, Surround51=6, Surround61=7, Surround71=8 });
impl AudChannels { pub fn count(self) -> u32 { self as u32 } }
c_enum!(AudResampleQuality { Fastest=0, Low=1, Medium=2, High=3 });
c_enum!(AudDefaultSampleRate { Invalid=0, Rate8000=8000, Rate16000=16000, Rate11025=11025,
    Rate22050=22050, Rate32000=32000, Rate44100=44100, Rate48000=48000,
    Rate88200=88200, Rate96000=96000, Rate192000=192000 });
c_enum!(AudStretcherQuality { High=0, Fast=1, Consistent=2 });
c_enum!(AudAnimateablePropertyType { Volume=0, Panning=1, Pitch=2, Location=3, Orientation=4, TimeStretch=5, PitchScale=6 });
impl AudAnimateablePropertyType {
    /// Floats stored per frame for this property (location/orientation are vec3/quaternion-ish).
    pub fn component_count(self) -> usize {
        match self { Self::Location => 3, Self::Orientation => 4, _ => 1 }
    }
}
pub type AudSampleRate = f64;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudSpecs { pub rate: AudSampleRate, pub channels: AudChannels }
impl AudSpecs {
    pub fn new(rate: f64, channels: AudChannels) -> Option<Self> {
        (rate.is_finite() && rate > 0.0 && channels != AudChannels::Invalid)
            .then_some(Self { rate, channels })
    }
    pub fn frame_bytes(&self, format: AudSampleFormat) -> u32 {
        format.byte_count() * self.channels.count()
    }
    pub fn bytes_per_second(&self, format: AudSampleFormat) -> f64 {
        self.rate * self.frame_bytes(format) as f64
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudDeviceSpecs { pub format: AudSampleFormat, pub specs: AudSpecs }
impl AudDeviceSpecs {
    pub fn is_valid(&self) -> bool { self.format.is_valid() && AudSpecs::new(self.specs.rate, self.specs.channels).is_some() }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudSoundInfo { pub specs: AudSpecs, pub length: f32 }
impl AudSoundInfo {
    pub fn frame_count(&self) -> u64 { (self.length.max(0.0) as f64 * self.specs.rate).round() as u64 }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudStreamInfo { pub start: f64, pub duration: f64, pub specs: AudDeviceSpecs }
impl AudStreamInfo {
    pub fn end(&self) -> f64 { self.start + self.duration.max(0.0) }
    pub fn contains(&self, t: f64) -> bool { t >= self.start && t < self.end() }
}
/// Opaque C handles (shared pointers in the C++ implementation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudSound(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudHandle(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudDevice(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudSequenceEntry(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudPlaybackManager(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudDynamicMusic(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudImpulseResponse(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct AudHrtf(pub u64);
/// Whether a container/codec pairing is one the writer accepts.
pub fn container_supports(container: AudContainer, codec: AudCodec) -> bool {
    use AudCodec as C; use AudContainer as K;
    matches!((container, codec),
        (K::Wav, C::Pcm) | (K::Flac, C::Flac) | (K::Mp3, C::Mp3) | (K::Mp2, C::Mp2)
        | (K::Ac3, C::Ac3) | (K::Ogg, C::Vorbis) | (K::Ogg, C::Opus) | (K::Ogg, C::Flac)
        | (K::Matroska, _) | (K::Aac, C::Aac))
        && codec != C::Invalid && container != K::Invalid
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn formats_and_specs() {
        assert_eq!(AudSampleFormat::S24.byte_count(), 3);
        assert!(AudSampleFormat::Float64.is_float());
        assert_eq!(AudChannels::from_i32(6), Some(AudChannels::Surround51));
        let s = AudSpecs::new(44100.0, AudChannels::Stereo).unwrap();
        assert_eq!(s.frame_bytes(AudSampleFormat::S16), 4);
        assert!(container_supports(AudContainer::Ogg, AudCodec::Opus));
        assert!(!container_supports(AudContainer::Wav, AudCodec::Mp3));
        assert_eq!(AudAnimateablePropertyType::Location.component_count(), 3);
    }
}
