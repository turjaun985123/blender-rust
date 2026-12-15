//! Rust port of upstream Blender file `extern/audaspace/include/fx/IDynamicIIRFilterCalculator.h`.
//!
//! The IDynamicIIRFilterCalculator interface.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/IDynamicIIRFilterCalculator.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};


/// RBJ lowpass biquad coefficients.
pub fn lowpass_coefficients(rate: f64, frequency: f64, q: f64) -> (Vec<f32>, Vec<f32>) {
    let f = frequency.clamp(10.0, rate * 0.49);
    let w = 2.0 * std::f64::consts::PI * f / rate;
    let alpha = w.sin() / (2.0 * q.max(0.1));
    let cos = w.cos();
    let b0 = (1.0 - cos) / 2.0; let b1 = 1.0 - cos; let b2 = (1.0 - cos) / 2.0;
    let a0 = 1.0 + alpha; let a1 = -2.0 * cos; let a2 = 1.0 - alpha;
    (vec![(b0/a0) as f32, (b1/a0) as f32, (b2/a0) as f32], vec![1.0, (a1/a0) as f32, (a2/a0) as f32])
}


/// RBJ highpass biquad coefficients.
pub fn highpass_coefficients(rate: f64, frequency: f64, q: f64) -> (Vec<f32>, Vec<f32>) {
    let f = frequency.clamp(10.0, rate * 0.49);
    let w = 2.0 * std::f64::consts::PI * f / rate;
    let alpha = w.sin() / (2.0 * q.max(0.1));
    let cos = w.cos();
    let b0 = (1.0 + cos) / 2.0; let b1 = -(1.0 + cos); let b2 = (1.0 + cos) / 2.0;
    let a0 = 1.0 + alpha; let a1 = -2.0 * cos; let a2 = 1.0 - alpha;
    (vec![(b0/a0) as f32, (b1/a0) as f32, (b2/a0) as f32], vec![1.0, (a1/a0) as f32, (a2/a0) as f32])
}

/// `IDynamicIIRFilterCalculator` interface (upstream pure-virtual class).
pub trait IDynamicIIRFilterCalculator: Send {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>);
}
pub type CalculatorHandle = Arc<dyn IDynamicIIRFilterCalculator + Send + Sync>;

/// Biquad coefficient calculator (Butterworth/lowpass/highpass).
#[derive(Debug, Clone, Copy)]
pub struct BiquadCalculator { pub frequency: f32, pub q: f32, pub highpass: bool }
impl BiquadCalculator {
    pub fn butterworth(frequency: f32) -> Self { Self { frequency, q: std::f32::consts::FRAC_1_SQRT_2, highpass: false } }
    pub fn lowpass(frequency: f32, q: f32) -> Self { Self { frequency, q, highpass: false } }
    pub fn highpass(frequency: f32, q: f32) -> Self { Self { frequency, q, highpass: true } }
}
impl IDynamicIIRFilterCalculator for BiquadCalculator {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>) {
        let (bb, aa) = if self.highpass { highpass_coefficients(rate, self.frequency as f64, self.q as f64) } else { lowpass_coefficients(rate, self.frequency as f64, self.q as f64) };
        *b = bb; *a = aa;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biquad_coefficients_normalized() {
        let calc = BiquadCalculator::butterworth(1000.0);
        let (mut b, mut a) = (Vec::new(), Vec::new());
        calc.recalculate_coefficients(48000.0, &mut b, &mut a);
        assert_eq!(b.len(), 3);
        assert!((a[0] - 1.0).abs() < 1e-6);
    }
}
