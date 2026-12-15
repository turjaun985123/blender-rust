//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_inline.hh` (upstream commit
//! 7d892b4e): preprocessor switches controlling forced inlining of the
//! math headers.
//!
//! Upstream defines, for every supported platform:
//! - `BLI_MATH_DO_INLINE 1` — math definitions are included inline in
//!   headers rather than compiled once.
//! - `MINLINE` — `inline __forceinline` on MSVC, plain `inline`
//!   elsewhere.
//! - `MALWAYS_INLINE` — `MINLINE` on MSVC,
//!   `inline __attribute__((always_inline)) __attribute__((unused))`
//!   elsewhere.
//! - `BLI_MATH_GCC_WARN_PRAGMA 1` when compiling with GCC (push/pop
//!   diagnostic pragma support).
//!
//! Rust has no preprocessor and no header/implementation split, so the
//! mapping is: `MINLINE` becomes the `#[inline]` attribute,
//! `MALWAYS_INLINE` becomes `#[inline(always)]` (the `unused`
//! attribute has no counterpart need — unused private functions are a
//! lint, not an error, and `pub` items are never warned on), and the
//! two switches become the constants below. The GCC pragma switch has
//! no Rust meaning beyond recording the upstream condition; it is
//! `false` here because rustc is not GCC.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_inline.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `BLI_MATH_DO_INLINE`: always enabled, since all platforms
/// support forcing inline. In Rust terms, math definitions are always
/// available for cross-crate inlining via `#[inline]`.
pub const BLI_MATH_DO_INLINE: bool = true;

/// Upstream `BLI_MATH_GCC_WARN_PRAGMA`: defined only under GCC.
/// Always `false` for rustc; kept so converted code that branches on
/// the upstream switch has a named value to branch on.
pub const BLI_MATH_GCC_WARN_PRAGMA: bool = false;

/// The Rust attribute corresponding to upstream `MINLINE`, as text for
/// documentation and code-generation use.
pub const MINLINE_ATTRIBUTE: &str = "#[inline]";

/// The Rust attribute corresponding to upstream `MALWAYS_INLINE`, as
/// text for documentation and code-generation use.
pub const MALWAYS_INLINE_ATTRIBUTE: &str = "#[inline(always)]";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_match_upstream() {
        assert!(BLI_MATH_DO_INLINE);
        assert!(!BLI_MATH_GCC_WARN_PRAGMA);
        assert_eq!(MINLINE_ATTRIBUTE, "#[inline]");
        assert_eq!(MALWAYS_INLINE_ATTRIBUTE, "#[inline(always)]");
    }
}
