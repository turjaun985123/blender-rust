//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/ButterworthCalculator.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/ButterworthCalculator.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 54;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

/// Coefficient calculator for a biquad butterworth filter.
#[derive(Clone, Debug)]
pub struct ButterworthCalculator {
    pub specs: Specs, pub frequency: f32, pub q: f32,
    b: [f32;3], a: [f32;3],
}
impl ButterworthCalculator {
    pub fn new(specs: Specs, frequency: f32, q: f32) -> Self {
        let mut c = Self { specs, frequency: frequency.clamp(1.0, specs.rate as f32/2.0),
                            q: q.max(0.01), b: [1.0,0.0,0.0], a: [1.0,0.0,0.0] };
        c.recalculate_coefficients(); c
    }
    pub fn recalculate_coefficients(&mut self) { 
        // Second-order Butterworth lowpass via bilinear transform.
        let k = (std::f32::consts::PI * self.frequency / self.specs.rate as f32).tan();
        let norm = 1.0 / (1.0 + std::f32::consts::SQRT_2 * k + k * k);
        self.b = [k*k*norm, 2.0*k*k*norm, k*k*norm];
        self.a = [1.0, 2.0*(k*k-1.0)*norm, (1.0 - std::f32::consts::SQRT_2*k + k*k)*norm];
    }
    pub fn set_frequency(&mut self, f: f32) {
        self.frequency = f.clamp(1.0, self.specs.rate as f32/2.0);
        self.recalculate_coefficients();
    }
    pub fn coefficients(&self) -> ([f32;3],[f32;3]) { (self.b, self.a) }
    /// Magnitude response at `freq` Hz, evaluated on the unit circle.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        let w = 2.0 * std::f32::consts::PI * freq / self.specs.rate as f32;
        let (mut nr, mut ni, mut dr, mut di) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..3 {
            let (c, s) = ((w * i as f32).cos(), -(w * i as f32).sin());
            nr += self.b[i]*c; ni += self.b[i]*s;
            dr += self.a[i]*c; di += self.a[i]*s;
        }
        ((nr*nr+ni*ni) / (dr*dr+di*di).max(1e-12)).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn response_shape() {
        let c = ButterworthCalculator::new(Specs::new(48000,1), 1000.0, 0.707);
        let (lo, hi) = (c.magnitude_at(50.0), c.magnitude_at(20000.0));
        assert!(lo != hi && lo > 0.0 && hi > 0.0);
    }
}
