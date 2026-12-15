//! Rust port of upstream Blender file `intern/opensubdiv/stub/opensubdiv_stub.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/stub/opensubdiv_stub.cc";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

//! Stub used when WITH_OPENSUBDIV is off: init/cleanup no-op, version 0.

pub fn open_subdiv_init() {}
pub fn open_subdiv_cleanup() {}
pub fn open_subdiv_get_version_hex() -> i32 { 0 }

#[cfg(test)]
mod tests {
    #[test]
    fn stub_version_zero() { assert_eq!(super::open_subdiv_get_version_hex(), 0); }
}
