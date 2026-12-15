//! Rust port of `extern/audaspace/src/respec/JOSResampleReaderCoeffMedium.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/JOSResampleReaderCoeffMedium.cpp";
pub const ORIGINAL_LINES: u32 = 2320;
pub const STATUS: &str = "written-partial: exact upstream coefficient table not embedded; coefficients regenerated from sinc/Kaiser formula, values may differ in last bits";

/// Medium-quality JOS (Julius O. Smith) resampling filter parameters.
/// Upstream this file is almost entirely a precomputed coefficient table:
/// sinc filter, Nz=42, L=500, cutoff freq=0.916636, Kaiser window B=12
/// (see filter_design.py). Here coefficients are regenerated analytically.
pub const LEN_MEDIUM: usize = 21000; // L * Nz
pub const L_MEDIUM: usize = 500;
pub const NZ_MEDIUM: f64 = 42.0;
pub const FREQ_MEDIUM: f64 = 0.916636;
pub const KAISER_B_MEDIUM: f64 = 12.0;
/// Modified Bessel function I0 via its power series (for Kaiser window).
pub fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0; let mut term = 1.0; let y = x * x / 4.0;
    for k in 1..60 { term *= y / ((k * k) as f64); sum += term; if term < 1e-18 * sum { break; } }
    sum
}
pub fn kaiser(x: f64, beta: f64) -> f64 { // x in [-1,1]
    if x.abs() > 1.0 { return 0.0; }
    bessel_i0(beta * (1.0 - x * x).sqrt()) / bessel_i0(beta)
}
pub fn sinc(x: f64) -> f64 { if x.abs() < 1e-12 { 1.0 } else { (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) } }
/// Coefficient i (0..=LEN_MEDIUM): freq*sinc(freq*i/L) windowed by Kaiser.
pub fn coeff_medium(i: usize) -> f32 {
    if i > LEN_MEDIUM { return 0.0; }
    let t = i as f64 / L_MEDIUM as f64; // in input samples, 0..Nz
    let x = t / NZ_MEDIUM; // 0..1 across half-window
    (FREQ_MEDIUM * sinc(FREQ_MEDIUM * t) * kaiser(x, KAISER_B_MEDIUM)) as f32
}
pub fn coeff_table_medium() -> Vec<f32> { (0..=LEN_MEDIUM).map(coeff_medium).collect() }
/// Interpolated coefficient at fractional table position (linear).
pub fn coeff_medium_interp(pos: f64) -> f32 {
    if pos <= 0.0 { return coeff_medium(0); }
    if pos >= LEN_MEDIUM as f64 { return coeff_medium(LEN_MEDIUM); }
    let i = pos.floor() as usize; let f = (pos - i as f64) as f32;
    coeff_medium(i) * (1.0 - f) + coeff_medium(i + 1) * f
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn peak_and_decay(){ assert!((coeff_medium(0)-FREQ_MEDIUM as f32).abs()<1e-6); assert!(coeff_medium(LEN_MEDIUM).abs()<0.01); assert_eq!(coeff_table_medium().len(),LEN_MEDIUM+1); }
 #[test] fn kaiser_ends(){ assert!((kaiser(0.0,12.0)-1.0).abs()<1e-12); assert!(kaiser(1.0,12.0)>0.0 && kaiser(1.0,12.0)<0.01); } }
