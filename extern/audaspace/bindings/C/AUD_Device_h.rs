//! Rust counterpart of audaspace C-binding header `AUD_Device.h`.
//! Audaspace © Jörg Müller, Apache-2.0.
//!
//! Declares the distance-attenuation model enum, the synchronizer
//! callback type, and the `AUD_Device_*` functions: open a device
//! (by factory name, `"read"` for an offline rendering device, or
//! null for the default), play sounds on it, and control the 3D
//! listener (location, orientation quaternion, velocity), distance
//! model, doppler factor, speed of sound and master volume. A global
//! synchronizer (used to sync audio to animation playback) is also
//! declared here: seek/play/stop/position plus a callback fired with
//! the current time.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Device.h";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written";

/// `AUD_DistanceModel` — how a 3D source's gain falls with distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum DistanceModel {
    #[default]
    Invalid = 0,
    Inverse = 1,
    InverseClamped = 2,
    Linear = 3,
    LinearClamped = 4,
    Exponent = 5,
    ExponentClamped = 6,
}

impl DistanceModel {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Inverse,
            2 => Self::InverseClamped,
            3 => Self::Linear,
            4 => Self::LinearClamped,
            5 => Self::Exponent,
            6 => Self::ExponentClamped,
            _ => Self::Invalid,
        }
    }

    pub fn is_clamped(self) -> bool {
        matches!(self, Self::InverseClamped | Self::LinearClamped | Self::ExponentClamped)
    }

    /// Gain for a source at `distance`, with reference distance
    /// `reference`, maximum distance `maximum` and rolloff
    /// `attenuation` — the OpenAL-style formulas audaspace applies.
    /// Clamped variants first clamp distance into
    /// `[reference, maximum]`; `Invalid` means no attenuation.
    pub fn gain(self, distance: f32, reference: f32, maximum: f32, attenuation: f32) -> f32 {
        if !distance.is_finite() || reference <= 0.0 {
            return 1.0;
        }
        let mut d = distance.max(0.0);
        if self.is_clamped() {
            d = d.clamp(reference, maximum.max(reference));
        }
        let gain = match self {
            Self::Invalid => 1.0,
            Self::Inverse | Self::InverseClamped => {
                reference / (reference + attenuation * (d - reference).max(0.0))
            }
            Self::Linear | Self::LinearClamped => {
                if maximum <= reference {
                    1.0
                } else {
                    1.0 - attenuation * (d - reference).max(0.0) / (maximum - reference)
                }
            }
            Self::Exponent | Self::ExponentClamped => {
                (d.max(reference) / reference).powf(-attenuation)
            }
        };
        if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// `AUD_Channels` (from `AUD_Types.h`, needed by the device specs).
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

impl Channels {
    pub fn count(self) -> usize {
        self as usize
    }
}

/// `AUD_SampleFormat`; values pack bytes-per-sample in the low nibble
/// and a type tag (1=int, 2=float) in the high nibble.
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
    pub fn is_float(self) -> bool {
        (self as i32 & 0xf0) == 0x20
    }
}

/// `AUD_Specs`: sample rate (Hz, `AUD_SampleRate` is a double) + channels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: Channels,
}

/// `AUD_DeviceSpecs`: specs plus sample format.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceSpecs {
    pub format: SampleFormat,
    pub specs: Specs,
}

impl DeviceSpecs {
    /// Bytes per interleaved frame.
    pub fn frame_size(&self) -> usize {
        self.format.bytes_per_sample() * self.specs.channels.count()
    }
}

/// Default buffer size substituted when the caller asks for < 128.
pub const DEFAULT_BUFFER_SIZE: i32 = 1024;

/// `AUD_syncFunction`: called with user data, a flag and the time.
pub type SyncFunction = fn(data: *mut std::ffi::c_void, flag: i32, time: f32);

/// Opaque sound/handle types named by the header.
pub trait SoundRef {}
pub trait HandleRef {}

/// The `AUD_Device_*` surface. In C a null device pointer means "the
/// current/default device" for most calls; here that is modelled by
/// the manager that owns devices, so methods take `&mut self`.
pub trait Device {
    type Sound: SoundRef;
    type Handle: HandleRef;

    /// `AUD_Device_play`; `keep` keeps the handle after it finishes.
    /// `None` where C returns null (playback failed).
    fn play(&mut self, sound: &Self::Sound, keep: bool) -> Option<Self::Handle>;
    fn stop_all(&mut self);
    /// `AUD_Device_lock`/`unlock`: bracket multi-call updates so the
    /// mixing thread does not observe half-applied state.
    fn lock(&mut self);
    fn unlock(&mut self);

    fn channels(&self) -> Channels;
    fn format(&self) -> SampleFormat;
    fn rate(&self) -> f64;

    fn distance_model(&self) -> DistanceModel;
    fn set_distance_model(&mut self, value: DistanceModel);
    fn doppler_factor(&self) -> f32;
    fn set_doppler_factor(&mut self, value: f32);
    fn speed_of_sound(&self) -> f32;
    fn set_speed_of_sound(&mut self, value: f32);
    fn volume(&self) -> f32;
    fn set_volume(&mut self, value: f32);

    fn listener_location(&self) -> [f32; 3];
    fn set_listener_location(&mut self, value: [f32; 3]);
    /// Orientation quaternion `(w, x, y, z)`.
    fn listener_orientation(&self) -> [f32; 4];
    fn set_listener_orientation(&mut self, value: [f32; 4]);
    fn listener_velocity(&self) -> [f32; 3];
    fn set_listener_velocity(&mut self, value: [f32; 3]);

    /// `AUD_Device_read` (read-device only): render up to `length`
    /// bytes into `buffer`, returning bytes written.
    fn read(&mut self, buffer: &mut [u8]) -> i32;
}

/// The global synchronizer functions (`AUD_*Synchronizer`).
pub trait Synchronizer {
    fn seek(&mut self, time: f64);
    fn position(&self) -> f64;
    fn play(&mut self);
    fn stop(&mut self);
    fn is_playing(&self) -> bool;
}

/// Doppler pitch factor for a source moving at `source_velocity`
/// towards/away from the listener along the line between them:
/// `c / (c - v)` scaled by the doppler factor, clamped so a source
/// at/above the speed of sound cannot produce infinite pitch.
pub fn doppler_pitch(speed_of_sound: f32, doppler_factor: f32, closing_speed: f32) -> f32 {
    if speed_of_sound <= 0.0 || !closing_speed.is_finite() {
        return 1.0;
    }
    let v = (closing_speed * doppler_factor.max(0.0)).clamp(-speed_of_sound * 0.99, speed_of_sound * 0.99);
    speed_of_sound / (speed_of_sound - v)
}

/// Normalise a listener orientation quaternion; a zero/non-finite
/// quaternion becomes identity rather than NaN-ing the 3D mix.
pub fn normalize_quaternion(q: [f32; 4]) -> [f32; 4] {
    let len2: f32 = q.iter().map(|c| c * c).sum();
    if !len2.is_finite() || len2 <= f32::EPSILON {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let inv = 1.0 / len2.sqrt();
    [q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_models_attenuate() {
        // At reference distance every model gives full gain.
        for m in [DistanceModel::Inverse, DistanceModel::Linear, DistanceModel::Exponent] {
            assert!((m.gain(1.0, 1.0, 100.0, 1.0) - 1.0).abs() < 1e-6);
        }
        assert!((DistanceModel::Inverse.gain(2.0, 1.0, 100.0, 1.0) - 0.5).abs() < 1e-6);
        assert_eq!(DistanceModel::LinearClamped.gain(1000.0, 1.0, 11.0, 1.0), 0.0);
        assert_eq!(DistanceModel::Invalid.gain(1000.0, 1.0, 11.0, 1.0), 1.0);
        // Clamped inverse never exceeds 1 inside reference distance.
        assert_eq!(DistanceModel::InverseClamped.gain(0.1, 1.0, 100.0, 1.0), 1.0);
    }

    #[test]
    fn format_packing() {
        assert_eq!(SampleFormat::S24.bytes_per_sample(), 3);
        assert!(SampleFormat::Float32.is_float());
        assert!(!SampleFormat::S16.is_float());
        let specs = DeviceSpecs {
            format: SampleFormat::Float32,
            specs: Specs { rate: 48000.0, channels: Channels::Stereo },
        };
        assert_eq!(specs.frame_size(), 8);
    }

    #[test]
    fn doppler_and_quaternion_guards() {
        assert_eq!(doppler_pitch(343.0, 1.0, 0.0), 1.0);
        assert!(doppler_pitch(343.0, 1.0, 100.0) > 1.0);
        assert!(doppler_pitch(343.0, 1.0, 1e9).is_finite());
        assert_eq!(normalize_quaternion([0.0; 4]), [1.0, 0.0, 0.0, 0.0]);
        let q = normalize_quaternion([2.0, 0.0, 0.0, 0.0]);
        assert_eq!(q, [1.0, 0.0, 0.0, 0.0]);
    }
}
