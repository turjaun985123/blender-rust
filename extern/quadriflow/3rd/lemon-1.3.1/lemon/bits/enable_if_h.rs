//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/enable_if.h`.
//! Third-party: LEMON 1.3.1 (EGRES) / Boost enable_if (Boost Software
//! License 1.0) — see LEMON's LICENSE. SFINAE tag machinery; Rust has
//! no SFINAE, so conditionals become const-generic markers plus
//! trait-based selection with the same truth table.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/enable_if.h";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: C++ SFINAE enable_if/disable_if (incl. lazy variants) has no Rust equivalent; ported as const-generic markers and trait selection";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct True;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct False;
pub trait Condition { const VALUE: bool; }
impl Condition for True { const VALUE: bool = true; }
impl Condition for False { const VALUE: bool = false; }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConstBool<const B: bool>;
impl<const B: bool> Condition for ConstBool<B> { const VALUE: bool = B; }
pub type EnableIfC<const B: bool> = ConstBool<B>;
pub type DisableIfC<const B: bool> = ConstBool<B>;
/// `Wrap<T>`: holds a reference, used to defer deduction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wrap<'a, T> { pub value: &'a T }
impl<'a, T> Wrap<'a, T> { pub fn new(value: &'a T) -> Self { Self { value } } }
/// `dummy<T>`: ambiguity-avoiding tag constructible from an int.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dummy<const T: i32>(pub i32);
impl<const T: i32> Dummy<T> { pub fn new(v: i32) -> Self { Self(v) } }
/// `exists<T>`: always exposes `type = T`.
pub trait Exists { type Type; }
impl<T> Exists for Wrap<'_, T> { type Type = T; }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected { Enabled, Disabled }
pub fn enable_if<C: Condition>() -> Selected {
    if C::VALUE { Selected::Enabled } else { Selected::Disabled }
}
pub fn disable_if<C: Condition>() -> Selected {
    if C::VALUE { Selected::Disabled } else { Selected::Enabled }
}
pub const fn enable_if_c<const B: bool>() -> Selected {
    if B { Selected::Enabled } else { Selected::Disabled }
}
pub const fn disable_if_c<const B: bool>() -> Selected {
    if B { Selected::Disabled } else { Selected::Enabled }
}
/// Lazy variants: closure only invoked when the branch is selected.
pub fn lazy_enable_if<C: Condition, T>(make: impl FnOnce() -> T) -> Option<T> {
    if C::VALUE { Some(make()) } else { None }
}
pub fn lazy_disable_if<C: Condition, T>(make: impl FnOnce() -> T) -> Option<T> {
    if C::VALUE { None } else { Some(make()) }
}
pub const fn lazy_enable_if_c<const B: bool, T>(value: T) -> Option<T> {
    if B { Some(value) } else { None }
}
pub const fn lazy_disable_if_c<const B: bool, T>(value: T) -> Option<T> {
    if B { None } else { Some(value) }
}
/// Trait form: `EnableIf` implemented only for `True`, `DisableIf`
/// only for `False` — closest analogue of removing an overload.
pub trait EnableIf {}
impl EnableIf for True {}
pub trait DisableIf {}
impl DisableIf for False {}
#[cfg(test)]
mod tests {
    use super::*;
    fn needs_enabled<T: EnableIf>(_: T) {}
    fn needs_disabled<T: DisableIf>(_: T) {}
    #[test]
    fn truth_table() {
        assert!(True::VALUE && !False::VALUE);
        assert_eq!(enable_if::<True>(), Selected::Enabled);
        assert_eq!(enable_if::<False>(), Selected::Disabled);
        assert_eq!(disable_if::<True>(), Selected::Disabled);
        assert_eq!(disable_if::<False>(), Selected::Enabled);
        assert_eq!(enable_if_c::<true>(), Selected::Enabled);
        assert_eq!(disable_if_c::<true>(), Selected::Disabled);
        assert_eq!(lazy_enable_if::<True, _>(|| 3), Some(3));
        assert_eq!(lazy_enable_if::<False, _>(|| 3), None);
        assert_eq!(lazy_disable_if::<False, _>(|| 3), Some(3));
        assert_eq!(lazy_enable_if_c::<false, _>(3), None);
        assert_eq!(lazy_disable_if_c::<false, _>(3), Some(3));
        needs_enabled(True);
        needs_disabled(False);
        let v = 9;
        assert_eq!(*Wrap::new(&v).value, 9);
        assert_eq!(Dummy::<1>::new(0).0, 0);
    }
}
