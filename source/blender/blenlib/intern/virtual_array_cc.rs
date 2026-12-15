//! Rust port of upstream Blender file `source/blender/blenlib/intern/virtual_array.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/virtual_array.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Virtual-array diagnostics.

pub const MUTABLE_VARRAY_SPAN_WARNING: &str =
    "Warning: Call `save()` to make sure that changes persist in all cases.";
pub fn print_mutable_varray_span_warning() {
    println!("{MUTABLE_VARRAY_SPAN_WARNING}");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn warning_text() {
        assert!(MUTABLE_VARRAY_SPAN_WARNING.contains("save()"));
    }
}
