//! Rust counterpart of upstream Blender file
//! `intern/uriconvert/uri_convert.hh`.
//!
//! Declaration of the URL encoder: encodes a string into URL format by
//! converting special characters into percent-encoded sequences.
//! Non-alphanumeric bytes other than `-`, `_`, `.`, `~` become `%XX`
//! (uppercase hex); spaces become `+`, following the
//! `application/x-www-form-urlencoded` convention.
//!
//! The implementation lives in the `uri_convert.cc` counterpart; this
//! file carries the declared interface: the encoding rules as data and
//! predicates, the exact encoded length, and the function signature.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/uriconvert/uri_convert.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Non-alphanumeric bytes passed through unencoded, besides ASCII
/// alphanumerics: `-`, `_`, `.`, `~`.
pub const UNRESERVED_PUNCTUATION: &[u8] = b"-_.~";

/// Byte a space is encoded as (form encoding).
pub const SPACE_ENCODING: u8 = b'+';

/// Prefix byte of a percent-encoded sequence (`%XX`).
pub const PERCENT_PREFIX: u8 = b'%';

/// Length of one percent-encoded sequence: `%` plus two hex digits.
pub const PERCENT_ENCODED_LEN: usize = 3;

/// Uppercase hex digits used by the `%02X` formatting.
pub const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Whether `byte` is copied to the output unchanged: ASCII alphanumeric
/// or one of [`UNRESERVED_PUNCTUATION`]. This is the original's
/// `isalnum(c) || c == '-' || c == '_' || c == '.' || c == '~'` test,
/// evaluated on the unsigned byte value (the original passes a possibly
/// signed `char` to `isalnum`, which is undefined for bytes above
/// 0x7F; those bytes are percent-encoded here, as intended).
pub fn is_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || UNRESERVED_PUNCTUATION.contains(&byte)
}

/// Length `byte` occupies once encoded: 1 for unreserved bytes and
/// spaces, [`PERCENT_ENCODED_LEN`] for everything else.
pub fn encoded_byte_len(byte: u8) -> usize {
    if is_unreserved(byte) || byte == b' ' {
        1
    } else {
        PERCENT_ENCODED_LEN
    }
}

/// Exact length of `src` once encoded, not counting a terminating NUL.
/// Like the original C string, encoding stops at the first NUL byte.
pub fn encoded_len(src: &[u8]) -> usize {
    src.iter()
        .take_while(|&&byte| byte != 0)
        .map(|&byte| encoded_byte_len(byte))
        .sum()
}

/// Destination size that always suffices for `src`, including the
/// terminating NUL. Note the implementation's percent branch requires
/// one byte more than the strict minimum when the output ends in a
/// `%XX` sequence (it rejects `i + 3 == dst_size - 1`), so a buffer of
/// exactly this size can still be reported too small in that case; add
/// one spare byte to be safe.
pub fn required_dst_size(src: &[u8]) -> usize {
    encoded_len(src) + 1
}

/// Signature of the declared encoder: encode `src` (up to its first
/// NUL byte) into `dst`, NUL-terminating the result, and return
/// whether the whole input fit. On failure the destination holds the
/// partial encoding, still NUL-terminated.
pub type UrlEncodeFn = fn(src: &[u8], dst: &mut [u8]) -> bool;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreserved_set() {
        for byte in b"azAZ09-_.~" {
            assert!(is_unreserved(*byte), "byte {}", *byte as char);
        }
        for byte in b" +/%?#&=:@[]!$'()*,;" {
            assert!(!is_unreserved(*byte), "byte {}", *byte as char);
        }
        assert!(!is_unreserved(0x80));
        assert!(!is_unreserved(0xFF));
    }

    #[test]
    fn encoded_lengths() {
        assert_eq!(encoded_byte_len(b'a'), 1);
        assert_eq!(encoded_byte_len(b' '), 1);
        assert_eq!(encoded_byte_len(b'/'), 3);
        assert_eq!(encoded_len(b"hello world"), 11);
        assert_eq!(encoded_len(b"a/b c"), 7);
        assert_eq!(encoded_len(b""), 0);
        // Encoding stops at the first NUL, like the C string original.
        assert_eq!(encoded_len(b"ab\0cd"), 2);
        assert_eq!(required_dst_size(b"a/b"), 6);
    }
}
