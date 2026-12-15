//! Generated registration unit for `fileio/mantaio.h` (`mantaio.h.reg.cpp`).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! Upstream body is an empty `PbRegister_file_18` hook; mantaio.h declares
//! free functions only, registered from their definition units.
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/mantaio.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
/// Names this unit registers with the Python bridge (none upstream).
pub const REGISTERED: &[&str] = &[];
/// Upstream `PbRegister_file_18`: intentionally empty.
pub fn pb_register_file_18() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registers_nothing() {
        pb_register_file_18();
        assert!(REGISTERED.is_empty());
    }
}
