//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concept_check.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! C++ concept checking = template instantiation; Rust trait bounds do
//! this natively. Runtime analogues + witnesses provided.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/concept_check.h";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: C++ template concept instantiation replaced by Rust trait bounds/witnesses";
pub fn ignore_unused_variable_warning<T>(_t: &T) {}
pub fn ignore_unused2<T1,T2>(_a: &T1, _b: &T2) {}
pub fn ignore_unused3<T1,T2,T3>(_a: &T1, _b: &T2, _c: &T3) {}
pub fn ignore_unused4<T1,T2,T3,T4>(_a: &T1, _b: &T2, _c: &T3, _d: &T4) {}
pub fn ignore_unused5<T1,T2,T3,T4,T5>(_a: &T1, _b: &T2, _c: &T3, _d: &T4, _e: &T5) {}
pub fn ignore_unused6<T1,T2,T3,T4,T5,T6>(_a: &T1, _b: &T2, _c: &T3, _d: &T4, _e: &T5, _f: &T6) {}
/// Original `Concept::Constraints<Type>` instantiated by `checkConcept`.
pub trait Concept<Type> {
    const NAME: &'static str;
    fn constraints_hold(_value: &Type) -> bool { true }
}
pub fn check_concept<C, Type>(value: &Type) -> bool where C: Concept<Type> { C::constraints_hold(value) }
pub trait NullaryConcept { const NAME: &'static str; fn holds() -> bool { true } }
pub fn check_nullary_concept<C: NullaryConcept>() -> bool { C::holds() }
pub struct CopyConstructible;
impl<T: Clone> Concept<T> for CopyConstructible { const NAME: &'static str = "CopyConstructible"; }
pub struct DefaultConstructible;
impl<T: Default> Concept<T> for DefaultConstructible { const NAME: &'static str = "DefaultConstructible"; }
pub struct EqualityComparable;
impl<T: PartialEq> Concept<T> for EqualityComparable { const NAME: &'static str = "EqualityComparable"; }
pub struct LessThanComparable;
impl<T: PartialOrd> Concept<T> for LessThanComparable { const NAME: &'static str = "LessThanComparable"; }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks() {
        let x = 3i32;
        ignore_unused_variable_warning(&x);
        ignore_unused3(&x, &"a", &1.5f64);
        assert!(check_concept::<CopyConstructible, _>(&x));
        assert!(check_concept::<LessThanComparable, _>(&x));
    }
}
