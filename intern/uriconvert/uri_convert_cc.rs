//! Rust counterpart of upstream Blender file
//! `intern/uriconvert/uri_convert.cc`.
//!
//! Implementation of the URL encoder declared in `uri_convert.hh`:
//! ASCII alphanumerics and `-_.~` pass through, spaces become `+`, and
//! every other byte becomes `%XX` with uppercase hex.
//!
//! The buffer-size behaviour of the original is preserved exactly,
//! including its off-by-one quirk: a trailing percent sequence needs
//! one byte more than the strict minimum, because the original
//! rejects `i + 3 >= dst_size` (an exact fit of `%XX` plus NUL is
//! `i + 3 == dst_size - 1`, which it still refuses), while a trailing
//! plain character may fit exactly. Two undefined-behaviour cases of
//! the original are given the intended meaning instead: bytes above
//! 0x7F are percent-encoded from their unsigned value (the original
//! passes a signed `char` to `isalnum` and to `%02X`, which sign-
//! extends), and a zero-size destination simply fails (the original's
//! `dst_size - 1` underflows).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/uriconvert/uri_convert.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Uppercase hex digits used by the `%02X` formatting.
const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Whether `byte` is copied to the output unchanged: ASCII alphanumeric
/// or one of `-`, `_`, `.`, `~`.
fn is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~')
}

/// Encode `src` into `dst` in URL format, following the original
/// `url_encode(const char *str, char *dst, size_t dst_size)`.
///
/// `src` is read up to its first NUL byte, as a C string. `dst` is the
/// whole destination buffer including room for the terminating NUL,
/// which is always written on both success and failure (unless `dst`
/// is empty). Returns `true` if the whole input was encoded, `false`
/// if the destination was too small, in which case `dst` holds the
/// partial encoding, NUL-terminated.
pub fn url_encode(src: &[u8], dst: &mut [u8]) -> bool {
    let dst_size = dst.len();
    if dst_size == 0 {
        return false;
    }
    let mut i = 0usize;
    let mut pos = 0usize;

    while pos < src.len() && src[pos] != 0 && i < dst_size - 1 {
        let c = src[pos];
        if is_unreserved(c) {
            dst[i] = c;
            i += 1;
        } else if c == b' ' {
            dst[i] = b'+';
            i += 1;
        } else {
            if i + 3 >= dst_size {
                // There is not enough space for %XX (the original also
                // rejects the exact fit i + 3 == dst_size - 1).
                dst[i] = 0;
                return false;
            }
            dst[i] = b'%';
            dst[i + 1] = HEX_DIGITS[(c >> 4) as usize];
            dst[i + 2] = HEX_DIGITS[(c & 0x0F) as usize];
            i += 3;
        }
        pos += 1;
    }

    dst[i] = 0;

    if pos < src.len() && src[pos] != 0 {
        // Output buffer was too small.
        return false;
    }
    true
}

/// Convenience form: encode `src` (up to its first NUL byte) into a new
/// byte vector without the terminating NUL. Uses a buffer with the one
/// spare byte the percent branch's off-by-one requires, so it always
/// succeeds.
pub fn url_encode_to_vec(src: &[u8]) -> Vec<u8> {
    let input_len = src.iter().position(|&byte| byte == 0).unwrap_or(src.len());
    // Worst case every byte percent-encodes, plus NUL, plus spare.
    let mut dst = vec![0u8; input_len * 3 + 2];
    let ok = url_encode(src, &mut dst);
    debug_assert!(ok);
    let end = dst.iter().position(|&byte| byte == 0).unwrap_or(dst.len());
    dst.truncate(end);
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(src: &[u8], dst_size: usize) -> (bool, Vec<u8>) {
        let mut dst = vec![0xEEu8; dst_size];
        let ok = url_encode(src, &mut dst);
        (ok, dst)
    }

    #[test]
    fn unreserved_and_space_pass_through() {
        let (ok, dst) = encode(b"Az09-_.~ x", 32);
        assert!(ok);
        assert_eq!(&dst[..11], b"Az09-_.~+x\0");
    }

    #[test]
    fn special_bytes_percent_encode_uppercase() {
        let (ok, dst) = encode(b"a/b?c=d&e", 64);
        assert!(ok);
        assert_eq!(&dst[..18], b"a%2Fb%3Fc%3Dd%26e\0");
        // High bytes encode from their unsigned value.
        let (ok, dst) = encode(&[0xC3, 0xA9], 16);
        assert!(ok);
        assert_eq!(&dst[..7], b"%C3%A9\0");
    }

    #[test]
    fn stops_at_nul() {
        let (ok, dst) = encode(b"ab\0cd", 16);
        assert!(ok);
        assert_eq!(&dst[..3], b"ab\0");
    }

    #[test]
    fn plain_text_may_fit_exactly() {
        // 3 chars + NUL in a 4-byte buffer: success.
        let (ok, dst) = encode(b"abc", 4);
        assert!(ok);
        assert_eq!(dst, b"abc\0".to_vec());
        // One byte less: partial output, still NUL-terminated.
        let (ok, dst) = encode(b"abc", 3);
        assert!(!ok);
        assert_eq!(dst, b"ab\0".to_vec());
    }

    #[test]
    fn percent_sequence_needs_a_spare_byte() {
        // "%2F" + NUL would fit exactly in 4 bytes, but the original
        // rejects i + 3 >= dst_size, so it fails with empty output.
        let (ok, dst) = encode(b"/", 4);
        assert!(!ok);
        assert_eq!(dst[0], 0);
        // With the spare byte it succeeds.
        let (ok, dst) = encode(b"/", 5);
        assert!(ok);
        assert_eq!(&dst[..4], b"%2F\0");
        // Same quirk mid-string: "a%2F" + NUL needs 6 bytes, not 5.
        let (ok, dst) = encode(b"a/", 5);
        assert!(!ok);
        assert_eq!(&dst[..2], b"a\0");
        let (ok, dst) = encode(b"a/", 6);
        assert!(ok);
        assert_eq!(&dst[..5], b"a%2F\0");
    }

    #[test]
    fn degenerate_buffers() {
        let mut empty: [u8; 0] = [];
        assert!(!url_encode(b"a", &mut empty));
        // A 1-byte buffer holds only the NUL: empty input succeeds,
        // any input fails.
        let (ok, dst) = encode(b"", 1);
        assert!(ok);
        assert_eq!(dst, vec![0]);
        let (ok, dst) = encode(b"a", 1);
        assert!(!ok);
        assert_eq!(dst, vec![0]);
    }

    #[test]
    fn encode_to_vec() {
        assert_eq!(url_encode_to_vec(b"hello world!"), b"hello+world%21".to_vec());
        assert_eq!(url_encode_to_vec(b"/"), b"%2F".to_vec());
        assert_eq!(url_encode_to_vec(b""), Vec::<u8>::new());
    }
}
