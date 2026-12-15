//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/utility.h`.
//! Upstream commit: 7d892b4e. Constants, TI trait, LinComb/sign/sqr/Norm/Equal/diff/addDelta.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/utility.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 301;
/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const PI: f64 = 3.1415926535897932384626433832795;
pub const DEG2RAD: f64 = 0.01745329251994329576923690768488;
pub const RAD2DEG: f64 = 57.2957795130823208767981548141052;
/// Initialized to 0.000001 in utility.cpp (header comment says 1e-7).
pub const EPSILON: f64 = 0.000001;
pub const EPSILON2: f64 = 0.000001 * 0.000001;
pub const STREAM_BUFFER_SIZE: i32 = 10000;
pub const MAX_LEN_FILENAME: i32 = 255;

/// TI<T>: pass doubles/ints by value, everything else by reference.
/// In Rust this is the Copy bound; the trait marks the distinction.
pub trait Ti { type Arg; }
impl Ti for f64 { type Arg = f64; }
impl Ti for i32 { type Arg = i32; }

pub fn max(a: f64, b: f64) -> f64 { if b < a { a } else { b } }
pub fn min(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
pub fn lin_comb(alfa: f64, a: f64, beta: f64, b: f64) -> f64 {
    alfa * a + beta * b }
pub fn set_to_zero(arg: &mut f64) { *arg = 0.0; }
pub fn set_to_identity(arg: &mut f64) { *arg = 1.0; }
pub fn sign(arg: f64) -> f64 { if arg < 0.0 { -1.0 } else { 1.0 } }
pub fn sqr(arg: f64) -> f64 { arg * arg }
pub fn norm(arg: f64) -> f64 { arg.abs() }
pub fn equal(a: f64, b: f64, eps: f64) -> bool {
    let tmp = a - b;
    eps > tmp && tmp > -eps }
/// random: uniform in [-0.99, 0.99); posrandom: [0.001, 0.991).
/// Takes a unit-interval sample instead of calling rand().
pub fn random_from(unit: f64) -> f64 { 1.98 * unit - 0.99 }
pub fn pos_random_from(unit: f64) -> f64 { 0.001 + 0.99 * unit }
pub fn diff(a: f64, b: f64, dt: f64) -> f64 { (b - a) / dt }
pub fn add_delta(a: f64, da: f64, dt: f64) -> f64 { a + da * dt }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constants_and_helpers() {
        assert_eq!(EPSILON, 1e-6);
        assert!((DEG2RAD * RAD2DEG - 1.0).abs() < 1e-15);
        assert_eq!(sign(-0.0), 1.0);
        assert_eq!(sign(-1.0), -1.0);
        assert!(equal(1.0, 1.0 + 5e-7, EPSILON));
        assert_eq!(diff(1.0, 3.0, 2.0), 1.0);
        assert_eq!(add_delta(1.0, 2.0, 0.5), 2.0);
        assert_eq!(lin_comb(2.0, 3.0, 4.0, 5.0), 26.0);
    }
}
