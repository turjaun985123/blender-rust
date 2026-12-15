//! glog generated configure results for OpenBSD.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/config_openbsd.h";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written";

pub const PLATFORM: &str = "OpenBSD";
pub const GOOGLE_NAMESPACE: &str = "google";
pub const STL_NAMESPACE: &str = "std";
pub const SIZEOF_VOID_P: usize = 8;
pub const TEST_SRC_DIR: &str = ".";
/// PC_FROM_UCONTEXT expression for x86_64, when defined upstream.
pub const PC_FROM_UCONTEXT_X86_64: Option<&str> = None;

/// Every HAVE_*/feature macro from the generated config header:
/// true = #define, false = /* #undef */.
pub const FEATURES: &[(&str, bool)] = &[
    ("DISABLE_RTTI", false),
    ("GOOGLE_GLOG_DLL_DECL", true),
    ("GOOGLE_NAMESPACE", true),
    ("HAVE_DLADDR", false),
    ("HAVE_DLFCN_H", true),
    ("HAVE_EXECINFO_H", false),
    ("HAVE_FCNTL", true),
    ("HAVE_GLOB_H", true),
    ("HAVE_INTTYPES_H", true),
    ("HAVE_LIBPTHREAD", true),
    ("HAVE_LIBUNWIND_H", false),
    ("HAVE_LIB_GFLAGS", true),
    ("HAVE_LIB_GMOCK", false),
    ("HAVE_LIB_GTEST", false),
    ("HAVE_LIB_UNWIND", false),
    ("HAVE_MEMORY_H", true),
    ("HAVE_NAMESPACES", true),
    ("HAVE_PREAD", true),
    ("HAVE_PTHREAD", true),
    ("HAVE_PWD_H", true),
    ("HAVE_PWRITE", true),
    ("HAVE_RWLOCK", true),
    ("HAVE_SIGACTION", true),
    ("HAVE_SIGALTSTACK", true),
    ("HAVE_SNPRINTF", true),
    ("HAVE_STDINT_H", true),
    ("HAVE_STDLIB_H", true),
    ("HAVE_STRINGS_H", true),
    ("HAVE_STRING_H", true),
    ("HAVE_SYSCALL_H", false),
    ("HAVE_SYSLOG_H", true),
    ("HAVE_SYS_STAT_H", true),
    ("HAVE_SYS_SYSCALL_H", true),
    ("HAVE_SYS_TIME_H", true),
    ("HAVE_SYS_TYPES_H", true),
    ("HAVE_SYS_UCONTEXT_H", false),
    ("HAVE_SYS_UTSNAME_H", true),
    ("HAVE_UCONTEXT_H", false),
    ("HAVE_UNISTD_H", true),
    ("HAVE_UNWIND_H", true),
    ("HAVE_USING_OPERATOR", true),
    ("HAVE___ATTRIBUTE__", true),
    ("HAVE___BUILTIN_EXPECT", true),
    ("HAVE___SYNC_VAL_COMPARE_AND_SWAP", true),
    ("LT_OBJDIR", false),
    ("NO_THREADS", false),
    ("PACKAGE", false),
    ("PACKAGE_BUGREPORT", false),
    ("PACKAGE_NAME", false),
    ("PACKAGE_STRING", false),
    ("PACKAGE_TARNAME", false),
    ("PACKAGE_URL", false),
    ("PACKAGE_VERSION", false),
    ("PC_FROM_UCONTEXT", false),
    ("PTHREAD_CREATE_JOINABLE", false),
    ("SIZEOF_VOID_P", true),
    ("STDC_HEADERS", true),
    ("STL_NAMESPACE", true),
    ("TEST_SRC_DIR", true),
    ("VERSION", false),
    ("_END_GOOGLE_NAMESPACE_", true),
];
pub fn has(feature: &str) -> bool {
    FEATURES.iter().find(|(n, _)| *n == feature).map(|(_, v)| *v).unwrap_or(false)
}
pub fn is_defined(feature: &str) -> bool { FEATURES.iter().any(|(n, _)| *n == feature) }
pub fn enabled_features() -> Vec<&'static str> {
    FEATURES.iter().filter(|(_, v)| *v).map(|(n, _)| *n).collect()
}
pub fn disabled_features() -> Vec<&'static str> {
    FEATURES.iter().filter(|(_, v)| !*v).map(|(n, _)| *n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feature_table_consistent() {
        assert!(is_defined("HAVE_PTHREAD") || is_defined("NO_THREADS"));
        assert_eq!(enabled_features().len() + disabled_features().len(), FEATURES.len());
        assert!(SIZEOF_VOID_P == 4 || SIZEOF_VOID_P == 8);
    }
}
