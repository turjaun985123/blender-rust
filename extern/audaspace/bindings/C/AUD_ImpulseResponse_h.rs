//! Rust counterpart of audaspace C-binding header
//! `AUD_ImpulseResponse.h`. Audaspace © Jörg Müller, Apache-2.0.
//! Only present with convolution support (`WITH_CONVOLUTION`).
//!
//! The C API is two functions over an opaque `AUD_ImpulseResponse*`
//! (a `shared_ptr<aud::ImpulseResponse>`): create from a sound, free.
//! The resulting filter is consumed by `AUD_Sound_Convolver`. Here
//! the surface is a trait plus the buffer-shape rules a response must
//! satisfy (stereo pair of finite taps, non-empty).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_ImpulseResponse.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

/// Opaque sound handle (`AUD_Sound*` in C).
pub trait SoundRef {}

/// Why a candidate impulse response was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImpulseResponseError {
    /// No samples at all.
    Empty,
    /// Interleaved buffer not a whole number of channel frames.
    RaggedFrames,
    /// NaN/infinite tap would poison every convolved sample.
    NonFiniteTap,
    /// More channels than the stereo pair convolution supports.
    TooManyChannels,
}

/// `AUD_ImpulseResponse_create` / `AUD_ImpulseResponse_free`.
pub trait ImpulseResponse: Sized {
    type Sound: SoundRef;

    /// Build from a sound's samples (`AUD_ImpulseResponse_create`).
    /// Returns `None` where C returns a null pointer (bad sound).
    fn from_sound(sound: &Self::Sound) -> Option<Self>;

    /// Number of taps per channel.
    fn length(&self) -> usize;
    /// 1 (mono, applied to both ears) or 2 (left/right pair).
    fn channels(&self) -> usize;
    fn sample_rate(&self) -> f64;
}

/// Validate an interleaved sample buffer as an impulse response and
/// return its per-channel tap count.
pub fn validate_taps(samples: &[f32], channels: usize) -> Result<usize, ImpulseResponseError> {
    if channels == 0 || channels > 2 {
        return Err(ImpulseResponseError::TooManyChannels);
    }
    if samples.is_empty() {
        return Err(ImpulseResponseError::Empty);
    }
    if samples.len() % channels != 0 {
        return Err(ImpulseResponseError::RaggedFrames);
    }
    if samples.iter().any(|s| !s.is_finite()) {
        return Err(ImpulseResponseError::NonFiniteTap);
    }
    Ok(samples.len() / channels)
}

/// Peak absolute tap; a response whose peak is 0 convolves to silence
/// and usually means the source sound was empty or muted.
pub fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

/// Energy (sum of squares) — the gain a white-noise input gains.
/// Normalising a measured response to unit energy keeps convolution
/// from drastically changing overall loudness.
pub fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|s| s * s).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_rejects_bad_shapes() {
        assert_eq!(validate_taps(&[], 1), Err(ImpulseResponseError::Empty));
        assert_eq!(validate_taps(&[1.0, 0.0, 0.5], 2), Err(ImpulseResponseError::RaggedFrames));
        assert_eq!(validate_taps(&[f32::NAN], 1), Err(ImpulseResponseError::NonFiniteTap));
        assert_eq!(validate_taps(&[1.0, 0.0], 3), Err(ImpulseResponseError::TooManyChannels));
        assert_eq!(validate_taps(&[1.0, 0.0, 0.5, 0.25], 2), Ok(2));
    }

    #[test]
    fn peak_and_energy() {
        assert_eq!(peak(&[0.1, -0.9, 0.3]), 0.9);
        assert!((energy(&[1.0, 0.5]) - 1.25).abs() < 1e-6);
        assert_eq!(peak(&[]), 0.0);
    }
}
