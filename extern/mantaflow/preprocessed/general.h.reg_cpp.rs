//! Generated registration unit for `general.h` (`general.h.reg.cpp`).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! Upstream body is an empty `PbRegister_file_1` hook; general.h declares
//! no Python-registered classes. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/general.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
/// Names this unit registers with the Python bridge (none upstream).
pub const REGISTERED: &[&str] = &[];
/// Upstream `PbRegister_file_1`: intentionally empty.
pub fn pb_register_file_1() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registers_nothing() {
        pb_register_file_1();
        assert!(REGISTERED.is_empty());
    }
}
