//! Rust counterpart of upstream Blender file `intern/utfconv/utfconv.hh`.
//!
//! Declarations of the UTF-8 / UTF-16 conversion helpers used for
//! Windows paths. Note from the original: the UTF-8 produced may not
//! be RFC 3629 compliant (as with Linux paths), since invalid UTF-16
//! (allowed in WIN32 paths, e.g. lone surrogates) is converted instead
//! of being dropped, so it can be converted back. This matches
//! CPython's WIN32 file-system encoding (PEP 529).
//!
//! The implementation lives in the `utfconv.cc` counterpart; this file
//! carries the declared interface: the error flags, the function
//! signatures (with `wchar_t` as `u16`, its Windows width, and C
//! strings as NUL-terminated byte/unit slices, `None` for a null
//! pointer), and the `UTF16_ENCODE` / `UTF16_UN_ENCODE` pairing as an
//! RAII guard.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/utfconv/utfconv.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Error occurs when a required parameter is missing (null pointer or
/// zero size).
pub const UTF_ERROR_NULL_IN: i32 = 1 << 0;

/// Error if a character is in an illegal UTF range (a lead byte that
/// starts no valid UTF-8 sequence).
pub const UTF_ERROR_ILLCHAR: i32 = 1 << 1;

/// Passed size is too small. The output is a legal string with
/// characters missing at the end.
pub const UTF_ERROR_SMALL: i32 = 1 << 2;

/// Error if a sequence is broken and doesn't finish (a non-continuation
/// byte where a continuation byte was expected).
pub const UTF_ERROR_ILLSEQ: i32 = 1 << 3;

/// All declared error flags.
pub const UTF_ERRORS: &[i32] = &[
    UTF_ERROR_NULL_IN,
    UTF_ERROR_ILLCHAR,
    UTF_ERROR_SMALL,
    UTF_ERROR_ILLSEQ,
];

/// Name of a single error flag, for diagnostics.
pub fn utf_error_name(flag: i32) -> Option<&'static str> {
    match flag {
        UTF_ERROR_NULL_IN => Some("UTF_ERROR_NULL_IN"),
        UTF_ERROR_ILLCHAR => Some("UTF_ERROR_ILLCHAR"),
        UTF_ERROR_SMALL => Some("UTF_ERROR_SMALL"),
        UTF_ERROR_ILLSEQ => Some("UTF_ERROR_ILLSEQ"),
        _ => None,
    }
}

/// Names of every flag set in an error mask returned by a conversion,
/// in declaration order.
pub fn utf_error_names(mask: i32) -> Vec<&'static str> {
    UTF_ERRORS
        .iter()
        .filter(|&&flag| mask & flag != 0)
        .filter_map(|&flag| utf_error_name(flag))
        .collect()
}

/// Signature of `count_utf_8_from_16`: bytes required for the UTF-8
/// form of a NUL-terminated UTF-16 string, including the terminating
/// NUL; 0 for a null input.
pub type CountUtf8From16Fn = fn(string16: Option<&[u16]>) -> usize;

/// Signature of `count_utf_16_from_8`: UTF-16 units required for the
/// UTF-16 form of a NUL-terminated UTF-8 string, including the
/// terminating NUL; 0 for a null input.
pub type CountUtf16From8Fn = fn(string8: Option<&[u8]>) -> usize;

/// Signature of `conv_utf_16_to_8`: convert into `out8` (whose length
/// is the allocated size in bytes), NUL-terminate, and return the
/// error mask.
pub type ConvUtf16To8Fn = fn(in16: Option<&[u16]>, out8: Option<&mut [u8]>) -> i32;

/// Signature of `conv_utf_8_to_16`: convert into `out16` (whose length
/// is the allocated size in UTF-16 units), NUL-terminate, and return
/// the error mask.
pub type ConvUtf8To16Fn = fn(in8: Option<&[u8]>, out16: Option<&mut [u16]>) -> i32;

/// Signature of `alloc_utf_8_from_16`: allocate (with `add` extra
/// bytes) and convert; `None` for a null input.
pub type AllocUtf8From16Fn = fn(in16: Option<&[u16]>, add: usize) -> Option<Vec<u8>>;

/// Signature of `alloc_utf16_from_8`: allocate (with `add` extra
/// UTF-16 units) and convert; `None` for a null input.
pub type AllocUtf16From8Fn = fn(in8: Option<&[u8]>, add: usize) -> Option<Vec<u16>>;

/// RAII form of the `UTF16_ENCODE(in8str)` / `UTF16_UN_ENCODE(in8str)`
/// macro pair: holds the allocated UTF-16 form of a UTF-8 string (the
/// `<name>_16` variable) for a scope and frees it on drop, in the
/// reverse order the macros require when several are live. `None`
/// corresponds to the null pointer a null input produces; callers
/// check [`Utf16Encoded::as_slice`] before use, as the original checks
/// `if (name_16)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utf16Encoded {
    units: Option<Vec<u16>>,
}

impl Utf16Encoded {
    /// Wrap an allocated conversion result.
    pub fn new(units: Option<Vec<u16>>) -> Utf16Encoded {
        Utf16Encoded { units }
    }

    /// The NUL-terminated UTF-16 units, if the conversion allocated.
    pub fn as_slice(&self) -> Option<&[u16]> {
        self.units.as_deref()
    }

    /// Whether the conversion allocated (the original's `if (name_16)`).
    pub fn is_allocated(&self) -> bool {
        self.units.is_some()
    }

    /// Consume the guard and return the allocation, transferring the
    /// freeing responsibility to the caller.
    pub fn into_inner(self) -> Option<Vec<u16>> {
        self.units
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_flag_values() {
        assert_eq!(UTF_ERROR_NULL_IN, 1);
        assert_eq!(UTF_ERROR_ILLCHAR, 2);
        assert_eq!(UTF_ERROR_SMALL, 4);
        assert_eq!(UTF_ERROR_ILLSEQ, 8);
        assert_eq!(utf_error_name(UTF_ERROR_SMALL), Some("UTF_ERROR_SMALL"));
        assert_eq!(utf_error_name(0), None);
        assert_eq!(utf_error_name(16), None);
    }

    #[test]
    fn error_mask_names() {
        assert!(utf_error_names(0).is_empty());
        assert_eq!(
            utf_error_names(UTF_ERROR_ILLCHAR | UTF_ERROR_SMALL),
            vec!["UTF_ERROR_ILLCHAR", "UTF_ERROR_SMALL"]
        );
    }

    #[test]
    fn encode_guard() {
        let encoded = Utf16Encoded::new(Some(vec![0x61, 0]));
        assert!(encoded.is_allocated());
        assert_eq!(encoded.as_slice(), Some(&[0x61, 0][..]));
        assert_eq!(encoded.into_inner(), Some(vec![0x61, 0]));

        let null = Utf16Encoded::new(None);
        assert!(!null.is_allocated());
        assert_eq!(null.as_slice(), None);
    }
}
