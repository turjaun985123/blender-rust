//! Rust port of `extern/hipew/src/util.h`.
//! Third-party license: Apache-2.0 (Copyright 2011-2023 Blender Foundation).
//! The header only supplied portability macros: snprintf/popen spellings and
//! dynamic-library open/close/find. In Rust those become a small safe trait
//! surface; the actual dlopen/LoadLibrary FFI is the caller's (unsafe) job,
//! so no unsafe code lives here.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "extern/hipew/src/util.h";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

/// Which C spelling the original macros selected on this platform.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform { Windows, Posix }
pub const PLATFORM: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Posix };

pub fn snprintf_name() -> &'static str {
    // _snprintf only for MSVC < 1900; modern toolchains use snprintf.
    "snprintf"
}
pub fn popen_name() -> &'static str {
    match PLATFORM { Platform::Windows => "_popen", Platform::Posix => "popen" }
}
pub fn pclose_name() -> &'static str {
    match PLATFORM { Platform::Windows => "_pclose", Platform::Posix => "pclose" }
}
/// RTLD_NOW on POSIX; LoadLibraryA has no flag equivalent.
pub const DLOPEN_FLAGS_RTLD_NOW: i32 = 2;

/// Opaque dynamic-library handle (HMODULE on Windows, void* elsewhere).
/// Stored as an integer so this header port needs no unsafe pointers;
/// 0 is the null/failed handle, matching the C checks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DynamicLibrary(pub usize);
impl DynamicLibrary {
    pub const NULL: Self = Self(0);
    pub fn is_null(self) -> bool { self.0 == 0 }
}

/// The three operations the macros wrapped. Implementors perform the FFI.
pub trait DynamicLibraryOps {
    fn open(&mut self, path: &str) -> DynamicLibrary;
    fn close(&mut self, lib: DynamicLibrary);
    /// Returns a symbol address as an integer, 0 when not found.
    fn find(&mut self, lib: DynamicLibrary, symbol: &str) -> usize;
}
/// dynamic_library_open_find helper shape: first path that opens wins.
pub fn open_first<O: DynamicLibraryOps>(ops: &mut O, paths: &[&str]) -> DynamicLibrary {
    for path in paths {
        let lib = ops.open(path);
        if !lib.is_null() { return lib; }
    }
    DynamicLibrary::NULL
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl DynamicLibraryOps for Fake {
        fn open(&mut self, path: &str) -> DynamicLibrary {
            if path.ends_with(".so") { DynamicLibrary(7) } else { DynamicLibrary::NULL }
        }
        fn close(&mut self, _lib: DynamicLibrary) {}
        fn find(&mut self, lib: DynamicLibrary, symbol: &str) -> usize {
            if lib.0 == 7 && symbol == "hipInit" { 99 } else { 0 }
        }
    }
    #[test]
    fn macros() {
        assert_eq!(snprintf_name(), "snprintf");
        let mut fake = Fake;
        let lib = open_first(&mut fake, &["missing.dll", "libamdhip64.so"]);
        assert_eq!(lib, DynamicLibrary(7));
        assert_eq!(fake.find(lib, "hipInit"), 99);
        assert_eq!(fake.find(lib, "nope"), 0);
        fake.close(lib);
        assert!(DynamicLibrary::NULL.is_null());
    }
}
