//! Rust port of upstream Blender file `source/blender/blenlib/BLI_compiler_attrs.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_compiler_attrs.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Compiler attribute hints. Most map onto native Rust attributes;
//! the macros below apply them, and the constants record the mapping.
//! Omissions: `ATTR_NONNULL`/`ATTR_RETURNS_NONNULL`/`ATTR_MALLOC`/
//! `ATTR_ALLOC_SIZE`/`ATTR_SENTINEL`/`ATTR_PRINTF_FORMAT` have no stable
//! Rust equivalent (non-null is expressed with references/`NonNull`,
//! format checking is built into `format_args!`); they are documented
//! no-op item wrappers so call sites keep their annotation.

/// `ATTR_WARN_UNUSED_RESULT` -> `#[must_use]`.
#[macro_export]
macro_rules! attr_warn_unused_result { ($item:item) => { #[must_use] $item }; }
/// `ATTR_NORETURN` -> `-> !` return type (annotation only here).
#[macro_export]
macro_rules! attr_noreturn { ($item:item) => { $item }; }
/// `ATTR_FALLTHROUGH`: Rust `match` arms never fall through; no-op.
#[macro_export]
macro_rules! attr_fallthrough { () => { () }; }
/// No stable equivalent; see module docs.
#[macro_export]
macro_rules! attr_nonnull { ($item:item) => { $item }; }
#[macro_export]
macro_rules! attr_returns_nonnull { ($item:item) => { $item }; }
#[macro_export]
macro_rules! attr_malloc { ($item:item) => { $item }; }
#[macro_export]
macro_rules! attr_alloc_size { ($item:item) => { $item }; }
#[macro_export]
macro_rules! attr_sentinel { ($item:item) => { $item }; }
#[macro_export]
macro_rules! attr_printf_format { ($item:item) => { $item }; }

/// `ATTR_ALIGN(x)` / `BLI_ALIGN_STRUCT` (64 bytes on Win64 upstream):
/// `#[repr(align(N))]` wrapper types for the common alignments.
#[repr(align(16))]
#[derive(Debug, Clone, Copy, Default)]
pub struct Aligned16<T>(pub T);
#[repr(align(64))]
#[derive(Debug, Clone, Copy, Default)]
pub struct Aligned64<T>(pub T);
pub const BLI_ALIGN_STRUCT_BYTES: usize = if cfg!(target_os = "windows") { 64 } else { 1 };

#[cfg(test)]
mod tests {
    use super::*;
    crate::attr_warn_unused_result! { fn answer() -> i32 { 42 } }
    #[test]
    fn alignment() {
        assert_eq!(core::mem::align_of::<Aligned64<u8>>(), 64);
        assert_eq!(answer(), 42);
        crate::attr_fallthrough!();
    }
}
