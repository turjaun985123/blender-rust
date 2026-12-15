//! Rust port of upstream Blender file `extern/audaspace/include/fx/ButterworthCalculator.h`.
//!
//! The ButterworthCalculator class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/ButterworthCalculator.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};

/// Dynamic IIR coefficient calculator (fx/IDynamicIIRFilterCalculator.h).
pub trait IDynamicIIRFilterCalculator: Send + Sync {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>);
}
pub type CalculatorHandle = Arc<dyn IDynamicIIRFilterCalculator>;


/// Second-order Butterworth lowpass biquad coefficients (RBJ, Q = 1/sqrt(2)).
pub fn butterworth_coefficients(rate: f64, frequency: f64) -> (Vec<f32>, Vec<f32>) { lowpass_coefficients(rate, frequency, std::f64::consts::FRAC_1_SQRT_2) }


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

/// `ButterworthCalculator` (upstream bases: IDynamicIIRFilterCalculator).
#[derive(Clone)]
pub struct ButterworthCalculator {
    pub frequency: f32,
}
impl ButterworthCalculator {
    pub fn new(frequency: f32) -> Self {
        Self {
                    frequency: frequency.clamp(1.0, 96000.0),
                }
    }
    pub fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>) {
        let (bb, aa) = butterworth_coefficients(rate, self.frequency as f64); *b = bb; *a = aa;
    }
}
impl Default for ButterworthCalculator {
    fn default() -> Self {
        Self {
            frequency: 440.0,
        }
    }
}

impl IDynamicIIRFilterCalculator for ButterworthCalculator {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>) { ButterworthCalculator::recalculate_coefficients(self, rate, b, a) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = ButterworthCalculator::new(440.0);
    }
}
