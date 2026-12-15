//! Rust port of upstream Blender file `intern/cycles/util/defines.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/defines.h";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: C preprocessor qualifier/attribute macros expressed as Rust consts, cfg flags and hint functions";

//! Kernel portability macros as Rust equivalents.
pub const KERNEL_64_BIT: bool = cfg!(target_pointer_width = "64");
pub const KERNEL_GPU: bool = false; // host port
pub const KERNEL_WITH_SSE_ALIGN: bool = !KERNEL_GPU;
/// Address-space qualifiers are empty on host: ccl_global, ccl_private,
/// ccl_constant, ccl_ray_data, ccl_restrict all erase.
pub const ADDRESS_SPACES_ERASED: bool = true;
/// Branch hints: identity in Rust, matching non-GNU fallback.
#[inline(always)] pub fn likely(x: bool) -> bool { x }
#[inline(always)] pub fn unlikely(x: bool) -> bool { x }
/// util_assert: active on host, erased on GPU.
#[macro_export]
macro_rules! util_assert {
    ($e:expr) => { debug_assert!($e) };
}
/// ccl_array_index: identity except oneAPI (unsigned conversion there).
#[inline(always)] pub fn ccl_array_index(index: i32) -> i32 { index }
/// Alignment attribute analogue: #[repr(align(N))] on a wrapper type.
#[repr(align(16))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Aligned16<T>(pub T);
#[repr(align(32))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Aligned32<T>(pub T);
/// Qualifier summary table (name, host expansion) for documentation parity.
pub const QUALIFIERS: &[(&str, &str)] = &[
    ("ccl_device", "static inline"),
    ("ccl_device_extern", "extern \"C\""),
    ("ccl_device_noinline", "static inline"),
    ("ccl_device_inline", "always_inline"),
    ("ccl_device_forceinline", "always_inline"),
    ("ccl_align", "repr(align)"),
    ("ccl_try_align", "repr(align), erased on 32-bit MSVC"),
    ("ccl_may_alias", "may_alias attribute / erased on MSVC"),
    ("ccl_always_inline", "always_inline"),
    ("ccl_never_inline", "noinline"),
    ("ccl_global", ""),
    ("ccl_private", ""),
    ("ccl_constant", "const"),
    ("ccl_inline_constant", "inline constexpr"),
    ("ccl_static_constexpr", "static constexpr"),
    ("ccl_restrict", "__restrict"),
    ("ccl_attr_maybe_unused", "[[maybe_unused]]"),
    ("ATTR_FALLTHROUGH", "fallthrough attribute"),
    ("ccl_ignore_integer_overflow", "no_sanitize under ASan, else erased"),
];
/// Metal printf redefinition applies at __METAL_VERSION__ >= 320 only.
pub const METAL_PRINTF_MIN_VERSION: u32 = 320;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basics() {
        assert!(likely(true) && !unlikely(false));
        assert_eq!(ccl_array_index(-3), -3);
        assert_eq!(std::mem::align_of::<Aligned16<u8>>(), 16);
        assert_eq!(std::mem::align_of::<Aligned32<u8>>(), 32);
        assert_eq!(QUALIFIERS.len(), 19);
    }
}
