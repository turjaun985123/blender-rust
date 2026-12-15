//! Rust port of upstream Blender file `source/blender/blenlib/intern/cpp_type.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/cpp_type.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! `CPPType::to_string` / `print_or_default`, as free functions over a
//! print callback (self-contained; see the `BLI_cpp_type` port).

/// Print `value` to a fresh string.
///
/// # Safety
/// `value` must point to a live value the callback understands.
pub unsafe fn cpp_type_to_string(
    print: unsafe fn(*const u8, &mut String),
    value: *const u8,
) -> String {
    let mut out = String::new();
    // SAFETY: forwarded caller contract.
    unsafe { print(value, &mut out) };
    out
}

/// Print `value`, or `default_value` when the type is not printable.
///
/// # Safety
/// See `cpp_type_to_string` (only dereferenced when printable).
pub unsafe fn cpp_type_print_or_default(
    print: Option<unsafe fn(*const u8, &mut String)>,
    value: *const u8,
    out: &mut String,
    default_value: &str,
) {
    match print {
        // SAFETY: forwarded caller contract.
        Some(print) => unsafe { print(value, out) },
        None => out.push_str(default_value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// # Safety
    /// `value` must point to a live `i32`.
    unsafe fn print_i32(value: *const u8, out: &mut String) {
        use core::fmt::Write as _;
        // SAFETY: per this function's contract.
        let _ = write!(out, "{}", unsafe { *value.cast::<i32>() });
    }
    #[test]
    fn to_string_and_default() {
        let v = 42i32;
        // SAFETY: v is a live i32.
        unsafe {
            assert_eq!(cpp_type_to_string(print_i32, (&v as *const i32).cast()), "42");
            let mut out = String::new();
            cpp_type_print_or_default(None, core::ptr::null(), &mut out, "?");
            assert_eq!(out, "?");
        }
    }
}
