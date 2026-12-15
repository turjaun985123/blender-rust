//! Rust counterpart of upstream Blender file `intern/libc_compat/libc_compat.c`.
//!
//! On Linux, precompiled libraries built against a newer glibc with
//! `-ffast-math` may reference the `__*_finite` libm entry points that
//! glibc 2.31 removed, and (with the malloc-hook workaround) the
//! `__malloc_hook`-family globals removed in glibc 2.34. The original
//! re-provides both sets, gated on the glibc version macros. Here the
//! gating logic and the math wrappers are real Rust; the wrappers
//! delegate to the standard library float methods, which call the
//! same libm functions the original forwards to. The finite variants
//! assume finite arguments and do not set `errno`, matching the
//! contract of the symbols being replaced.
//!
//! Omission: the actual exported C symbols (`__exp_finite` and
//! friends, plus the `__malloc_hook` / `__realloc_hook` /
//! `__memalign_hook` / `__free_hook` globals) are not emitted; the
//! wrappers are ordinary Rust functions and the hook slots are
//! stand-in values, since emitting link-visible symbols is FFI work
//! outside this write-only conversion.

use std::ffi::c_void;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libc_compat/libc_compat.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: exported __*_finite C symbols and __malloc_hook-family globals not emitted (no FFI symbol export); gating logic and math wrappers are Rust functions, hook slots are stand-ins";

/// A glibc version as `(major, minor)`, as tested by `__GLIBC_PREREQ`.
pub type GlibcVersion = (u32, u32);

/// First glibc version needing the finite-math replacements: 2.31
/// removed the `__*_finite` symbols from libm.
pub const FINITE_SYMBOLS_SINCE: GlibcVersion = (2, 31);

/// First glibc version needing the malloc-hook replacements: 2.34
/// removed the hook variables from libc.
pub const MALLOC_HOOKS_SINCE: GlibcVersion = (2, 34);

/// Whether `version` satisfies `__GLIBC_PREREQ(major, minor)`.
pub fn glibc_prereq(version: GlibcVersion, major: u32, minor: u32) -> bool {
    version.0 > major || (version.0 == major && version.1 >= minor)
}

/// The preprocessor environment the original file is compiled in.
/// Everything in the file is inside `#ifdef __linux__` and
/// `#if defined(__GLIBC_PREREQ)`, so on other platforms or libcs the
/// translation unit is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildEnvironment {
    /// `__linux__` is defined.
    pub linux: bool,
    /// `__GLIBC_PREREQ` is defined, with this glibc version.
    pub glibc: Option<GlibcVersion>,
    /// `WITH_LIBC_MALLOC_HOOK_WORKAROUND` is defined (see the
    /// module's CMake file).
    pub malloc_hook_workaround: bool,
}

impl BuildEnvironment {
    /// Whether the `__*_finite` wrappers are compiled:
    /// Linux, glibc, and at least 2.31.
    pub fn finite_symbols_enabled(&self) -> bool {
        self.linux
            && self
                .glibc
                .is_some_and(|v| glibc_prereq(v, FINITE_SYMBOLS_SINCE.0, FINITE_SYMBOLS_SINCE.1))
    }

    /// Whether the malloc-hook globals are compiled: Linux, glibc at
    /// least 2.34, and the workaround definition present.
    pub fn malloc_hooks_enabled(&self) -> bool {
        self.linux
            && self.malloc_hook_workaround
            && self
                .glibc
                .is_some_and(|v| glibc_prereq(v, MALLOC_HOOKS_SINCE.0, MALLOC_HOOKS_SINCE.1))
    }

    /// Names of every symbol this translation unit provides in this
    /// environment, in declaration order.
    pub fn provided_symbols(&self) -> Vec<&'static str> {
        let mut symbols = Vec::new();
        if self.finite_symbols_enabled() {
            symbols.extend(FINITE_SYMBOL_NAMES);
        }
        if self.malloc_hooks_enabled() {
            symbols.extend(MALLOC_HOOK_NAMES);
        }
        symbols
    }
}

/// The `double` finite-math symbols, in declaration order.
pub const FINITE_F64_SYMBOL_NAMES: &[&str] = &[
    "__exp_finite",
    "__exp2_finite",
    "__acos_finite",
    "__asin_finite",
    "__log2_finite",
    "__log10_finite",
    "__log_finite",
    "__pow_finite",
    "__atan2_finite",
];

/// The `float` finite-math symbols, in declaration order.
pub const FINITE_F32_SYMBOL_NAMES: &[&str] = &[
    "__expf_finite",
    "__exp2f_finite",
    "__acosf_finite",
    "__asinf_finite",
    "__log2f_finite",
    "__log10f_finite",
    "__logf_finite",
    "__powf_finite",
    "__atan2f_finite",
];

/// All finite-math symbols: the `double` set followed by the
/// `float` set, as declared in the original.
pub const FINITE_SYMBOL_NAMES: &[&str] = &[
    "__exp_finite",
    "__exp2_finite",
    "__acos_finite",
    "__asin_finite",
    "__log2_finite",
    "__log10_finite",
    "__log_finite",
    "__pow_finite",
    "__atan2_finite",
    "__expf_finite",
    "__exp2f_finite",
    "__acosf_finite",
    "__asinf_finite",
    "__log2f_finite",
    "__log10f_finite",
    "__logf_finite",
    "__powf_finite",
    "__atan2f_finite",
];

/// The malloc-hook globals, in declaration order.
pub const MALLOC_HOOK_NAMES: &[&str] = &[
    "__malloc_hook",
    "__realloc_hook",
    "__memalign_hook",
    "__free_hook",
];

/// `__exp_finite`: forwards to `exp`.
pub fn exp_finite(x: f64) -> f64 {
    x.exp()
}

/// `__exp2_finite`: forwards to `exp2`.
pub fn exp2_finite(x: f64) -> f64 {
    x.exp2()
}

/// `__acos_finite`: forwards to `acos`.
pub fn acos_finite(x: f64) -> f64 {
    x.acos()
}

/// `__asin_finite`: forwards to `asin`.
pub fn asin_finite(x: f64) -> f64 {
    x.asin()
}

/// `__log2_finite`: forwards to `log2`.
pub fn log2_finite(x: f64) -> f64 {
    x.log2()
}

/// `__log10_finite`: forwards to `log10`.
pub fn log10_finite(x: f64) -> f64 {
    x.log10()
}

/// `__log_finite`: forwards to `log` (natural logarithm).
pub fn log_finite(x: f64) -> f64 {
    x.ln()
}

/// `__pow_finite`: forwards to `pow`.
pub fn pow_finite(x: f64, y: f64) -> f64 {
    x.powf(y)
}

/// `__atan2_finite`: forwards to `atan2`. Note the original takes
/// `(x, y)` and passes them through in that order, so this is
/// `atan2(x, y)`, i.e. `x.atan2(y)` in Rust method form.
pub fn atan2_finite(x: f64, y: f64) -> f64 {
    x.atan2(y)
}

/// `__expf_finite`: forwards to `expf`.
pub fn expf_finite(x: f32) -> f32 {
    x.exp()
}

/// `__exp2f_finite`: forwards to `exp2f`.
pub fn exp2f_finite(x: f32) -> f32 {
    x.exp2()
}

/// `__acosf_finite`: forwards to `acosf`.
pub fn acosf_finite(x: f32) -> f32 {
    x.acos()
}

/// `__asinf_finite`: forwards to `asinf`.
pub fn asinf_finite(x: f32) -> f32 {
    x.asin()
}

/// `__log2f_finite`: forwards to `log2f`.
pub fn log2f_finite(x: f32) -> f32 {
    x.log2()
}

/// `__log10f_finite`: forwards to `log10f`.
pub fn log10f_finite(x: f32) -> f32 {
    x.log10()
}

/// `__logf_finite`: forwards to `logf` (natural logarithm).
pub fn logf_finite(x: f32) -> f32 {
    x.ln()
}

/// `__powf_finite`: forwards to `powf`.
pub fn powf_finite(x: f32, y: f32) -> f32 {
    x.powf(y)
}

/// `__atan2f_finite`: forwards to `atan2f`, arguments in the
/// original's `(x, y)` order.
pub fn atan2f_finite(x: f32, y: f32) -> f32 {
    x.atan2(y)
}

/// Signature of `__malloc_hook`: `void *(*)(size_t, const void *)`.
/// The second argument is the return address of the caller. These
/// are type-level stand-ins only; no hook is ever called here.
pub type MallocHook = fn(usize, *const c_void) -> *mut c_void;

/// Signature of `__realloc_hook`:
/// `void *(*)(void *, size_t, const void *)`.
pub type ReallocHook = fn(*mut c_void, usize, *const c_void) -> *mut c_void;

/// Signature of `__memalign_hook`:
/// `void *(*)(size_t, size_t, const void *)`.
pub type MemalignHook = fn(usize, usize, *const c_void) -> *mut c_void;

/// Signature of `__free_hook`: `void (*)(void *, const void *)`.
pub type FreeHook = fn(*mut c_void, *const c_void);

/// The four malloc-hook globals as stand-in slots. In the original
/// each is defined initialized to `NULL`, which is all precompiled
/// libraries referencing them need: the hooks are never installed,
/// the symbols merely have to exist for linking/loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MallocHooks {
    pub malloc_hook: Option<MallocHook>,
    pub realloc_hook: Option<ReallocHook>,
    pub memalign_hook: Option<MemalignHook>,
    pub free_hook: Option<FreeHook>,
}

impl MallocHooks {
    /// The initial state: every hook `NULL`, as defined in the
    /// original.
    pub const NULL: Self = Self {
        malloc_hook: None,
        realloc_hook: None,
        memalign_hook: None,
        free_hook: None,
    };

    /// Whether no hook is installed (the only state the original
    /// ever produces).
    pub fn all_null(&self) -> bool {
        self.malloc_hook.is_none()
            && self.realloc_hook.is_none()
            && self.memalign_hook.is_none()
            && self.free_hook.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(glibc: Option<GlibcVersion>, workaround: bool) -> BuildEnvironment {
        BuildEnvironment {
            linux: true,
            glibc,
            malloc_hook_workaround: workaround,
        }
    }

    #[test]
    fn glibc_prereq_comparison() {
        assert!(glibc_prereq((2, 31), 2, 31));
        assert!(glibc_prereq((2, 35), 2, 31));
        assert!(!glibc_prereq((2, 30), 2, 31));
        assert!(glibc_prereq((3, 0), 2, 34));
        assert!(!glibc_prereq((1, 99), 2, 31));
    }

    #[test]
    fn finite_symbols_gate() {
        assert!(env(Some((2, 31)), false).finite_symbols_enabled());
        assert!(!env(Some((2, 30)), false).finite_symbols_enabled());
        assert!(!env(None, false).finite_symbols_enabled());
        let mut not_linux = env(Some((2, 40)), true);
        not_linux.linux = false;
        assert!(!not_linux.finite_symbols_enabled());
        assert!(!not_linux.malloc_hooks_enabled());
        assert!(not_linux.provided_symbols().is_empty());
    }

    #[test]
    fn malloc_hooks_need_version_and_workaround() {
        assert!(env(Some((2, 34)), true).malloc_hooks_enabled());
        assert!(!env(Some((2, 34)), false).malloc_hooks_enabled());
        assert!(!env(Some((2, 33)), true).malloc_hooks_enabled());
    }

    #[test]
    fn provided_symbols_in_order() {
        let both = env(Some((2, 40)), true).provided_symbols();
        assert_eq!(both.len(), 18 + 4);
        assert_eq!(both[0], "__exp_finite");
        assert_eq!(both[17], "__atan2f_finite");
        assert_eq!(both[18], "__malloc_hook");
        assert_eq!(both[21], "__free_hook");
        let finite_only = env(Some((2, 31)), true).provided_symbols();
        assert_eq!(finite_only.len(), 18);
        assert_eq!(FINITE_F64_SYMBOL_NAMES.len(), 9);
        assert_eq!(FINITE_F32_SYMBOL_NAMES.len(), 9);
        assert_eq!(
            &FINITE_SYMBOL_NAMES[..9],
            FINITE_F64_SYMBOL_NAMES
        );
        assert_eq!(
            &FINITE_SYMBOL_NAMES[9..],
            FINITE_F32_SYMBOL_NAMES
        );
    }

    #[test]
    fn wrappers_match_libm() {
        assert_eq!(exp_finite(0.0), 1.0);
        assert_eq!(exp2_finite(10.0), 1024.0);
        assert_eq!(acos_finite(1.0), 0.0);
        assert_eq!(asin_finite(0.0), 0.0);
        assert_eq!(log2_finite(8.0), 3.0);
        assert_eq!(log10_finite(1000.0), 3.0);
        assert_eq!(log_finite(std::f64::consts::E), 1.0);
        assert_eq!(pow_finite(2.0, 0.5), std::f64::consts::SQRT_2);
        assert_eq!(atan2_finite(1.0, 1.0), std::f64::consts::FRAC_PI_4);
        assert_eq!(expf_finite(0.0), 1.0);
        assert_eq!(exp2f_finite(10.0), 1024.0);
        assert_eq!(acosf_finite(1.0), 0.0);
        assert_eq!(asinf_finite(0.0), 0.0);
        assert_eq!(log2f_finite(8.0), 3.0);
        assert_eq!(log10f_finite(1000.0), 3.0);
        assert_eq!(logf_finite(std::f32::consts::E), 1.0);
        assert_eq!(powf_finite(4.0, 0.5), 2.0);
        assert_eq!(atan2f_finite(1.0, 1.0), std::f32::consts::FRAC_PI_4);
    }

    #[test]
    fn hooks_start_null() {
        assert!(MallocHooks::NULL.all_null());
        assert_eq!(MallocHooks::default(), MallocHooks::NULL);
        assert_eq!(MALLOC_HOOK_NAMES.len(), 4);
    }
}
