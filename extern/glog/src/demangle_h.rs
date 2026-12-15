//! glog Itanium C++ demangler declaration.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/demangle.h";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written-partial: declaration only upstream; implementation lives in demangle_cc.rs, buffer contract modelled here";

/// Demangle `mangled` into `out` (NUL-terminated upstream).
/// Returns false when the name is not a mangled C++ symbol or the
/// result does not fit; on success `out` holds the demangled bytes
/// plus a terminating NUL, truncated never silently.
pub fn demangle_into(mangled: &str, out: &mut [u8], demangled: &str) -> bool {
    if !mangled.starts_with("_Z") { return false; }
    if demangled.len() + 1 > out.len() { return false; }
    out[..demangled.len()].copy_from_slice(demangled.as_bytes());
    out[demangled.len()] = 0;
    true
}
pub fn is_mangled(mangled: &str) -> bool {
    mangled.starts_with("_Z") && mangled.len() > 2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_contract() {
        let mut buf = [0u8; 16];
        assert!(demangle_into("_Z3foov", &mut buf, "foo()"));
        assert_eq!(&buf[..6], b"foo()\0");
        assert!(!demangle_into("_Z3foov", &mut buf[..4], "foo()"));
        assert!(!demangle_into("foo", &mut buf, "foo"));
        assert!(is_mangled("_Z3foov"));
        assert!(!is_mangled("foo"));
    }
}
