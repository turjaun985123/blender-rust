//! Rust port of upstream `extern/glog/src/windows/config.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/config.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

// Windows build config (generated header, values only).
pub const HAVE_LIB_GFLAGS: bool = true;
pub const GOOGLE_NAMESPACE: &str = "google";
pub const HAVE_SNPRINTF: bool = true; // MinGW / MSVC >= 1900
pub const GOOGLE_GLOG_IS_A_DLL: bool = true;
pub const GOOGLE_GLOG_DLL_DECL: &str = "__declspec(dllexport)";
pub const GOOGLE_GLOG_DLL_DECL_FOR_UNITTESTS: &str = "__declspec(dllimport)";
pub fn dll_decl(is_unittest: bool) -> &'static str {
    if is_unittest { GOOGLE_GLOG_DLL_DECL_FOR_UNITTESTS } else { GOOGLE_GLOG_DLL_DECL }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config_values() {
        assert!(HAVE_LIB_GFLAGS && GOOGLE_GLOG_IS_A_DLL);
        assert_eq!(dll_decl(false), "__declspec(dllexport)");
    }
}
