//! Rust counterpart of audaspace `AUD_ImpulseResponse.cpp`
//! (Apache-2.0, © Jörg Müller; convolution builds only).
//!
//! The C++ body is two forwarding functions: construct an
//! `aud::ImpulseResponse` from a sound (reading its samples through
//! a reader) and delete it. Here the response owns its taps and
//! provides the direct (time-domain) convolution the FFT path in
//! the C++ engine accelerates; results are identical, just slower.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_ImpulseResponse.cpp";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str =
    "written-partial: FFT-based partitioned convolution of aud::ImpulseResponse/Convolver not ported; direct convolution provided instead";

/// An impulse response: interleaved taps, 1 or 2 channels.
#[derive(Debug, Clone, PartialEq)]
pub struct ImpulseResponse {
    taps: Vec<f32>,
    channels: usize,
    sample_rate: f64,
}

impl ImpulseResponse {
    /// `AUD_ImpulseResponse_create` from decoded samples. `None`
    /// mirrors the C null return for an unreadable/empty sound.
    pub fn from_samples(samples: Vec<f32>, channels: usize, sample_rate: f64) -> Option<Self> {
        if channels == 0 || channels > 2 || samples.is_empty() || samples.len() % channels != 0 {
            return None;
        }
        if samples.iter().any(|s| !s.is_finite()) || !(sample_rate > 0.0) {
            return None;
        }
        Some(Self { taps: samples, channels, sample_rate })
    }

    /// Identity response (single unit tap): convolution is a no-op.
    pub fn identity(sample_rate: f64) -> Self {
        Self { taps: vec![1.0], channels: 1, sample_rate }
    }

    pub fn length(&self) -> usize {
        self.taps.len() / self.channels
    }
    pub fn channels(&self) -> usize {
        self.channels
    }
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }
    pub fn taps(&self) -> &[f32] {
        &self.taps
    }

    fn tap(&self, frame: usize, channel: usize) -> f32 {
        // Mono responses apply to every channel.
        let ch = if self.channels == 1 { 0 } else { channel.min(1) };
        self.taps[frame * self.channels + ch]
    }

    /// Convolve interleaved `input` (same channel count as output)
    /// with this response. Output length is
    /// `input_frames + response_length - 1` frames: the reverb tail
    /// is included, as in the C++ convolver when it flushes.
    pub fn convolve(&self, input: &[f32], channels: usize) -> Vec<f32> {
        if channels == 0 || input.is_empty() {
            return Vec::new();
        }
        let in_frames = input.len() / channels;
        let out_frames = in_frames + self.length() - 1;
        let mut out = vec![0.0f32; out_frames * channels];
        for i in 0..in_frames {
            for ch in 0..channels {
                let x = input[i * channels + ch];
                if x == 0.0 {
                    continue;
                }
                for k in 0..self.length() {
                    out[(i + k) * channels + ch] += x * self.tap(k, ch);
                }
            }
        }
        out
    }

    /// Scale taps so total energy is 1 (per channel), keeping
    /// convolution loudness-neutral. Silent responses are unchanged.
    pub fn normalize_energy(&mut self) {
        for ch in 0..self.channels {
            let energy: f32 = (0..self.length()).map(|k| self.tap(k, ch).powi(2)).sum();
            if energy > 0.0 {
                let scale = 1.0 / energy.sqrt();
                for k in 0..self.length() {
                    self.taps[k * self.channels + ch] *= scale;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_rejects_bad_input() {
        assert!(ImpulseResponse::from_samples(vec![], 1, 48000.0).is_none());
        assert!(ImpulseResponse::from_samples(vec![1.0, 0.0, 0.5], 2, 48000.0).is_none());
        assert!(ImpulseResponse::from_samples(vec![f32::NAN], 1, 48000.0).is_none());
        assert!(ImpulseResponse::from_samples(vec![1.0], 1, 0.0).is_none());
    }

    #[test]
    fn identity_convolution_is_noop() {
        let ir = ImpulseResponse::identity(48000.0);
        assert_eq!(ir.convolve(&[0.5, -0.25, 1.0], 1), vec![0.5, -0.25, 1.0]);
    }

    #[test]
    fn echo_response_repeats_signal() {
        // Tap at delay 2 with gain 0.5.
        let ir = ImpulseResponse::from_samples(vec![1.0, 0.0, 0.5], 1, 48000.0).unwrap();
        let out = ir.convolve(&[1.0, 0.0, 0.0], 1);
        assert_eq!(out, vec![1.0, 0.0, 0.5, 0.0, 0.0]);
    }

    #[test]
    fn stereo_taps_apply_per_channel() {
        // Left: identity. Right: half gain.
        let ir = ImpulseResponse::from_samples(vec![1.0, 0.5], 2, 48000.0).unwrap();
        assert_eq!(ir.convolve(&[1.0, 1.0], 2), vec![1.0, 0.5]);
    }

    #[test]
    fn normalize_energy() {
        let mut ir = ImpulseResponse::from_samples(vec![3.0, 4.0], 1, 48000.0).unwrap();
        ir.normalize_energy();
        let e: f32 = ir.taps().iter().map(|t| t * t).sum();
        assert!((e - 1.0).abs() < 1e-6);
    }
}
