//! Rust port of `extern/gtest/include/gtest/internal/gtest-type-util.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Original: compile-time type lists for typed tests. Rust expresses these
//! with tuples/macros; runtime name lists serve the registration code.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-type-util.h";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written";

use std::any::type_name;
use std::marker::PhantomData;

/// Sentinel `internal::None` marking an empty/absent type list element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct NoneType;

/// A type list, implemented for tuples up to 8 elements (the original
/// generated lists up to 50 via macros; tuple arity is the Rust analogue).
pub trait TypeList {
    const LEN: usize;
    fn type_names() -> Vec<&'static str>;
    fn is_empty() -> bool { Self::LEN == 0 }
}

macro_rules! count_idents {
    ($($t:ident),+) => { <[()]>::len(&[$(count_idents!(@unit $t)),+]) };
    (@unit $t:ident) => { () };
}
macro_rules! impl_type_list {
    () => {
        impl TypeList for () {
            const LEN: usize = 0;
            fn type_names() -> Vec<&'static str> { Vec::new() }
        }
    };
    ($($t:ident),+) => {
        impl<$($t: 'static),+> TypeList for ($($t,)+) {
            const LEN: usize = count_idents!($($t),+);
            fn type_names() -> Vec<&'static str> { vec![$(type_name::<$t>()),+] }
        }
    };
}
impl_type_list!();
impl_type_list!(A);
impl_type_list!(A, B);
impl_type_list!(A, B, C);
impl_type_list!(A, B, C, D);
impl_type_list!(A, B, C, D, E);
impl_type_list!(A, B, C, D, E, F);
impl_type_list!(A, B, C, D, E, F, G);
impl_type_list!(A, B, C, D, E, F, G, H);

/// `ProxyTypeList<Ts...>`: wrapper distinguishing a list from a single type.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProxyTypeList<T: ?Sized>(PhantomData<T>);
impl<T: TypeList> ProxyTypeList<T> {
    pub fn len() -> usize { T::LEN }
    pub fn type_names() -> Vec<&'static str> { T::type_names() }
}

/// Marker trait mirroring `is_proxy_type_list`.
pub trait IsProxyTypeList { const VALUE: bool; }
impl<T: ?Sized> IsProxyTypeList for ProxyTypeList<T> { const VALUE: bool = true; }
impl IsProxyTypeList for NoneType { const VALUE: bool = false; }

/// `TemplateSel<Template>::Bind<T>` analogue: binds a factory to a type.
pub struct TemplateSel<F, T> { pub factory: F, _marker: PhantomData<T> }
impl<F, T> TemplateSel<F, T> {
    pub fn bind(factory: F) -> Self { Self { factory, _marker: PhantomData } }
}
impl<F: Fn() -> T, T> TemplateSel<F, T> {
    pub fn create(&self) -> T { (self.factory)() }
}

/// `GetTypeName<T>()`: short human-readable type name (paths stripped).
pub fn get_type_name<T: ?Sized>() -> String {
    let full = type_name::<T>();
    let mut out = String::new();
    let mut segment = String::new();
    for ch in full.chars() {
        match ch {
            ':' => segment.clear(),
            '<' | '>' | ',' | ' ' => {
                out.push_str(&segment); segment.clear(); out.push(ch);
            }
            _ => segment.push(ch),
        }
    }
    out.push_str(&segment);
    out
}

/// `CanonicalizeForStdLibVersioning`: normalise version-dependent names.
pub fn canonicalize_for_std_lib_versioning(name: &str) -> String {
    name.replace("::__1::", "::")
        .replace("std::basic_string<char>", "std::string")
        .replace("alloc::string::String", "String")
        .replace("alloc::vec::Vec", "Vec")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_lists_and_names() {
        assert_eq!(<() as TypeList>::LEN, 0);
        assert_eq!(<(u8, u16, u32) as TypeList>::LEN, 3);
        assert_eq!(ProxyTypeList::<(u8,)>::type_names().len(), 1);
        assert!(<ProxyTypeList<(u8,)> as IsProxyTypeList>::VALUE);
        assert_eq!(get_type_name::<Vec<u8>>(), "Vec<u8>");
        assert_eq!(canonicalize_for_std_lib_versioning("std::__1::string"), "std::string");
        assert_eq!(TemplateSel::<_, u32>::bind(|| 7).create(), 7);
    }
}
