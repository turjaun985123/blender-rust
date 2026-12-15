//! Rust mirror of `extern/gflags/src/gflags/config.h` (CMake-generated,
//! hand-tweaked for Blender: OS_WINDOWS conditional, HAVE_FNMATCH_H
//! disabled, GFLAGS_IS_A_DLL forced off).
//! Upstream: gflags 2.2.1, BSD-3-Clause, Copyright (c) 2006 Google Inc.
//! Internal only — not part of the public interface.
pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags/config.h";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written";
pub const PACKAGE: &str = "gflags";
pub const PACKAGE_NAME: &str = "gflags";
pub const PACKAGE_VERSION: &str = "2.2.1";
pub const PACKAGE_STRING: &str = "gflags 2.2.1";
pub const PACKAGE_TARNAME: &str = "gflags-2.2.1";
pub const VERSION: &str = PACKAGE_VERSION;
pub const PACKAGE_BUGREPORT: &str = "https://github.com/gflags/gflags/issues";
/// Feature-test results baked into the vendored header (`#undef` = false).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemChecks {
    pub os_windows: bool, pub have_stdint_h: bool, pub have_sys_types_h: bool,
    pub have_inttypes_h: bool, pub have_sys_stat_h: bool, pub have_unistd_h: bool,
    pub have_fnmatch_h: bool, pub have_shlwapi_h: bool, pub have_strtoll: bool,
    pub have_strtoq: bool, pub have_pthread: bool, pub have_rwlock: bool,
}
pub const fn system_checks() -> SystemChecks { SystemChecks {
    os_windows: cfg!(windows), have_stdint_h: true, have_sys_types_h: true,
    have_inttypes_h: true, have_sys_stat_h: true, have_unistd_h: true,
    have_fnmatch_h: false, have_shlwapi_h: false, have_strtoll: true,
    have_strtoq: false, have_pthread: true, have_rwlock: true } }
pub const PATH_SEPARATOR: char = if cfg!(windows) { '\\' } else { '/' };
pub const GFLAGS_IS_A_DLL: bool = false;
pub const fn gflags_dll_decl(is_msvc: bool) -> &'static str {
    if GFLAGS_IS_A_DLL && is_msvc { "__declspec(dllexport)" } else { "" } }
pub const fn gflags_dll_define_flag(is_msvc: bool) -> &'static str { gflags_dll_decl(is_msvc) }
pub const fn gflags_dll_decl_for_unittests(is_msvc: bool) -> &'static str {
    if cfg!(windows) && GFLAGS_IS_A_DLL && is_msvc { "__declspec(dllimport)" } else { "" } }
pub const STDC_FORMAT_MACROS: bool = true;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn vendored_tweaks() { let c = system_checks();
        assert!(!c.have_fnmatch_h && c.have_strtoll && !c.have_strtoq);
        assert_eq!(gflags_dll_decl(true), ""); assert_eq!(VERSION, "2.2.1"); } }
