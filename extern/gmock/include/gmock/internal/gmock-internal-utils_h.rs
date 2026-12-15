//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/internal/gmock-internal-utils.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. Independent Rust re-expression: type-kind
//! classification, lossless arithmetic conversion, failure reporting,
//! container views, tuple apply, function-signature traits. The C++
//! compiler-warning pragmas and `GMOCK_KIND_OF_` macro have no Rust
//! counterpart and are represented as constants/traits.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "extern/gmock/include/gmock/internal/gmock-internal-utils.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 489;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: warning-pragma macros and wchar_t portability unported (no Rust counterpart)";

use std::fmt::Debug;
use std::rc::Rc;
use std::sync::Arc;

/// `GetRawPointer` for smart pointers: identity of the pointee, used by
/// pointer matchers. Rust: address as `usize` (no raw-pointer escape).
pub trait RawPointer {
    type Element: ?Sized;
    fn raw_pointer(&self) -> Option<usize>;
}
impl<T> RawPointer for Box<T> {
    type Element = T;
    fn raw_pointer(&self) -> Option<usize> { Some(&**self as *const T as usize) }
}
impl<T> RawPointer for Rc<T> {
    type Element = T;
    fn raw_pointer(&self) -> Option<usize> { Some(Rc::as_ptr(self) as usize) }
}
impl<T> RawPointer for Arc<T> {
    type Element = T;
    fn raw_pointer(&self) -> Option<usize> { Some(Arc::as_ptr(self) as usize) }
}
impl<T> RawPointer for Option<Box<T>> {
    type Element = T;
    fn raw_pointer(&self) -> Option<usize> {
        self.as_deref().map(|p| p as *const T as usize)
    }
}
impl<'a, T> RawPointer for &'a T {
    type Element = T;
    fn raw_pointer(&self) -> Option<usize> { Some(*self as *const T as usize) }
}

/// `enum TypeKind { kBool, kInteger, kFloatingPoint, kOther }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeKind {
    Bool,
    Integer,
    FloatingPoint,
    Other,
}

/// `KindOf<T>`: compile-time classification, as an associated const.
pub trait KindOf {
    const KIND: TypeKind;
}
impl KindOf for bool { const KIND: TypeKind = TypeKind::Bool; }
macro_rules! kind_int {
    ($($t:ty),*) => { $(impl KindOf for $t { const KIND: TypeKind = TypeKind::Integer; })* };
}
kind_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, char);
impl KindOf for f32 { const KIND: TypeKind = TypeKind::FloatingPoint; }
impl KindOf for f64 { const KIND: TypeKind = TypeKind::FloatingPoint; }
impl KindOf for String { const KIND: TypeKind = TypeKind::Other; }
impl<T> KindOf for Vec<T> { const KIND: TypeKind = TypeKind::Other; }
impl<T> KindOf for Option<T> { const KIND: TypeKind = TypeKind::Other; }

/// `LosslessArithmeticConvertible<From, To>`: true when every `From`
/// value is exactly representable in `To`. Modelled as a runtime check
/// on a value (the C++ trait is type-level; the value form is what
/// matcher code ultimately needs for a concrete argument).
pub trait LosslessConvert<To>: Sized {
    fn lossless_convert(self) -> Option<To>;
}
macro_rules! lossless_via_try {
    ($from:ty, $($to:ty),*) => { $(impl LosslessConvert<$to> for $from {
        fn lossless_convert(self) -> Option<$to> { <$to>::try_from(self).ok() }
    })* };
}
lossless_via_try!(i8, i16, i32, i64, i128, isize);
lossless_via_try!(i16, i32, i64, i128);
lossless_via_try!(i32, i64, i128);
lossless_via_try!(i64, i128);
lossless_via_try!(u8, u16, u32, u64, u128, usize, i16, i32, i64, i128);
lossless_via_try!(u16, u32, u64, u128, i32, i64, i128);
lossless_via_try!(u32, u64, u128, i64, i128);
lossless_via_try!(u64, u128, i128);
impl LosslessConvert<f64> for f32 {
    fn lossless_convert(self) -> Option<f64> { Some(f64::from(self)) }
}
impl LosslessConvert<f32> for f64 {
    fn lossless_convert(self) -> Option<f32> {
        let v = self as f32;
        if f64::from(v) == self || (self.is_nan() && v.is_nan()) { Some(v) } else { None }
    }
}
impl LosslessConvert<f64> for i32 {
    fn lossless_convert(self) -> Option<f64> { Some(f64::from(self)) }
}
impl LosslessConvert<f64> for i64 {
    fn lossless_convert(self) -> Option<f64> {
        let v = self as f64;
        if v as i64 == self { Some(v) } else { None }
    }
}

/// `FailureReporterInterface::FailureType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureType {
    /// `kExpect`: non-fatal failure.
    Expect,
    /// `kAssert`: fatal failure.
    Assert,
}

/// One reported failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub failure_type: FailureType,
    pub file: String,
    pub line: i32,
    pub message: String,
}

/// `FailureReporterInterface`.
pub trait FailureReporter {
    fn report_failure(&mut self, failure: Failure);
}

/// Collecting reporter (the default gtest-backed reporter lives in the
/// .cc file, outside this header).
#[derive(Clone, Debug, Default)]
pub struct CollectingFailureReporter {
    pub failures: Vec<Failure>,
}
impl FailureReporter for CollectingFailureReporter {
    fn report_failure(&mut self, failure: Failure) { self.failures.push(failure); }
}
impl CollectingFailureReporter {
    pub fn has_assert_failure(&self) -> bool {
        self.failures.iter().any(|f| f.failure_type == FailureType::Assert)
    }
}

/// `internal::Assert(condition, file, line, message)`.
pub fn assert_report<R: FailureReporter>(
    condition: bool, file: &str, line: i32, message: &str, reporter: &mut R,
) -> bool {
    if !condition {
        reporter.report_failure(Failure {
            failure_type: FailureType::Assert,
            file: file.to_owned(), line, message: message.to_owned(),
        });
    }
    condition
}
/// `internal::Expect(condition, file, line, message)`.
pub fn expect_report<R: FailureReporter>(
    condition: bool, file: &str, line: i32, message: &str, reporter: &mut R,
) -> bool {
    if !condition {
        reporter.report_failure(Failure {
            failure_type: FailureType::Expect,
            file: file.to_owned(), line, message: message.to_owned(),
        });
    }
    condition
}

/// `enum LogSeverity { kInfo = 0, kWarning = 1 }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogSeverity {
    Info = 0,
    Warning = 1,
}

/// `WithoutMatchers`: tag type whose values print without matcher
/// interpretation. Constructible only via [`get_without_matchers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WithoutMatchers {
    _private: (),
}
pub fn get_without_matchers() -> WithoutMatchers {
    WithoutMatchers { _private: () }
}

/// `Invalid<T>()`: unreachable placeholder; panics like the C++ assert.
pub fn invalid<T>() -> T {
    panic!("Invalid<T>() called: this code path must be unreachable");
}

/// `StlContainerView`: uniform view (reference or copy) over containers,
/// C arrays, and (pointer, size) pairs. Rust slices already unify the
/// first two; the pair form is [`container_view_from_parts`].
pub trait StlContainerView {
    type Element;
    fn view(&self) -> &[Self::Element];
    fn copy_view(&self) -> Vec<Self::Element>
    where Self::Element: Clone {
        self.view().to_vec()
    }
}
impl<T> StlContainerView for Vec<T> {
    type Element = T;
    fn view(&self) -> &[T] { self }
}
impl<T, const N: usize> StlContainerView for [T; N] {
    type Element = T;
    fn view(&self) -> &[T] { self }
}
impl<T> StlContainerView for [T] {
    type Element = T;
    fn view(&self) -> &[T] { self }
}
/// The `(ElementPointer, Size)` specialisation, as a checked slice.
pub fn container_view_from_parts<'a, T>(ptr: &'a [T], size: usize) -> &'a [T] {
    &ptr[..size.min(ptr.len())]
}

/// `RemoveConstFromKey<pair<const K, V>>::type == pair<K, V>`; Rust keys
/// are never const-qualified, so this is the identity on pairs.
pub type RemoveConstFromKey<K, V> = (K, V);

/// `Apply(f, tuple)` for the arities mock functions realistically use.
pub trait Apply<Args> {
    type Output;
    fn apply(self, args: Args) -> Self::Output;
}
impl<F: FnOnce() -> R, R> Apply<()> for F {
    type Output = R;
    fn apply(self, _args: ()) -> R { self() }
}
macro_rules! apply_tuple {
    ($($t:ident $i:tt),+) => {
        impl<F, R, $($t),+> Apply<($($t,)+)> for F
        where F: FnOnce($($t),+) -> R {
            type Output = R;
            fn apply(self, args: ($($t,)+)) -> R { self($(args.$i),+) }
        }
    };
}
apply_tuple!(A 0);
apply_tuple!(A 0, B 1);
apply_tuple!(A 0, B 1, C 2);
apply_tuple!(A 0, B 1, C 2, D 3);
apply_tuple!(A 0, B 1, C 2, D 3, E 4);
apply_tuple!(A 0, B 1, C 2, D 3, E 4, G 5);

/// `IgnoredValue`: placeholder result type for void mock functions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IgnoredValue;

/// `Function<R(Args...)>` traits: argument count and result type.
/// Rust function types cannot be decomposed generically, so the trait is
/// implemented for tuples of arguments paired with a result marker.
pub trait FunctionSignature {
    type ArgumentTuple;
    type Result;
    const ARGUMENT_COUNT: usize;
}
macro_rules! function_signature {
    ($n:expr; $($t:ident),*) => {
        impl<R, $($t),*> FunctionSignature for fn($($t),*) -> R {
            type ArgumentTuple = ($($t,)*);
            type Result = R;
            const ARGUMENT_COUNT: usize = $n;
        }
    };
}
function_signature!(0;);
function_signature!(1; A);
function_signature!(2; A, B);
function_signature!(3; A, B, C);
function_signature!(4; A, B, C, D);
function_signature!(5; A, B, C, D, E);
function_signature!(6; A, B, C, D, E, G);

/// Debug-print helper standing in for `PrintToString` plumbing here.
pub fn print_to_string<T: Debug>(value: &T) -> String {
    format!("{value:?}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinds_and_lossless() {
        assert_eq!(<bool as KindOf>::KIND, TypeKind::Bool);
        assert_eq!(<i32 as KindOf>::KIND, TypeKind::Integer);
        assert_eq!(<f64 as KindOf>::KIND, TypeKind::FloatingPoint);
        assert_eq!(LosslessConvert::<i64>::lossless_convert(7i32), Some(7));
        assert_eq!(LosslessConvert::<f64>::lossless_convert(i64::MAX), None);
    }
    #[test]
    fn reporter_and_apply() {
        let mut r = CollectingFailureReporter::default();
        assert!(!expect_report(false, "f.cc", 3, "nope", &mut r));
        assert!(assert_report(true, "f.cc", 4, "", &mut r));
        assert_eq!(r.failures.len(), 1);
        assert_eq!(Apply::apply(|a: i32, b: i32| a + b, (2, 3)), 5);
        assert_eq!(<fn(i32, bool) -> i32 as FunctionSignature>::ARGUMENT_COUNT, 2);
    }
}
