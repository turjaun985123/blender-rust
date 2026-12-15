//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-matchers.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. The original (5.6k lines, mostly C++
//! template machinery) defines `Matcher<T>`, polymorphic matchers, and
//! the full matcher catalogue. This port implements the core protocol
//! and the catalogue's semantics in idiomatic Rust: comparison, string,
//! floating-point (ULP-based, as upstream), logic, container
//! (ordered/unordered/subset/superset/pointwise/sorted), pair/key,
//! optional/pointer/pointee, and predicate matchers, with
//! describe/negation/explain behaviour.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock-matchers.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5624;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: MatchesRegex/ContainsRegex, WhenDynamicCastTo, Field/Property reflection, FieldsAre, VariantWith, WhenBase64Unescaped, Args tuple matchers, UniversalPrint and MatcherCast SFINAE unported";

use std::fmt::Debug;
use std::rc::Rc;

/// `MatchResultListener`: collects explanation text; `is_interested`
/// mirrors whether anyone will read it.
#[derive(Clone, Debug, Default)]
pub struct MatchResultListener {
    buffer: String,
    interested: bool,
}
impl MatchResultListener {
    pub fn new() -> Self {
        Self { buffer: String::new(), interested: true }
    }
    pub fn uninterested() -> Self {
        Self { buffer: String::new(), interested: false }
    }
    pub fn is_interested(&self) -> bool { self.interested }
    pub fn stream(&mut self) -> &mut String { &mut self.buffer }
    pub fn str(&self) -> &str { &self.buffer }
    pub fn clear(&mut self) { self.buffer.clear(); }
}
impl std::fmt::Write for MatchResultListener {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        if self.interested { self.buffer.push_str(s); }
        Ok(())
    }
}

/// `StringMatchResultListener`.
pub type StringMatchResultListener = MatchResultListener;

/// `MatcherInterface<T>`.
pub trait MatcherInterface<T> {
    fn match_and_explain(&self, value: &T, listener: &mut MatchResultListener) -> bool;
    fn describe_to(&self) -> String;
    fn describe_negation_to(&self) -> String {
        format!("not ({})", self.describe_to())
    }
}

/// `Matcher<T>`: cheaply cloneable handle to a matcher implementation.
pub struct Matcher<T> {
    inner: Rc<dyn MatcherInterface<T>>,
}
impl<T> Clone for Matcher<T> {
    fn clone(&self) -> Self { Self { inner: Rc::clone(&self.inner) } }
}
impl<T> Matcher<T> {
    pub fn new<M: MatcherInterface<T> + 'static>(m: M) -> Self {
        Self { inner: Rc::new(m) }
    }
    pub fn matches(&self, value: &T) -> bool {
        self.inner.match_and_explain(value, &mut MatchResultListener::uninterested())
    }
    pub fn match_and_explain(&self, value: &T, listener: &mut MatchResultListener) -> bool {
        self.inner.match_and_explain(value, listener)
    }
    pub fn describe_to(&self) -> String { self.inner.describe_to() }
    pub fn describe_negation_to(&self) -> String { self.inner.describe_negation_to() }
    /// `MatcherCast<U>`: adapt a matcher on `U` to values convertible to
    /// `U` (the SFINAE-guarded C++ casts become an explicit conversion).
    pub fn cast<U: 'static, F: Fn(&T) -> U + 'static>(self, f: F) -> Matcher<T> {
        struct Cast<T, U, F> { m: Matcher<U>, f: F, _t: std::marker::PhantomData<T> }
        impl<T, U, F: Fn(&T) -> U> MatcherInterface<T> for Cast<T, U, F> {
            fn match_and_explain(&self, v: &T, l: &mut MatchResultListener) -> bool {
                self.m.match_and_explain(&(self.f)(v), l)
            }
            fn describe_to(&self) -> String { self.m.describe_to() }
            fn describe_negation_to(&self) -> String { self.m.describe_negation_to() }
        }
        Matcher::new(Cast { m: self, f, _t: std::marker::PhantomData })
    }
}

/// Closure-backed matcher (the `MATCHER` macro's generated class).
pub struct FnMatcher<F> {
    pub description: String,
    pub negation: String,
    pub f: F,
}
impl<T, F: Fn(&T, &mut MatchResultListener) -> bool> MatcherInterface<T> for FnMatcher<F> {
    fn match_and_explain(&self, v: &T, l: &mut MatchResultListener) -> bool {
        (self.f)(v, l)
    }
    fn describe_to(&self) -> String { self.description.clone() }
    fn describe_negation_to(&self) -> String { self.negation.clone() }
}
pub fn matcher_fn<T: 'static, F: Fn(&T, &mut MatchResultListener) -> bool + 'static>(
    description: &str, negation: &str, f: F,
) -> Matcher<T> {
    Matcher::new(FnMatcher {
        description: description.to_owned(),
        negation: negation.to_owned(),
        f,
    })
}

/// Polymorphic matcher protocol: one impl, many value types.
pub trait PolymorphicMatcherImpl<T> {
    fn match_and_explain(&self, value: &T, listener: &mut MatchResultListener) -> bool;
    fn describe_to(&self) -> String;
    fn describe_negation_to(&self) -> String {
        format!("not ({})", self.describe_to())
    }
}
/// `PolymorphicMatcher<M>` / `MakePolymorphicMatcher`.
pub struct PolymorphicMatcher<M>(pub M);
impl<M, T> PolymorphicMatcher<M>
where
    M: PolymorphicMatcherImpl<T> + 'static,
    T: 'static,
{
    pub fn into_matcher(self) -> Matcher<T> {
        struct Wrap<M, T>(M, std::marker::PhantomData<T>);
        impl<M: PolymorphicMatcherImpl<T>, T> MatcherInterface<T> for Wrap<M, T> {
            fn match_and_explain(&self, v: &T, l: &mut MatchResultListener) -> bool {
                self.0.match_and_explain(v, l)
            }
            fn describe_to(&self) -> String { self.0.describe_to() }
            fn describe_negation_to(&self) -> String { self.0.describe_negation_to() }
        }
        Matcher::new(Wrap(self.0, std::marker::PhantomData))
    }
}

/// `AnythingMatcher` — the `_` matcher.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnythingMatcher;
impl<T> PolymorphicMatcherImpl<T> for AnythingMatcher {
    fn match_and_explain(&self, _v: &T, _l: &mut MatchResultListener) -> bool { true }
    fn describe_to(&self) -> String { "is anything".to_owned() }
    fn describe_negation_to(&self) -> String { "never matches".to_owned() }
}
/// `_` / `A<T>()` / `An<T>()`.
pub fn anything<T: 'static>() -> Matcher<T> {
    PolymorphicMatcher(AnythingMatcher).into_matcher()
}
pub fn a<T: 'static>() -> Matcher<T> { anything() }
pub fn an<T: 'static>() -> Matcher<T> { anything() }

/// `IsNullMatcher` / `NotNullMatcher` over `Option`.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsNullMatcher;
impl<T> PolymorphicMatcherImpl<Option<T>> for IsNullMatcher {
    fn match_and_explain(&self, v: &Option<T>, _l: &mut MatchResultListener) -> bool {
        v.is_none()
    }
    fn describe_to(&self) -> String { "is NULL".to_owned() }
    fn describe_negation_to(&self) -> String { "isn't NULL".to_owned() }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct NotNullMatcher;
impl<T> PolymorphicMatcherImpl<Option<T>> for NotNullMatcher {
    fn match_and_explain(&self, v: &Option<T>, _l: &mut MatchResultListener) -> bool {
        v.is_some()
    }
    fn describe_to(&self) -> String { "isn't NULL".to_owned() }
    fn describe_negation_to(&self) -> String { "is NULL".to_owned() }
}
pub fn is_null<T: 'static>() -> Matcher<Option<T>> {
    PolymorphicMatcher(IsNullMatcher).into_matcher()
}
pub fn not_null<T: 'static>() -> Matcher<Option<T>> {
    PolymorphicMatcher(NotNullMatcher).into_matcher()
}

/// `Ref(x)`: matches only the very same object (address identity).
pub fn ref_matches<T>(expected: &T, actual: &T) -> bool {
    std::ptr::eq(expected, actual)
}

fn comparison<T, F>(expected: T, op: &'static str, neg: &'static str, f: F) -> Matcher<T>
where
    T: Debug + 'static,
    F: Fn(&T, &T) -> bool + 'static,
{
    matcher_fn(
        &format!("{op} {expected:?}"),
        &format!("{neg} {expected:?}"),
        move |v: &T, _l| f(v, &expected),
    )
}
/// `Eq` / `Ne` / `Lt` / `Gt` / `Le` / `Ge` with a bound value.
pub fn eq<T: PartialEq + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "is equal to", "isn't equal to", |v, e| v == e)
}
pub fn ne<T: PartialEq + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "isn't equal to", "is equal to", |v, e| v != e)
}
pub fn lt<T: PartialOrd + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "is < ", "is >= ", |v, e| v < e)
}
pub fn gt<T: PartialOrd + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "is > ", "is <= ", |v, e| v > e)
}
pub fn le<T: PartialOrd + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "is <= ", "is > ", |v, e| v <= e)
}
pub fn ge<T: PartialOrd + Debug + 'static>(e: T) -> Matcher<T> {
    comparison(e, "is >= ", "is < ", |v, e| v >= e)
}

/// Two-argument (pair) forms `Eq()` etc. for `Pointwise`.
pub fn eq2<T: PartialEq + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first is equal to second", "first isn't equal to second",
               |p: &(T, T), _l| p.0 == p.1)
}
pub fn ne2<T: PartialEq + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first isn't equal to second", "first is equal to second",
               |p: &(T, T), _l| p.0 != p.1)
}
pub fn lt2<T: PartialOrd + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first is < second", "first is >= second", |p: &(T, T), _l| p.0 < p.1)
}
pub fn gt2<T: PartialOrd + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first is > second", "first is <= second", |p: &(T, T), _l| p.0 > p.1)
}
pub fn le2<T: PartialOrd + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first is <= second", "first is > second", |p: &(T, T), _l| p.0 <= p.1)
}
pub fn ge2<T: PartialOrd + Debug + 'static>() -> Matcher<(T, T)> {
    matcher_fn("first is >= second", "first is < second", |p: &(T, T), _l| p.0 >= p.1)
}

/// Floating-point traits for the ULP-based equality matchers.
pub trait FloatKind: Copy + Debug + PartialOrd + 'static {
    fn is_nan(self) -> bool;
    fn sign_negative(self) -> bool;
    /// Monotonic integer ordering of the bit pattern (sign-magnitude
    /// adjusted), as in upstream `FloatingPoint::bits`.
    fn ordered_bits(self) -> i64;
    fn abs_diff(self, other: Self) -> f64;
    fn to_f64(self) -> f64;
}
impl FloatKind for f32 {
    fn is_nan(self) -> bool { self.is_nan() }
    fn sign_negative(self) -> bool { self.is_sign_negative() }
    fn ordered_bits(self) -> i64 {
        let b = self.to_bits() as i32;
        i64::from(if b < 0 { i32::MIN - b } else { b })
    }
    fn abs_diff(self, other: Self) -> f64 { f64::from((self - other).abs()) }
    fn to_f64(self) -> f64 { f64::from(self) }
}
impl FloatKind for f64 {
    fn is_nan(self) -> bool { self.is_nan() }
    fn sign_negative(self) -> bool { self.is_sign_negative() }
    fn ordered_bits(self) -> i64 {
        let b = self.to_bits() as i64;
        if b < 0 { i64::MIN - b } else { b }
    }
    fn abs_diff(self, other: Self) -> f64 { (self - other).abs() }
    fn to_f64(self) -> f64 { self }
}

/// Upstream default: 4 ULPs.
pub const MAX_ULPS: i64 = 4;

fn float_eq_impl<F: FloatKind>(expected: F, nan_sensitive: bool, max_abs_error: Option<f64>)
    -> Matcher<F>
{
    let desc = format!("is approximately {expected:?}");
    matcher_fn(&desc, &format!("isn't approximately {expected:?}"),
        move |v: &F, _l| {
            if v.is_nan() || expected.is_nan() {
                return nan_sensitive && v.is_nan() && expected.is_nan();
            }
            if let Some(err) = max_abs_error {
                return v.abs_diff(expected) <= err;
            }
            if v.sign_negative() != expected.sign_negative() {
                // +0/-0 are equal upstream despite differing signs.
                return v.to_f64() == 0.0 && expected.to_f64() == 0.0;
            }
            (v.ordered_bits() - expected.ordered_bits()).abs() <= MAX_ULPS
        })
}
/// `DoubleEq` / `FloatEq` (NaN never matches), `NanSensitive*` (NaN
/// matches NaN), `*Near` (absolute error bound).
pub fn double_eq(e: f64) -> Matcher<f64> { float_eq_impl(e, false, None) }
pub fn float_eq(e: f32) -> Matcher<f32> { float_eq_impl(e, false, None) }
pub fn nan_sensitive_double_eq(e: f64) -> Matcher<f64> { float_eq_impl(e, true, None) }
pub fn nan_sensitive_float_eq(e: f32) -> Matcher<f32> { float_eq_impl(e, true, None) }
pub fn double_near(e: f64, max_abs_error: f64) -> Matcher<f64> {
    float_eq_impl(e, false, Some(max_abs_error))
}
pub fn float_near(e: f32, max_abs_error: f32) -> Matcher<f32> {
    float_eq_impl(e, false, Some(f64::from(max_abs_error)))
}
pub fn nan_sensitive_double_near(e: f64, max_abs_error: f64) -> Matcher<f64> {
    float_eq_impl(e, true, Some(max_abs_error))
}
pub fn nan_sensitive_float_near(e: f32, max_abs_error: f32) -> Matcher<f32> {
    float_eq_impl(e, true, Some(f64::from(max_abs_error)))
}
/// `IsNan`.
pub fn is_nan<F: FloatKind>() -> Matcher<F> {
    matcher_fn("is NaN", "isn't NaN", |v: &F, _l| v.is_nan())
}

/// Case-insensitive string equality incl. embedded NULs, as upstream
/// (`CaseInsensitiveStringEquals` recurses past NULs; Rust strings
/// compare whole, so this is plain ASCII case folding).
pub fn case_insensitive_string_equals(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn str_matcher<T, F>(desc: String, neg: String, f: F) -> Matcher<T>
where
    T: AsRef<str> + 'static,
    F: Fn(&str) -> bool + 'static,
{
    matcher_fn(&desc, &neg, move |v: &T, _l| f(v.as_ref()))
}
/// `StrEq` / `StrNe` / `StrCaseEq` / `StrCaseNe`.
pub fn str_eq<T: AsRef<str> + 'static>(e: &str) -> Matcher<T> {
    let e = e.to_owned();
    str_matcher(format!("is equal to {e:?}"), format!("isn't equal to {e:?}"),
                move |s| s == e)
}
pub fn str_ne<T: AsRef<str> + 'static>(e: &str) -> Matcher<T> {
    let e = e.to_owned();
    str_matcher(format!("isn't equal to {e:?}"), format!("is equal to {e:?}"),
                move |s| s != e)
}
pub fn str_case_eq<T: AsRef<str> + 'static>(e: &str) -> Matcher<T> {
    let e = e.to_owned();
    str_matcher(format!("is equal to {e:?} (ignoring case)"),
                format!("isn't equal to {e:?} (ignoring case)"),
                move |s| case_insensitive_string_equals(s, &e))
}
pub fn str_case_ne<T: AsRef<str> + 'static>(e: &str) -> Matcher<T> {
    let e = e.to_owned();
    str_matcher(format!("isn't equal to {e:?} (ignoring case)"),
                format!("is equal to {e:?} (ignoring case)"),
                move |s| !case_insensitive_string_equals(s, &e))
}
/// `HasSubstr` / `StartsWith` / `EndsWith`.
pub fn has_substr<T: AsRef<str> + 'static>(sub: &str) -> Matcher<T> {
    let sub = sub.to_owned();
    str_matcher(format!("has substring {sub:?}"),
                format!("doesn't have substring {sub:?}"),
                move |s| s.contains(&sub))
}
pub fn starts_with<T: AsRef<str> + 'static>(prefix: &str) -> Matcher<T> {
    let p = prefix.to_owned();
    str_matcher(format!("starts with {p:?}"), format!("doesn't start with {p:?}"),
                move |s| s.starts_with(&p))
}
pub fn ends_with<T: AsRef<str> + 'static>(suffix: &str) -> Matcher<T> {
    let p = suffix.to_owned();
    str_matcher(format!("ends with {p:?}"), format!("doesn't end with {p:?}"),
                move |s| s.ends_with(&p))
}

/// `Not(m)`.
pub fn not<T: 'static>(m: Matcher<T>) -> Matcher<T> {
    let desc = m.describe_negation_to();
    let neg = m.describe_to();
    matcher_fn(&desc, &neg, move |v: &T, l| !m.match_and_explain(v, l))
}
/// `AllOf(...)` / `AnyOf(...)` over a list (variadic in C++).
pub fn all_of<T: 'static>(ms: Vec<Matcher<T>>) -> Matcher<T> {
    let desc = ms.iter().map(|m| m.describe_to()).collect::<Vec<_>>().join(" and ");
    matcher_fn(&format!("({desc})"), "not all of the matchers match",
        move |v: &T, l| ms.iter().all(|m| m.match_and_explain(v, l)))
}
pub fn any_of<T: 'static>(ms: Vec<Matcher<T>>) -> Matcher<T> {
    let desc = ms.iter().map(|m| m.describe_to()).collect::<Vec<_>>().join(" or ");
    matcher_fn(&format!("({desc})"), "none of the matchers match",
        move |v: &T, l| ms.iter().any(|m| m.match_and_explain(v, l)))
}
/// `AllOfArray` / `AnyOfArray`: matchers built from values via `Eq`.
pub fn all_of_array<T: PartialEq + Debug + Clone + 'static>(values: &[T]) -> Matcher<T> {
    all_of(values.iter().cloned().map(eq).collect())
}
pub fn any_of_array<T: PartialEq + Debug + Clone + 'static>(values: &[T]) -> Matcher<T> {
    any_of(values.iter().cloned().map(eq).collect())
}
/// `Truly(predicate)`.
pub fn truly<T: 'static, F: Fn(&T) -> bool + 'static>(pred: F) -> Matcher<T> {
    matcher_fn("satisfies the given predicate",
               "doesn't satisfy the given predicate",
               move |v: &T, _l| pred(v))
}
/// `ResultOf(f, m)`: apply `f`, match the result with `m`.
pub fn result_of<T: 'static, U: 'static, F: Fn(&T) -> U + 'static>(
    f: F, m: Matcher<U>,
) -> Matcher<T> {
    let desc = format!("result {} ", m.describe_to());
    matcher_fn(&desc, "result doesn't match",
               move |v: &T, l| m.match_and_explain(&f(v), l))
}
/// `Conditional` internal matcher: pick branch by a boolean.
pub fn conditional<T: 'static>(
    condition: bool, if_true: Matcher<T>, if_false: Matcher<T>,
) -> Matcher<T> {
    if condition { if_true } else { if_false }
}

/// `SizeIs(m)` / `SizeIs(n)` over containers.
pub fn size_is<T: 'static>(size_matcher: Matcher<usize>) -> Matcher<Vec<T>> {
    let desc = format!("size {}", size_matcher.describe_to());
    matcher_fn(&desc, "size doesn't match",
               move |v: &Vec<T>, l| size_matcher.match_and_explain(&v.len(), l))
}
pub fn size_is_eq<T: 'static>(n: usize) -> Matcher<Vec<T>> {
    size_is(eq(n))
}
/// `BeginEndDistanceIs(m)`: same, over a slice length.
pub fn begin_end_distance_is<T: 'static>(m: Matcher<usize>) -> Matcher<Vec<T>> {
    size_is(m)
}

/// `Each(m)` / `Contains(m)` / `Contains(m).Times(n)` core.
pub fn each<T: 'static>(m: Matcher<T>) -> Matcher<Vec<T>> {
    let desc = format!("each element {}", m.describe_to());
    matcher_fn(&desc, "some element doesn't match", move |v: &Vec<T>, l| {
        v.iter().all(|e| m.match_and_explain(e, l))
    })
}
pub fn contains<T: 'static>(m: Matcher<T>) -> Matcher<Vec<T>> {
    let desc = format!("contains an element that {}", m.describe_to());
    matcher_fn(&desc, "contains no matching element", move |v: &Vec<T>, l| {
        v.iter().any(|e| m.match_and_explain(e, l))
    })
}
pub fn contains_times<T: 'static>(m: Matcher<T>, times: usize) -> Matcher<Vec<T>> {
    let desc = format!("contains {times} element(s) that {}", m.describe_to());
    matcher_fn(&desc, "contains a different number of matching elements",
        move |v: &Vec<T>, _l| {
            v.iter().filter(|e| m.matches(e)).count() == times
        })
}

/// `ElementsAre(m...)`: exact length, element-wise.
pub fn elements_are<T: 'static>(ms: Vec<Matcher<T>>) -> Matcher<Vec<T>> {
    let desc = format!("has {} element(s) that match", ms.len());
    matcher_fn(&desc, "elements don't match", move |v: &Vec<T>, l| {
        v.len() == ms.len()
            && v.iter().zip(&ms).all(|(e, m)| m.match_and_explain(e, l))
    })
}
/// `ElementsAreArray(values)`: element-wise `Eq`.
pub fn elements_are_array<T: PartialEq + Debug + Clone + 'static>(
    values: &[T],
) -> Matcher<Vec<T>> {
    elements_are(values.iter().cloned().map(eq).collect())
}

/// Bipartite matching by backtracking (upstream uses a match matrix;
/// same accept/reject semantics).
fn unordered_match<T>(values: &[T], ms: &[Matcher<T>], used: &mut [bool], i: usize) -> bool {
    if i == ms.len() {
        return true;
    }
    for j in 0..values.len() {
        if !used[j] && ms[i].matches(&values[j]) {
            used[j] = true;
            if unordered_match(values, ms, used, i + 1) {
                return true;
            }
            used[j] = false;
        }
    }
    false
}
/// `UnorderedElementsAre(m...)`.
pub fn unordered_elements_are<T: 'static>(ms: Vec<Matcher<T>>) -> Matcher<Vec<T>> {
    let desc = format!("has {} element(s) that match in any order", ms.len());
    matcher_fn(&desc, "elements don't match in any order", move |v: &Vec<T>, _l| {
        v.len() == ms.len()
            && unordered_match(v, &ms, &mut vec![false; v.len()], 0)
    })
}
pub fn unordered_elements_are_array<T: PartialEq + Debug + Clone + 'static>(
    values: &[T],
) -> Matcher<Vec<T>> {
    unordered_elements_are(values.iter().cloned().map(eq).collect())
}
/// `IsSubsetOf(values)` / `IsSupersetOf(values)`.
pub fn is_subset_of<T: PartialEq + Debug + Clone + 'static>(
    values: &[T],
) -> Matcher<Vec<T>> {
    let ms: Vec<Matcher<T>> = values.iter().cloned().map(eq).collect();
    matcher_fn("is a subset of the given values", "isn't a subset",
        move |v: &Vec<T>, _l| {
            // Every actual element must match a distinct expected value.
            let mut used = vec![false; ms.len()];
            v.len() <= ms.len() && v.iter().all(|e| {
                ms.iter().enumerate().any(|(j, m)| {
                    if !used[j] && m.matches(e) { used[j] = true; true }
                    else { false }
                })
            })
        })
                    })
                }
        })
}
pub fn is_superset_of<T: PartialEq + Debug + Clone + 'static>(
    values: &[T],
) -> Matcher<Vec<T>> {
    let ms: Vec<Matcher<T>> = values.iter().cloned().map(eq).collect();
    matcher_fn("is a superset of the given values", "isn't a superset",
        move |v: &Vec<T>, _l| {
            v.len() >= ms.len()
                && unordered_match(v, &ms, &mut vec![false; v.len()], 0)
        })
}
/// `ContainerEq(container)`.
pub fn container_eq<T: PartialEq + Debug + Clone + 'static>(
    expected: Vec<T>,
) -> Matcher<Vec<T>> {
    let desc = format!("is equal to {expected:?}");
    matcher_fn(&desc, "isn't equal to the container",
               move |v: &Vec<T>, _l| *v == expected)
}
/// `WhenSorted(m)` / `WhenSortedBy(comparator, m)`.
pub fn when_sorted<T: Ord + Clone + 'static>(m: Matcher<Vec<T>>) -> Matcher<Vec<T>> {
    matcher_fn("when sorted, matches", "when sorted, doesn't match",
        move |v: &Vec<T>, l| {
            let mut sorted = v.clone();
            sorted.sort();
            m.match_and_explain(&sorted, l)
        })
}
pub fn when_sorted_by<T: Clone + 'static, F: Fn(&T, &T) -> std::cmp::Ordering + 'static>(
    cmp: F, m: Matcher<Vec<T>>,
) -> Matcher<Vec<T>> {
    matcher_fn("when sorted by the comparator, matches",
               "when sorted by the comparator, doesn't match",
        move |v: &Vec<T>, l| {
            let mut sorted = v.clone();
            sorted.sort_by(&cmp);
            m.match_and_explain(&sorted, l)
        })
}
/// `Pointwise(pair_matcher, rhs)`.
pub fn pointwise<A: Clone + 'static, B: Clone + 'static>(
    pair_matcher: Matcher<(A, B)>, rhs: Vec<B>,
) -> Matcher<Vec<A>> {
    matcher_fn("elements pairwise match the given values",
               "elements don't pairwise match",
        move |v: &Vec<A>, l| {
            v.len() == rhs.len()
                && v.iter().zip(&rhs).all(|(a, b)| {
                    pair_matcher.match_and_explain(&(a.clone(), b.clone()), l)
                })
        })
}

/// `Key(m)` / `Pair(m1, m2)` over map-entry pairs.
pub fn key<K: 'static, V: 'static>(m: Matcher<K>) -> Matcher<(K, V)> {
    let desc = format!("key {}", m.describe_to());
    matcher_fn(&desc, "key doesn't match",
               move |p: &(K, V), l| m.match_and_explain(&p.0, l))
}
pub fn pair<K: 'static, V: 'static>(
    first: Matcher<K>, second: Matcher<V>,
) -> Matcher<(K, V)> {
    let desc = format!("({} , {})", first.describe_to(), second.describe_to());
    matcher_fn(&desc, "pair doesn't match", move |p: &(K, V), l| {
        first.match_and_explain(&p.0, l) && second.match_and_explain(&p.1, l)
    })
}

/// `Optional(m)`: matches `Some` whose value matches `m`.
pub fn optional<T: 'static>(m: Matcher<T>) -> Matcher<Option<T>> {
    let desc = format!("has a value that {}", m.describe_to());
    matcher_fn(&desc, "has no matching value", move |v: &Option<T>, l| {
        v.as_ref().is_some_and(|inner| m.match_and_explain(inner, l))
    })
}
/// `Pointee(m)` over `Box` and over `Option<Box>`.
pub fn pointee<T: 'static>(m: Matcher<T>) -> Matcher<Box<T>> {
    let desc = format!("points to a value that {}", m.describe_to());
    matcher_fn(&desc, "points to a non-matching value",
               move |v: &Box<T>, l| m.match_and_explain(v, l))
}
pub fn pointer<T: 'static>(m: Matcher<T>) -> Matcher<Option<T>> {
    optional(m)
}

/// `DescribeMatcher(m, negation)`.
pub fn describe_matcher<T>(m: &Matcher<T>, negation: bool) -> String {
    if negation { m.describe_negation_to() } else { m.describe_to() }
}
/// `Matches(m)`: matcher as a predicate.
pub fn matches<T>(m: Matcher<T>) -> impl Fn(&T) -> bool {
    move |v| m.matches(v)
}
/// `Value(value, m)`.
pub fn value<T>(v: &T, m: &Matcher<T>) -> bool {
    m.matches(v)
}
/// `ExplainMatchResult(m, value, listener)`.
pub fn explain_match_result<T>(
    m: &Matcher<T>, v: &T, listener: &mut MatchResultListener,
) -> bool {
    m.match_and_explain(v, listener)
}
/// `PrintIfNotEmpty(explanation, os)`.
pub fn print_if_not_empty(explanation: &str, out: &mut String) {
    if !explanation.is_empty() {
        out.push_str(", ");
        out.push_str(explanation);
    }
}
/// `IsReadableTypeName`: short names, or names without template noise.
pub fn is_readable_type_name(type_name: &str) -> bool {
    type_name.len() <= 20
        || (!type_name.contains('<') && !type_name.contains("::"))
}
/// `AllArgs(m)` is the identity on the argument-tuple matcher.
pub fn all_args<T>(m: Matcher<T>) -> Matcher<T> {
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparisons_and_logic() {
        assert!(eq(3).matches(&3));
        assert!(!ne(3).matches(&3));
        assert!(all_of(vec![gt(1), lt(5)]).matches(&3));
        assert!(any_of(vec![eq(1), eq(3)]).matches(&3));
        assert!(not(eq(1)).matches(&2));
        assert!(anything::<i32>().matches(&9));
        assert!(is_null::<i32>().matches(&None));
    }
    #[test]
    fn strings_and_floats() {
        assert!(str_eq::<String>("hi").matches(&"hi".to_string()));
        assert!(str_case_eq::<String>("Hi").matches(&"hI".to_string()));
        assert!(has_substr::<String>("ell").matches(&"hello".to_string()));
        assert!(double_eq(1.0).matches(&1.0));
        assert!(!double_eq(f64::NAN).matches(&f64::NAN));
        assert!(nan_sensitive_double_eq(f64::NAN).matches(&f64::NAN));
        assert!(double_near(1.0, 0.1).matches(&1.05));
        assert!(is_nan::<f64>().matches(&f64::NAN));
    }
    #[test]
    fn containers() {
        assert!(elements_are(vec![eq(1), gt(1)]).matches(&vec![1, 2]));
        assert!(unordered_elements_are(vec![eq(2), eq(1)]).matches(&vec![1, 2]));
        assert!(!unordered_elements_are(vec![eq(2), eq(2)]).matches(&vec![1, 2]));
        assert!(contains(eq(2)).matches(&vec![1, 2]));
        assert!(each(gt(0)).matches(&vec![1, 2]));
        assert!(size_is_eq::<i32>(2).matches(&vec![1, 2]));
        assert!(is_subset_of(&[1, 2, 3]).matches(&vec![3, 1]));
        assert!(is_superset_of(&[1]).matches(&vec![1, 2]));
        assert!(when_sorted(elements_are(vec![eq(1), eq(2)]))
            .matches(&vec![2, 1]));
        assert!(pointwise(eq2::<i32>(), vec![1, 2]).matches(&vec![1, 2]));
        assert!(optional(eq(3)).matches(&Some(3)));
        assert!(key::<i32, &str>(eq(1)).matches(&(1, "a")));
    }
}
