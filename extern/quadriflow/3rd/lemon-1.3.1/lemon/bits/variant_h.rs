//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/variant.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original: compile-time type-list variant over raw aligned storage.
//! Rust enums are the native form; BiVariant + fixed-arity variants and
//! a type-indexed map (VariantTypeMap) are provided without unsafe.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/variant.h";
pub const ORIGINAL_LINES: u32 = 494;
pub const STATUS: &str = "written-partial: variadic type-list/CTMax/raw-storage machinery replaced by enums up to arity 4";
use std::any::{Any, TypeId};
use std::collections::HashMap;
/// Compile-time max (original CTMax) as const fn.
pub const fn ct_max(a: usize, b: usize) -> usize { if a > b { a } else { b } }
pub const fn ct_max3(a: usize, b: usize, c: usize) -> usize { ct_max(ct_max(a, b), c) }
/// Storage size/alignment a variant of A,B would need (original Size).
pub const fn variant_size<A, B>() -> usize { ct_max(std::mem::size_of::<A>(), std::mem::size_of::<B>()) }
pub const fn variant_align<A, B>() -> usize { ct_max(std::mem::align_of::<A>(), std::mem::align_of::<B>()) }

/// Two-type variant (original BiVariant).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BiVariant<A, B> { First(A), Second(B) }
impl<A, B> BiVariant<A, B> {
    pub fn index(&self) -> usize { match self { Self::First(_) => 0, Self::Second(_) => 1 } }
    pub fn is_first(&self) -> bool { matches!(self, Self::First(_)) }
    pub fn is_second(&self) -> bool { matches!(self, Self::Second(_)) }
    pub fn first(&self) -> Option<&A> { match self { Self::First(a) => Some(a), _ => None } }
    pub fn second(&self) -> Option<&B> { match self { Self::Second(b) => Some(b), _ => None } }
    pub fn into_first(self) -> Option<A> { match self { Self::First(a) => Some(a), _ => None } }
    pub fn into_second(self) -> Option<B> { match self { Self::Second(b) => Some(b), _ => None } }
    /// Visitor dispatch (original Mapper/Get machinery).
    pub fn visit<R>(&self, fa: impl FnOnce(&A) -> R, fb: impl FnOnce(&B) -> R) -> R {
        match self { Self::First(a) => fa(a), Self::Second(b) => fb(b) }
    }
    pub fn map_first<C>(self, f: impl FnOnce(A) -> C) -> BiVariant<C, B> {
        match self { Self::First(a) => BiVariant::First(f(a)), Self::Second(b) => BiVariant::Second(b) }
    }
    pub fn map_second<C>(self, f: impl FnOnce(B) -> C) -> BiVariant<A, C> {
        match self { Self::First(a) => BiVariant::First(a), Self::Second(b) => BiVariant::Second(f(b)) }
    }
}
/// Three- and four-type variants (original Variant<T...> instances).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Variant3<A, B, C> { First(A), Second(B), Third(C) }
impl<A, B, C> Variant3<A, B, C> {
    pub fn index(&self) -> usize { match self { Self::First(_) => 0, Self::Second(_) => 1, Self::Third(_) => 2 } }
    pub fn visit<R>(&self, fa: impl FnOnce(&A) -> R, fb: impl FnOnce(&B) -> R, fc: impl FnOnce(&C) -> R) -> R {
        match self { Self::First(a) => fa(a), Self::Second(b) => fb(b), Self::Third(c) => fc(c) }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Variant4<A, B, C, D> { First(A), Second(B), Third(C), Fourth(D) }
impl<A, B, C, D> Variant4<A, B, C, D> {
    pub fn index(&self) -> usize {
        match self { Self::First(_) => 0, Self::Second(_) => 1, Self::Third(_) => 2, Self::Fourth(_) => 3 }
    }
}
/// Type-indexed heterogeneous map (original VariantTypeMap).
#[derive(Default)]
pub struct VariantTypeMap { map: HashMap<TypeId, Box<dyn Any>> }
impl VariantTypeMap {
    pub fn new() -> Self { Self::default() }
    pub fn insert<T: Any>(&mut self, value: T) -> Option<T> {
        self.map.insert(TypeId::of::<T>(), Box::new(value))
            .and_then(|b| b.downcast::<T>().ok().map(|b| *b))
    }
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.map.get(&TypeId::of::<T>()).and_then(|b| b.downcast_ref::<T>())
    }
    pub fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.map.get_mut(&TypeId::of::<T>()).and_then(|b| b.downcast_mut::<T>())
    }
    pub fn contains<T: Any>(&self) -> bool { self.map.contains_key(&TypeId::of::<T>()) }
    pub fn remove<T: Any>(&mut self) -> Option<T> {
        self.map.remove(&TypeId::of::<T>()).and_then(|b| b.downcast::<T>().ok().map(|b| *b))
    }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn clear(&mut self) { self.map.clear(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_ops() {
        let v: BiVariant<i32, String> = BiVariant::Second("x".into());
        assert_eq!(v.index(), 1);
        assert_eq!(v.visit(|a| a.to_string(), |b| b.clone()), "x");
        assert_eq!(v.map_second(|s| s.len()), BiVariant::Second(1usize));
        assert_eq!(ct_max3(1, 9, 4), 9);
        let mut m = VariantTypeMap::new();
        m.insert(42i32); m.insert("hi".to_string());
        assert_eq!(m.get::<i32>(), Some(&42));
        assert_eq!(m.remove::<i32>(), Some(42));
        assert!(!m.contains::<i32>());
    }
}
