//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_capi.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_capi.hh";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

//! Global initialization/deinitialization declarations; supposed to be
//! called from the main thread. Definitions: internal/base/opensubdiv_capi.cc
//! (real) and stub/opensubdiv_stub.cc (no OpenSubdiv).

pub fn open_subdiv_init() {}
pub fn open_subdiv_cleanup() {}
/// Version as major*10000 + minor*100 + patch, 0 when unknown/absent.
pub fn open_subdiv_get_version_hex() -> i32 { 0 }

#[cfg(test)]
mod tests {
    #[test]
    fn callable() { super::open_subdiv_init(); super::open_subdiv_cleanup(); }
}
