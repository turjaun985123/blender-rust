//! MantaFlow general utilities (`general.h`): errors, timing, math helpers.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/general.h";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written";
use std::fmt;
use std::time::{Duration, Instant};
pub type Real = f32;
/// Upstream `IndexInt`.
pub type IndexInt = i64;
/// Upstream `Error` exception: message-carrying error type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
impl Error { pub fn new(msg: impl Into<String>) -> Self { Self(msg.into()) } }
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for Error {}
pub type MantaResult<T> = Result<T, Error>;
/// Global debug verbosity (upstream `gDebugLevel`, defined in general.cpp).
pub static DEBUG_LEVEL: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(1);
pub fn debug_level() -> i32 { DEBUG_LEVEL.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_debug_level(level: i32) {
    DEBUG_LEVEL.store(level, std::sync::atomic::Ordering::Relaxed);
}
/// Upstream `_chklevel`: true when current verbosity reaches `level`.
pub fn chk_level(level: i32) -> bool { debug_level() >= level }
/// Upstream `updateQtGui` hook: no GUI in this port, kept as a no-op sink.
pub fn update_qt_gui(_full: bool, _frame: i32, _time: f32, _cur_plugin: &str) {}
/// Upstream `MuTime`: wall-clock timer with accumulated elapsed time.
#[derive(Clone, Debug)]
pub struct MuTime { start: Option<Instant>, accumulated: Duration }
impl Default for MuTime { fn default() -> Self { Self::new() } }
impl MuTime {
    pub fn new() -> Self { Self { start: None, accumulated: Duration::ZERO } }
    pub fn get(&mut self) { self.start = Some(Instant::now()); }
    pub fn update(&mut self) -> MuTime {
        if let Some(s) = self.start.take() { self.accumulated += s.elapsed(); }
        self.clone()
    }
    pub fn elapsed_seconds(&self) -> f64 {
        let live = self.start.map(|s| s.elapsed()).unwrap_or(Duration::ZERO);
        (self.accumulated + live).as_secs_f64()
    }
    pub fn reset(&mut self) { self.start = None; self.accumulated = Duration::ZERO; }
    pub fn to_string(&self) -> String { format!("{:.3}s", self.elapsed_seconds()) }
}
impl fmt::Display for MuTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
pub fn square<T: Copy + std::ops::Mul<Output = T>>(a: T) -> T { a * a }
pub fn cubed<T: Copy + std::ops::Mul<Output = T>>(a: T) -> T { a * a * a }
pub fn clamp<T: PartialOrd>(val: T, vmin: T, vmax: T) -> T {
    if val < vmin { vmin } else if val > vmax { vmax } else { val }
}
/// Non-negative modulo (upstream `nmod`): result has the sign of `b`.
pub fn nmod_i32(a: i32, b: i32) -> i32 {
    if b == 0 { return 0; }
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r }
}
pub fn nmod_f32(a: f32, b: f32) -> f32 {
    if b == 0.0 { return 0.0; }
    let r = a % b;
    if r != 0.0 && ((r < 0.0) != (b < 0.0)) { r + b } else { r }
}
pub fn nmod_f64(a: f64, b: f64) -> f64 {
    if b == 0.0 { return 0.0; }
    let r = a % b;
    if r != 0.0 && ((r < 0.0) != (b < 0.0)) { r + b } else { r }
}
/// Division returning zero for a zero denominator (upstream `safeDivide`).
pub fn safe_divide_i32(a: i32, b: i32) -> i32 { if b == 0 { 0 } else { a / b } }
pub fn safe_divide_f32(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a / b } }
pub fn safe_divide_f64(a: f64, b: f64) -> f64 { if b == 0.0 { 0.0 } else { a / b } }
/// Upstream `c_isnan`.
pub fn c_isnan(c: f32) -> bool { c.is_nan() }
/// In-place ascending sorts (upstream `sort` overloads for 2/3/4 values).
pub fn sort2<T: PartialOrd>(a: &mut T, b: &mut T) {
    if *b < *a { std::mem::swap(a, b); }
}
pub fn sort3<T: PartialOrd>(a: &mut T, b: &mut T, c: &mut T) {
    sort2(a, b); sort2(b, c); sort2(a, b);
}
pub fn sort4<T: PartialOrd>(a: &mut T, b: &mut T, c: &mut T, d: &mut T) {
    sort2(a, b); sort2(c, d); sort2(a, c); sort2(b, d); sort2(b, c);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        assert_eq!(square(3), 9);
        assert_eq!(cubed(2.0f32), 8.0);
        assert_eq!(clamp(5, 0, 3), 3);
        assert_eq!(nmod_i32(-1, 4), 3);
        assert_eq!(nmod_f32(-0.5, 2.0), 1.5);
        assert_eq!(safe_divide_f32(1.0, 0.0), 0.0);
        assert!(c_isnan(f32::NAN));
        let (mut a, mut b, mut c, mut d) = (4, 1, 3, 2);
        sort4(&mut a, &mut b, &mut c, &mut d);
        assert_eq!((a, b, c, d), (1, 2, 3, 4));
        let (mut x, mut y, mut z) = (3, 1, 2);
        sort3(&mut x, &mut y, &mut z);
        assert_eq!((x, y, z), (1, 2, 3));
    }
    #[test]
    fn timer_and_error() {
        let mut t = MuTime::new();
        t.get();
        assert!(t.update().elapsed_seconds() >= 0.0);
        assert_eq!(Error::new("boom").to_string(), "boom");
    }
}
