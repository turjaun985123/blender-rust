//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_assert.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_assert.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Helper functions for the assert header: position/extra/unreachable
//! printing, backtrace, and abort. Kept self-contained (the header port
//! has its own copies for macro use).

pub fn bli_assert_print_pos(file: &str, line: i32, function: &str, id: &str) {
    eprintln!("BLI_assert failed: {file}:{line}, {function}(), at '{id}'");
}
pub fn bli_assert_print_extra(text: &str) {
    eprintln!("  {text}");
}
pub fn bli_assert_unreachable_print(file: &str, line: i32, function: &str) {
    eprintln!("Code marked as unreachable has been executed. Please report this as a bug.");
    eprintln!("Error found at {file}:{line} in {function}.");
}
pub fn bli_assert_print_backtrace() {
    #[cfg(debug_assertions)]
    eprintln!("{:?}", std::backtrace::Backtrace::force_capture());
}
/// Deliberately not `-> !` in upstream spirit: wrapping `abort` hid
/// missing-return errors there. Rust's type system does not have that
/// failure mode, so the honest diverging type is kept.
pub fn bli_assert_abort() -> ! {
    std::process::abort()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printers_run() {
        bli_assert_print_pos("f.rs", 1, "f", "x > 0");
        bli_assert_print_extra("detail");
        bli_assert_unreachable_print("f.rs", 2, "g");
    }
}
