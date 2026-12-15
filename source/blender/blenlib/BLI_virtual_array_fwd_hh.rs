//! Rust port of upstream Blender file `source/blender/blenlib/BLI_virtual_array_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_virtual_array_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 16;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Forward declarations: virtual array types (full definitions in the
//! virtual-array module).

/// Opaque forward-declared read-only virtual array.
#[derive(Clone, Debug, Default)]
pub struct VArray<T> { pub values: Vec<T> }
/// Opaque forward-declared mutable virtual array.
#[derive(Clone, Debug, Default)]
pub struct VMutableArray<T> { pub values: Vec<T> }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn placeholders() {
        assert!(VArray::<i32>::default().values.is_empty());
        assert!(VMutableArray::<i32>::default().values.is_empty());
    }
}
