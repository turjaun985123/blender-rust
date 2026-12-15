//! Rust conversion of upstream Blender file `source/blender/blenlib/BLI_string.hh`.
//!
//! Upstream commit: 7d892b4e. This header is mostly declarations (implemented
//! in `intern/string.cc`, mirrored in `intern/string_cc.rs`) plus buffer-size
//! constants, the `STRNCPY`/`STRNLEN`/`STR_ELEM` helpers and the string-size
//! debug hooks. Those header-owned pieces are implemented here; the declared
//! `BLI_*` functions are listed in the module docs of the `.cc` conversion.
//! Printf-style declarations (`BLI_snprintf`, `BLI_sprintfN`, ...) have no
//! Rust equivalent: callers use `format!`/`write!` (see `snprintf_into`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 730;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `BLI_STR_FORMAT_UINT64_GROUPED_SIZE`.
pub const BLI_STR_FORMAT_UINT64_GROUPED_SIZE: usize = 27;
/// Upstream `BLI_STR_FORMAT_INT64_GROUPED_SIZE`.
pub const BLI_STR_FORMAT_INT64_GROUPED_SIZE: usize = 28;
/// Upstream `BLI_STR_FORMAT_INT32_GROUPED_SIZE`.
pub const BLI_STR_FORMAT_INT32_GROUPED_SIZE: usize = 15;
/// Upstream `BLI_STR_FORMAT_INT64_BYTE_UNIT_SIZE`.
pub const BLI_STR_FORMAT_INT64_BYTE_UNIT_SIZE: usize = 15;
/// Upstream `BLI_STR_FORMAT_INT64_BYTE_UNIT_COMPACT_SIZE`.
pub const BLI_STR_FORMAT_INT64_BYTE_UNIT_COMPACT_SIZE: usize = 5;
/// Upstream `BLI_STR_FORMAT_INT32_DECIMAL_UNIT_SIZE`.
pub const BLI_STR_FORMAT_INT32_DECIMAL_UNIT_SIZE: usize = 7;
/// Upstream `BLI_STR_FORMAT_INT32_INTEGER_UNIT_SIZE`.
pub const BLI_STR_FORMAT_INT32_INTEGER_UNIT_SIZE: usize = 5;

/// Length of the C string in `buf`: bytes before the first NUL, capped at
/// `buf.len()`. Upstream `BLI_strnlen` / `STRNLEN(Span<char>)`.
pub fn strnlen(buf: &[u8]) -> usize {
    buf.iter().position(|&c| c == 0).unwrap_or(buf.len())
}

/// Copy `src` into fixed buffer `dst`, always NUL-terminating when
/// `dst` is non-empty; returns bytes copied excluding the terminator.
/// Upstream `BLI_strncpy` + `STRNCPY_RLEN` (the `STRNCPY` macro/inline).
pub fn strncpy_rlen(dst: &mut [u8], src: &[u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    let src_len = strnlen(src);
    let n = src_len.min(dst.len() - 1);
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
    n
}

/// Upstream `STRNCPY(MutableCStr, const char*)`.
pub fn strncpy(dst: &mut [u8], src: &[u8]) {
    strncpy_rlen(dst, src);
}

/// Append `suffix` at `dst[len..]`, NUL-terminated; returns the new length.
/// Upstream `STR_CONCAT(dst, len, suffix)`.
pub fn str_concat(dst: &mut [u8], len: usize, suffix: &[u8]) -> usize {
    if len >= dst.len() {
        return len;
    }
    len + strncpy_rlen(&mut dst[len..], suffix)
}

/// Write already-formatted text into `dst` (NUL-terminated, truncated),
/// returning bytes written. This replaces the `SNPRINTF`/`SNPRINTF_RLEN`
/// macros: format with `format!` first, e.g.
/// `snprintf_into(&mut buf, &format!("{x}"))`.
pub fn snprintf_into(dst: &mut [u8], formatted: &str) -> usize {
    strncpy_rlen(dst, formatted.as_bytes())
}

/// Upstream `STR_ELEM(v, ...)`: true when `v` equals any of `options`.
pub fn str_elem(v: &str, options: &[&str]) -> bool {
    options.contains(&v)
}

/// Upstream `BLI_string_debug_size`: fills the buffer with `0xff` under
/// `WITH_STRSIZE_DEBUG`, a no-op otherwise. Kept as the debug behaviour so
/// incorrect buffer sizes stay visible in tests; callers wanting the
/// release no-op simply do not call it.
pub fn string_debug_size(buf: &mut [u8]) {
    buf.fill(0xff);
}

/// Upstream `BLI_string_debug_size_after_nil`: fills bytes after the first
/// NUL with `0xff` (debug builds only upstream; see `string_debug_size`).
pub fn string_debug_size_after_nil(buf: &mut [u8]) {
    let start = strnlen(buf).saturating_add(1).min(buf.len());
    buf[start..].fill(0xff);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_helpers() {
        let mut buf = [0u8; 6];
        assert_eq!(strncpy_rlen(&mut buf, b"hello world"), 5);
        assert_eq!(&buf, b"hello\0");
        assert_eq!(strnlen(&buf), 5);
        let mut buf = [0u8; 16];
        let len = strncpy_rlen(&mut buf, b"ab");
        let len = str_concat(&mut buf, len, b"cd");
        assert_eq!(&buf[..len], b"abcd");
        assert!(str_elem("b", &["a", "b", "c"]));
        assert!(!str_elem("z", &["a", "b"]));
    }
    #[test]
    fn debug_fill() {
        let mut buf = *b"ab\0xyz";
        string_debug_size_after_nil(&mut buf);
        assert_eq!(&buf[..3], b"ab\0");
        assert_eq!(&buf[3..], &[0xff, 0xff, 0xff]);
    }
}
