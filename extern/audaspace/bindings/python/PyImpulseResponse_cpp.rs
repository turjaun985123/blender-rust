//! Python ImpulseResponse: built from a sound, used by the convolver.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyImpulseResponse.cpp` (140 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyImpulseResponse.cpp";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

/// Impulse response captured from a sound's samples (one channel deinterleaved
/// per entry of `channels` in the engine; mono analysis kept here).
#[derive(Debug, Clone, PartialEq)]
pub struct PyImpulseResponse { samples: Vec<f32>, rate: f64 }
impl PyImpulseResponse {
    pub fn from_sound(samples: Vec<f32>, rate: f64) -> Result<Self, String> {
        if samples.is_empty() { return Err("impulse response sound is empty".into()); }
        if !(rate > 0.0) { return Err("sample rate must be > 0".into()); }
        Ok(Self { samples, rate })
    }
    pub fn len(&self) -> usize { self.samples.len() }
    pub fn is_empty(&self) -> bool { self.samples.is_empty() }
    pub fn duration(&self) -> f64 { self.samples.len() as f64 / self.rate }
    pub fn peak(&self) -> f32 { self.samples.iter().copied().fold(0.0f32, |a, b| a.max(b.abs())) }
    pub fn energy(&self) -> f64 { self.samples.iter().map(|s| (*s as f64).powi(2)).sum() }
    /// Index of the direct-sound peak; convolution latency aligns to it.
    pub fn peak_index(&self) -> usize {
        self.samples.iter().enumerate()
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap()).map(|(i, _)| i).unwrap_or(0)
    }
    pub fn normalized(&self) -> Self {
        let peak = self.peak();
        if peak == 0.0 { return self.clone(); }
        Self { samples: self.samples.iter().map(|s| s / peak).collect(), rate: self.rate }
    }
    /// Trim trailing samples below `threshold_db` relative to the peak.
    pub fn trimmed(&self, threshold_db: f32) -> Self {
        let floor = self.peak() * 10f32.powf(threshold_db / 20.0);
        let end = self.samples.iter().rposition(|s| s.abs() >= floor)
            .map(|i| i + 1).unwrap_or(1);
        Self { samples: self.samples[..end].to_vec(), rate: self.rate }
    }
    /// Direct (non-FFT) convolution, the reference the FFT convolver matches.
    pub fn convolve(&self, input: &[f32]) -> Vec<f32> {
        if input.is_empty() { return Vec::new(); }
        let mut out = vec![0.0f32; input.len() + self.samples.len() - 1];
        for (i, &x) in input.iter().enumerate() {
            for (j, &h) in self.samples.iter().enumerate() { out[i + j] += x * h; }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn analysis_and_convolution() {
        let ir = PyImpulseResponse::from_sound(vec![0.0, 0.5, 0.25, 0.0], 48000.0).unwrap();
        assert_eq!(ir.peak_index(), 1);
        assert_eq!(ir.trimmed(-40.0).len(), 3);
        assert_eq!(ir.convolve(&[1.0, 0.0]), vec![0.0, 0.5, 0.25, 0.0, 0.0]);
        assert!(PyImpulseResponse::from_sound(vec![], 48000.0).is_err());
    }
}
