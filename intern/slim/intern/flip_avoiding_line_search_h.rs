//! Declaration of the flip-avoiding bisection line search used by
//! SLIM, after "Bijective Parameterization with Free Boundaries"
//! (Smith & Schaefer 2015). Definition is included from
//! `flip_avoiding_line_search.cpp` (see the matching `_cpp` file).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/flip_avoiding_line_search.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Failure of a SLIM operation (upstream `SlimFailedException`, thrown
/// e.g. when a quadratic root is non-finite); here a plain error type
/// instead of an exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlimFailedException;

impl std::fmt::Display for SlimFailedException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Slim operation failed")
    }
}
impl std::error::Error for SlimFailedException {}

/// Moves `cur_v` (#V×2, flip-free) towards `dst_v` (#V×2, possibly
/// flipped) for triangle faces `f` (#F×3): first caps the step at
/// 80% of the smallest step that would degenerate a triangle, then
/// bisects until `energy` decreases. `cur_energy` may be `-1.0` when
/// unknown, in which case `energy(cur_v)` is evaluated. Returns the
/// energy at the new `cur_v`.
pub trait FlipAvoidingLineSearch {
    fn flip_avoiding_line_search(
        f: &[[usize; 3]],
        cur_v: &mut [[f64; 2]],
        dst_v: &[[f64; 2]],
        energy: &mut dyn FnMut(&[[f64; 2]]) -> f64,
        cur_energy: f64,
    ) -> Result<f64, SlimFailedException>;
}
