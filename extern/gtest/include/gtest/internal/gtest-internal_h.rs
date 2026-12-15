//! Rust port of `extern/gtest/include/gtest/internal/gtest-internal.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Core internal machinery: floating-point bit inspection, edit distance
//! for "did you mean" suggestions, test factories, code locations, the
//! deterministic `Random`, and name generation for parameterized tests.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-internal.h";
pub const ORIGINAL_LINES: u32 = 1521;
pub const STATUS: &str = "written-partial: C++ template metaprogramming (FlatTuple/NativeArray/TypeParameterizedTest instantiations), registration macros, and protobuf MessageLite printing unported";

use std::fmt;

/// `internal::IgnoredValue`: sink absorbing any streamed value.
#[derive(Clone, Copy, Debug, Default)]
pub struct IgnoredValue;
impl<T: fmt::Display> std::ops::Shl<T> for IgnoredValue {
    type Output = Self;
    fn shl(self, _rhs: T) -> Self { self }
}

/// Exception thrown on fatal failure when exceptions are enabled
/// (`GoogleTestFailureException`).
#[derive(Clone, Debug)]
pub struct GoogleTestFailureException { pub message: String }
impl fmt::Display for GoogleTestFailureException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for GoogleTestFailureException {}

/// Edit operation kinds from the original `EditType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditType { Match, Add, Remove, Replace }

/// Levenshtein edit distance (`internal::edit_distance`), used to suggest
/// near-miss flag/test names. Case-insensitive when `ignore_case`.
pub fn edit_distance(a: &str, b: &str, ignore_case: bool) -> usize {
    let norm = |s: &str| -> Vec<char> {
        s.chars().map(|c| if ignore_case { c.to_ascii_lowercase() } else { c }).collect()
    };
    let (a, b) = (norm(a), norm(b));
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let subst = prev[j] + usize::from(ca != cb);
            cur.push(subst.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Closest candidate within `max_distance`, if any (suggestion helper).
pub fn closest_match<'a>(name: &str, candidates: &[&'a str], max_distance: usize)
    -> Option<&'a str>
{
    candidates.iter().copied()
        .map(|c| (edit_distance(name, c, true), c))
        .filter(|(d, _)| *d <= max_distance)
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

/// `FloatingPoint<T>` bit-level inspection for ULP comparisons.
pub trait FloatingPointBits: Copy {
    type Bits: Copy + Into<u64>;
    fn to_bits(self) -> Self::Bits;
    fn exponent_bits() -> u32;
    fn fraction_bits() -> u32;
    fn sign_bit_mask() -> u64;
    fn is_nan(self) -> bool;
    fn is_inf(self) -> bool;
    /// Distance in ULPs between two values (original `DistanceBetweenNumber`
    /// via the sign-magnitude ordering trick).
    fn ulp_distance(self, other: Self) -> u64 {
        let ordered = |v: Self| -> i64 {
            let bits: u64 = v.to_bits().into();
            let magnitude = (bits & !Self::sign_bit_mask()) as i64;
            if bits & Self::sign_bit_mask() != 0 { -magnitude } else { magnitude }
        };
        ordered(self).abs_diff(ordered(other))
    }
    /// Almost-equal within `max_ulps` (original `AlmostEquals`).
    fn almost_equals(self, other: Self, max_ulps: u64) -> bool {
        if self.is_nan() || other.is_nan() { return false; }
        self.ulp_distance(other) <= max_ulps
    }
}
impl FloatingPointBits for f32 {
    type Bits = u32;
    fn to_bits(self) -> u32 { f32::to_bits(self) }
    fn exponent_bits() -> u32 { 8 }
    fn fraction_bits() -> u32 { 23 }
    fn sign_bit_mask() -> u64 { 1 << 31 }
    fn is_nan(self) -> bool { f32::is_nan(self) }
    fn is_inf(self) -> bool { f32::is_infinite(self) }
}
impl FloatingPointBits for f64 {
    type Bits = u64;
    fn to_bits(self) -> u64 { f64::to_bits(self) }
    fn exponent_bits() -> u32 { 11 }
    fn fraction_bits() -> u32 { 52 }
    fn sign_bit_mask() -> u64 { 1 << 63 }
    fn is_nan(self) -> bool { f64::is_nan(self) }
    fn is_inf(self) -> bool { f64::is_infinite(self) }
}
pub type Float = f32;
pub type Double = f64;

/// `TypeId`: identity of a type, here its `TypeId` hash value.
pub fn type_id<T: 'static>() -> std::any::TypeId { std::any::TypeId::of::<T>() }

/// `CodeLocation`: file/line of a test definition or assertion.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CodeLocation {
    pub file: String,
    pub line: i32,
}
impl CodeLocation {
    pub fn new(file: impl Into<String>, line: i32) -> Self {
        Self { file: file.into(), line }
    }
    pub fn unknown() -> Self { Self::new("", -1) }
    pub fn is_known(&self) -> bool { self.line >= 0 && !self.file.is_empty() }
}
impl fmt::Display for CodeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_known() { write!(f, "{}:{}", self.file, self.line) }
        else { f.write_str("<unknown>") }
    }
}

/// `TestFactoryBase`/`TestFactoryImpl`: creates a fresh test instance.
pub trait TestFactoryBase {
    fn create_test(&self) -> Box<dyn FnMut()>;
}
pub struct TestFactoryImpl<F: Fn() -> Box<dyn FnMut()>> { factory: F }
impl<F: Fn() -> Box<dyn FnMut()>> TestFactoryImpl<F> {
    pub fn new(factory: F) -> Self { Self { factory } }
}
impl<F: Fn() -> Box<dyn FnMut()>> TestFactoryBase for TestFactoryImpl<F> {
    fn create_test(&self) -> Box<dyn FnMut()> { (self.factory)() }
}

pub type SetUpTestSuiteFunc = fn();
pub type TearDownTestSuiteFunc = fn();

/// `ConstCharPtr`: nullable C string wrapper with value equality.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstCharPtr(pub Option<&'static str>);
impl PartialEq for ConstCharPtr {
    fn eq(&self, other: &Self) -> bool { self.0 == other.0 }
}
impl Eq for ConstCharPtr {}
impl ConstCharPtr {
    pub fn as_str(&self) -> &str { self.0.unwrap_or("") }
}

/// `TrueWithString`: boolean plus explanation, for predicate assertions.
#[derive(Clone, Debug)]
pub struct TrueWithString {
    pub value: bool,
    pub explanation: String,
}
impl TrueWithString {
    pub fn new(value: bool, explanation: impl Into<String>) -> Self {
        Self { value, explanation: explanation.into() }
    }
}

/// Deterministic PRNG (`internal::Random`): linear congruential generator
/// with the same constants, so shuffling is reproducible from a seed.
#[derive(Clone, Debug)]
pub struct Random { state: u32 }
impl Random {
    pub const MAX_RANGE: u32 = 1 << 31;
    pub fn new(seed: u32) -> Self {
        // Original reseeds 0 to 1 (LCG fixed point avoidance).
        Self { state: if seed == 0 { 1 } else { seed } }
    }
    pub fn reseed(&mut self, seed: u32) { *self = Self::new(seed); }
    /// Next value in `[0, range)`; `range` must be in `1..=MAX_RANGE`.
    pub fn generate(&mut self, range: u32) -> u32 {
        assert!((1..=Self::MAX_RANGE).contains(&range));
        self.state = self.state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        ((self.state >> 16) & 0x7fff) % range
    }
}

/// `DefaultNameGenerator`: names parameterized instantiations by index.
pub fn default_param_name(index: usize) -> String { index.to_string() }
/// Sanitises a generated name to `[A-Za-z0-9_]` (original replaces other
/// characters with `_` and prefixes a leading digit).
pub fn sanitize_test_name(name: &str) -> String {
    let mut out: String = name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if out.is_empty() { out.push('_'); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_distance_and_suggestions() {
        assert_eq!(edit_distance("kitten", "sitting", false), 3);
        assert_eq!(edit_distance("Test", "test", true), 0);
        assert_eq!(closest_match("colour", &["color", "size"], 2), Some("color"));
    }
    #[test]
    fn floating_point_ulps() {
        assert!(1.0f64.almost_equals(1.0 + f64::EPSILON, 4));
        assert!(!f64::NAN.almost_equals(f64::NAN, 4));
        assert_eq!(0.0f32.ulp_distance(-0.0f32), 0);
    }
    #[test]
    fn random_is_deterministic() {
        let (mut a, mut b) = (Random::new(42), Random::new(42));
        for _ in 0..16 { assert_eq!(a.generate(100), b.generate(100)); }
        assert_eq!(sanitize_test_name("1 a-b"), "_1_a_b");
    }
}
