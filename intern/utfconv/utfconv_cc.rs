//! Rust counterpart of upstream Blender file `intern/utfconv/utfconv.cc`.
//!
//! Implementation of the UTF-8 / UTF-16 converters declared in
//! `utfconv.hh`, used for Windows paths. The conversion is deliberately
//! not strict RFC 3629: lone UTF-16 surrogates are encoded as ordinary
//! 3-byte UTF-8 sequences (CESU-8 style) and decode back to the same
//! surrogate units, so invalid WIN32 paths round-trip, matching
//! CPython's WIN32 file-system encoding (PEP 529).
//!
//! This file is self-contained (not module-wired), so the error flags
//! from the header counterpart are restated here. `wchar_t` is `u16`
//! (its Windows width). C strings become slices read up to the first
//! NUL element or the end of the slice, whichever comes first; `None`
//! is a null pointer. The original's quirks are preserved: overlong
//! encodings of U+0000 and code points at or above U+110000 are
//! silently dropped, a sequence truncated by the end of the input sets
//! no error flag, a byte that breaks a sequence is consumed rather
//! than reprocessed, and the allocating forms zero-fill the `add`
//! extra elements the original left uninitialized.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/utfconv/utfconv.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 276;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Error occurs when a required parameter is missing (null pointer or
/// zero size). Restated from the header counterpart.
pub const UTF_ERROR_NULL_IN: i32 = 1 << 0;

/// Error if a character is in an illegal UTF range. Restated from the
/// header counterpart.
pub const UTF_ERROR_ILLCHAR: i32 = 1 << 1;

/// Passed size is too small; the output is a legal string with
/// characters missing at the end. Restated from the header counterpart.
pub const UTF_ERROR_SMALL: i32 = 1 << 2;

/// Error if a sequence is broken and doesn't finish. Restated from the
/// header counterpart.
pub const UTF_ERROR_ILLSEQ: i32 = 1 << 3;

/// UTF-16 unit at `index`, or NUL past the end of the slice (the C
/// string terminator).
fn unit_at(string16: &[u16], index: usize) -> u16 {
    string16.get(index).copied().unwrap_or(0)
}

/// Byte at `index`, or NUL past the end of the slice.
fn byte_at(string8: &[u8], index: usize) -> u8 {
    string8.get(index).copied().unwrap_or(0)
}

/// Whether the unit at `index` starts a surrogate pair: a high
/// surrogate followed by a low surrogate. Lone surrogates (including a
/// high surrogate at the end of the string) are not pairs and convert
/// as single 3-byte sequences.
fn is_surrogate_pair(string16: &[u16], index: usize) -> bool {
    let u = unit_at(string16, index);
    (0xD800..0xDC00).contains(&u) && (0xDC00..0xE000).contains(&unit_at(string16, index + 1))
}

/// Count how many bytes are required for the UTF-8 form of a
/// NUL-terminated UTF-16 string, including the terminating NUL.
/// Returns 0 for a null input.
pub fn count_utf_8_from_16(string16: Option<&[u16]>) -> usize {
    let string16 = match string16 {
        Some(string16) => string16,
        None => return 0,
    };
    let mut count = 0usize;
    let mut i = 0usize;
    loop {
        let u = unit_at(string16, i);
        if u == 0 {
            break;
        }
        if u < 0x0080 {
            count += 1;
        } else if u < 0x0800 {
            count += 2;
        } else if is_surrogate_pair(string16, i) {
            i += 1;
            count += 4;
        } else {
            count += 3;
        }
        i += 1;
    }
    count + 1
}

/// Classify a UTF-8 lead byte: `Some((continuations, initial_bits))`
/// for a 2/3/4-byte lead, `None` for ASCII and for bytes that start no
/// valid sequence.
fn lead_byte(u: u8) -> Option<(i32, u32)> {
    if u & 0xE0 == 0xC0 {
        Some((1, (u & 0x1F) as u32))
    } else if u & 0xF0 == 0xE0 {
        Some((2, (u & 0x0F) as u32))
    } else if u & 0xF8 == 0xF0 {
        Some((3, (u & 0x07) as u32))
    } else {
        None
    }
}

/// Count how many UTF-16 units are required for the UTF-16 form of a
/// NUL-terminated UTF-8 string, including the terminating NUL.
/// Returns 0 for a null input. Invalid lead bytes are skipped, broken
/// sequences and out-of-range code points (including overlong U+0000)
/// count as nothing, mirroring the converter.
pub fn count_utf_16_from_8(string8: Option<&[u8]>) -> usize {
    let string8 = match string8 {
        Some(string8) => string8,
        None => return 0,
    };
    let mut count = 0usize;
    let mut seq_type = 0i32;
    let mut u32_acc = 0u32;
    let mut i = 0usize;
    loop {
        let u = byte_at(string8, i);
        if u == 0 {
            break;
        }
        i += 1;
        if seq_type == 0 {
            if u & 0x80 == 0 {
                count += 1;
                u32_acc = 0;
                continue;
            }
            match lead_byte(u) {
                Some((continuations, bits)) => {
                    seq_type = continuations;
                    u32_acc = bits;
                }
                None => {}
            }
            continue;
        }
        if u & 0xC0 == 0x80 {
            u32_acc = (u32_acc << 6) | (u & 0x3F) as u32;
            seq_type -= 1;
        } else {
            u32_acc = 0;
            seq_type = 0;
        }
        if seq_type == 0 {
            if u32_acc > 0 && u32_acc < 0x10000 {
                count += 1;
            } else if (0x10000..0x110000).contains(&u32_acc) {
                count += 2;
            }
            u32_acc = 0;
        }
    }
    count + 1
}

/// Convert a NUL-terminated UTF-16 string into `out8`, whose length is
/// the allocated size in bytes. The output is always NUL-terminated
/// (both at the end of the converted text and at the last byte of the
/// buffer, as in the original). Returns the error mask: only
/// [`UTF_ERROR_NULL_IN`] (null input/output or zero size) and
/// [`UTF_ERROR_SMALL`] (input left over) can occur in this direction.
pub fn conv_utf_16_to_8(in16: Option<&[u16]>, out8: Option<&mut [u8]>) -> i32 {
    let (in16, out8) = match (in16, out8) {
        (Some(in16), Some(out8)) if !out8.is_empty() => (in16, out8),
        _ => return UTF_ERROR_NULL_IN,
    };
    // Index of the reserved terminating-NUL slot; text stays below it.
    let out_end = out8.len() - 1;
    let mut err = 0;
    let mut i = 0usize;
    let mut o = 0usize;
    while o < out_end {
        let u = unit_at(in16, i);
        if u == 0 {
            break;
        }
        if u < 0x0080 {
            out8[o] = u as u8;
        } else if u < 0x0800 {
            if o + 1 >= out_end {
                break;
            }
            out8[o] = 0xC0 | ((u >> 6) as u8 & 0x1F);
            o += 1;
            out8[o] = 0x80 | (u as u8 & 0x3F);
        } else if !is_surrogate_pair(in16, i) {
            if o + 2 >= out_end {
                break;
            }
            out8[o] = 0xE0 | ((u >> 12) as u8 & 0x0F);
            out8[o + 1] = 0x80 | ((u >> 6) as u8 & 0x3F);
            o += 2;
            out8[o] = 0x80 | (u as u8 & 0x3F);
        } else {
            // The original advances past the high surrogate before the
            // size check, so on failure the low surrogate is what
            // remains unconsumed (and still sets UTF_ERROR_SMALL).
            i += 1;
            let u2 = unit_at(in16, i);
            if o + 3 >= out_end {
                break;
            }
            let uc = 0x10000 + (u2 as u32 - 0xDC00) + ((u as u32 - 0xD800) << 10);
            out8[o] = 0xF0 | ((uc >> 18) as u8 & 0x07);
            out8[o + 1] = 0x80 | ((uc >> 12) as u8 & 0x3F);
            out8[o + 2] = 0x80 | ((uc >> 6) as u8 & 0x3F);
            o += 3;
            out8[o] = 0x80 | (uc as u8 & 0x3F);
        }
        i += 1;
        o += 1;
    }
    out8[o] = 0;
    out8[out_end] = 0;
    if unit_at(in16, i) != 0 {
        err |= UTF_ERROR_SMALL;
    }
    err
}

/// Convert a NUL-terminated UTF-8 string into `out16`, whose length is
/// the allocated size in UTF-16 units. The output is always
/// NUL-terminated. Returns the error mask. Invalid lead bytes set
/// [`UTF_ERROR_ILLCHAR`] and are skipped; a non-continuation byte
/// inside a sequence sets [`UTF_ERROR_ILLSEQ`] and is consumed;
/// overlong U+0000 and code points at or above U+110000 are dropped
/// without an error; a sequence truncated by the end of the input sets
/// no error. Surrogate code points decoded from 3-byte sequences are
/// written as-is, so lone surrogates round-trip.
pub fn conv_utf_8_to_16(in8: Option<&[u8]>, out16: Option<&mut [u16]>) -> i32 {
    let (in8, out16) = match (in8, out16) {
        (Some(in8), Some(out16)) if !out16.is_empty() => (in8, out16),
        _ => return UTF_ERROR_NULL_IN,
    };
    let out_end = out16.len() - 1;
    let mut err = 0;
    let mut seq_type = 0i32;
    let mut u32_acc = 0u32;
    let mut i = 0usize;
    let mut o = 0usize;
    while o < out_end {
        let u = byte_at(in8, i);
        if u == 0 {
            break;
        }
        if seq_type == 0 {
            if u & 0x80 == 0 {
                out16[o] = u as u16;
                o += 1;
                u32_acc = 0;
                i += 1;
                continue;
            }
            match lead_byte(u) {
                Some((continuations, bits)) => {
                    seq_type = continuations;
                    u32_acc = bits;
                }
                None => {
                    err |= UTF_ERROR_ILLCHAR;
                }
            }
            i += 1;
            continue;
        }
        if u & 0xC0 == 0x80 {
            u32_acc = (u32_acc << 6) | (u & 0x3F) as u32;
            seq_type -= 1;
        } else {
            u32_acc = 0;
            seq_type = 0;
            err |= UTF_ERROR_ILLSEQ;
        }
        if seq_type == 0 {
            if u32_acc > 0 && u32_acc < 0x10000 {
                out16[o] = u32_acc as u16;
                o += 1;
            } else if (0x10000..0x110000).contains(&u32_acc) {
                if o + 1 >= out_end {
                    // Break with `i` still on the final continuation
                    // byte, as in the original, so UTF_ERROR_SMALL is
                    // set below.
                    break;
                }
                let v = u32_acc - 0x10000;
                out16[o] = 0xD800 + (v >> 10) as u16;
                o += 1;
                out16[o] = 0xDC00 + (v & 0x3FF) as u16;
                o += 1;
            }
            u32_acc = 0;
        }
        i += 1;
    }
    out16[o] = 0;
    out16[out_end] = 0;
    if byte_at(in8, i) != 0 {
        err |= UTF_ERROR_SMALL;
    }
    err
}

/// Whether every byte of the NUL-terminated string is ASCII. Dead code
/// in the original (inside `#if 0`, marked unused); implemented here
/// for completeness.
pub fn is_ascii(in8: &[u8]) -> bool {
    for &byte in in8 {
        if byte == 0 {
            break;
        }
        if byte & 0x80 != 0 {
            return false;
        }
    }
    true
}

/// Counterpart of the original's `utf_8_cut_end`, which is dead code
/// (inside `#if 0`) and incomplete even there: it null-checks, reads
/// the byte at `maxcutpoint`, and does nothing with it. Ported
/// faithfully as a no-op (with the read made bounds-safe) rather than
/// inventing truncation semantics upstream never had.
pub fn utf_8_cut_end(inout8: Option<&mut [u8]>, maxcutpoint: usize) {
    if let Some(inout8) = inout8 {
        let _cc = inout8.get(maxcutpoint).copied();
    }
}

/// Allocate and convert a NUL-terminated UTF-16 string to UTF-8, with
/// `add` extra bytes allocated past the terminating NUL (zero-filled
/// here; uninitialized in the original). Returns `None` for a null
/// input.
pub fn alloc_utf_8_from_16(in16: Option<&[u16]>, add: usize) -> Option<Vec<u8>> {
    let bsize = count_utf_8_from_16(in16);
    if bsize == 0 {
        return None;
    }
    let mut out8 = vec![0u8; bsize + add];
    conv_utf_16_to_8(in16, Some(&mut out8[..bsize]));
    Some(out8)
}

/// Allocate and convert a NUL-terminated UTF-8 string to UTF-16, with
/// `add` extra units allocated past the terminating NUL (zero-filled
/// here; uninitialized in the original). Returns `None` for a null
/// input.
pub fn alloc_utf16_from_8(in8: Option<&[u8]>, add: usize) -> Option<Vec<u16>> {
    let bsize = count_utf_16_from_8(in8);
    if bsize == 0 {
        return None;
    }
    let mut out16 = vec![0u16; bsize + add];
    conv_utf_8_to_16(in8, Some(&mut out16[..bsize]));
    Some(out16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_include_terminator() {
        // "a" + U+00E9 + U+20AC + U+1F600 (surrogate pair) + NUL.
        let s16 = [0x61, 0xE9, 0x20AC, 0xD83D, 0xDE00, 0];
        assert_eq!(count_utf_8_from_16(Some(&s16)), 1 + 2 + 3 + 4 + 1);
        let s8 = "a\u{e9}\u{20ac}\u{1f600}".as_bytes();
        assert_eq!(count_utf_16_from_8(Some(s8)), 1 + 1 + 1 + 2 + 1);
        assert_eq!(count_utf_8_from_16(Some(&[0])), 1);
        assert_eq!(count_utf_16_from_8(Some(b"")), 1);
        assert_eq!(count_utf_8_from_16(None), 0);
        assert_eq!(count_utf_16_from_8(None), 0);
    }

    #[test]
    fn convert_16_to_8() {
        let mut out = [0xEEu8; 16];
        let err = conv_utf_16_to_8(Some(&[0x61, 0xE9, 0x20AC, 0xD83D, 0xDE00, 0]), Some(&mut out));
        assert_eq!(err, 0);
        assert_eq!(
            &out[..11],
            b"a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80\0".as_slice()
        );
    }

    #[test]
    fn convert_8_to_16() {
        let mut out = [0xEEEEu16; 16];
        let err = conv_utf_8_to_16(Some("a\u{e9}\u{20ac}\u{1f600}".as_bytes()), Some(&mut out));
        assert_eq!(err, 0);
        assert_eq!(&out[..6], &[0x61, 0xE9, 0x20AC, 0xD83D, 0xDE00, 0]);
    }

    #[test]
    fn lone_surrogates_round_trip() {
        // Lone high surrogate -> 3-byte sequence -> same unit back.
        let mut out8 = [0u8; 8];
        assert_eq!(conv_utf_16_to_8(Some(&[0xD800, 0]), Some(&mut out8)), 0);
        assert_eq!(&out8[..4], &[0xED, 0xA0, 0x80, 0]);
        let mut out16 = [0u16; 8];
        assert_eq!(conv_utf_8_to_16(Some(&out8), Some(&mut out16)), 0);
        assert_eq!(&out16[..2], &[0xD800, 0]);
        // Lone low surrogate and a high surrogate before ASCII too.
        assert_eq!(count_utf_8_from_16(Some(&[0xDC00, 0])), 4);
        assert_eq!(count_utf_8_from_16(Some(&[0xD800, 0x61, 0])), 3 + 1 + 1);
    }

    #[test]
    fn null_and_empty_arguments() {
        let mut out8 = [0u8; 4];
        assert_eq!(conv_utf_16_to_8(None, Some(&mut out8)), UTF_ERROR_NULL_IN);
        assert_eq!(conv_utf_16_to_8(Some(&[0x61]), None), UTF_ERROR_NULL_IN);
        let mut empty: [u8; 0] = [];
        assert_eq!(
            conv_utf_16_to_8(Some(&[0x61]), Some(&mut empty)),
            UTF_ERROR_NULL_IN
        );
        let mut out16 = [0u16; 4];
        assert_eq!(conv_utf_8_to_16(None, Some(&mut out16)), UTF_ERROR_NULL_IN);
        assert_eq!(alloc_utf_8_from_16(None, 0), None);
        assert_eq!(alloc_utf16_from_8(None, 0), None);
    }

    #[test]
    fn small_output_16_to_8() {
        // 3-byte char needs 4 bytes including NUL.
        let mut out = [0xEEu8; 3];
        let err = conv_utf_16_to_8(Some(&[0x20AC, 0]), Some(&mut out));
        assert_eq!(err, UTF_ERROR_SMALL);
        assert_eq!(out, [0, 0xEE, 0]);
        let mut out = [0u8; 4];
        assert_eq!(conv_utf_16_to_8(Some(&[0x20AC, 0]), Some(&mut out)), 0);
        assert_eq!(out, [0xE2, 0x82, 0xAC, 0]);
        // Surrogate pair needs 5 bytes; at 4 nothing is written.
        let mut out = [0xEEu8; 4];
        let err = conv_utf_16_to_8(Some(&[0xD83D, 0xDE00, 0]), Some(&mut out));
        assert_eq!(err, UTF_ERROR_SMALL);
        assert_eq!(out[0], 0);
        // Plain text truncated mid-string.
        let mut out = [0u8; 3];
        let err = conv_utf_16_to_8(Some(&[0x61, 0x62, 0x63, 0]), Some(&mut out));
        assert_eq!(err, UTF_ERROR_SMALL);
        assert_eq!(out, [b'a', b'b', 0]);
    }

    #[test]
    fn small_output_8_to_16() {
        // A surrogate pair needs 3 units including NUL.
        let mut out = [0xEEEEu16; 2];
        let err = conv_utf_8_to_16(Some("\u{1f600}".as_bytes()), Some(&mut out));
        assert_eq!(err, UTF_ERROR_SMALL);
        assert_eq!(out, [0, 0]);
        let mut out = [0u16; 3];
        assert_eq!(
            conv_utf_8_to_16(Some("\u{1f600}".as_bytes()), Some(&mut out)),
            0
        );
        assert_eq!(out, [0xD83D, 0xDE00, 0]);
    }

    #[test]
    fn illegal_and_broken_sequences() {
        // 0xFF starts no sequence: skipped with ILLCHAR.
        let mut out = [0u16; 8];
        let err = conv_utf_8_to_16(Some(&[0xFF, b'a', 0]), Some(&mut out));
        assert_eq!(err, UTF_ERROR_ILLCHAR);
        assert_eq!(&out[..2], &[0x61, 0]);
        // '(' breaks the sequence and is consumed; 'b' survives.
        let mut out = [0u16; 8];
        let err = conv_utf_8_to_16(Some(&[0xC3, b'(', b'b', 0]), Some(&mut out));
        assert_eq!(err, UTF_ERROR_ILLSEQ);
        assert_eq!(&out[..2], &[0x62, 0]);
        // Overlong U+0000 is dropped silently.
        let mut out = [0u16; 8];
        let err = conv_utf_8_to_16(Some(&[0xC0, 0x80, b'a', 0]), Some(&mut out));
        assert_eq!(err, 0);
        assert_eq!(&out[..2], &[0x61, 0]);
        assert_eq!(count_utf_16_from_8(Some(&[0xC0, 0x80, 0])), 1);
        // A sequence truncated by end of input sets no error.
        let mut out = [0u16; 8];
        let err = conv_utf_8_to_16(Some(&[0xE2, 0x82, 0]), Some(&mut out));
        assert_eq!(err, 0);
        assert_eq!(out[0], 0);
        assert_eq!(count_utf_16_from_8(Some(&[0xE2, 0x82, 0])), 1);
    }

    #[test]
    fn allocating_forms() {
        assert_eq!(
            alloc_utf16_from_8(Some(b"ab"), 2),
            Some(vec![0x61, 0x62, 0, 0, 0])
        );
        assert_eq!(
            alloc_utf_8_from_16(Some(&[0x61, 0xE9, 0]), 1),
            Some(vec![b'a', 0xC3, 0xA9, 0, 0])
        );
        assert_eq!(alloc_utf_8_from_16(Some(&[0]), 0), Some(vec![0]));
        assert_eq!(alloc_utf16_from_8(Some(b""), 0), Some(vec![0]));
    }

    #[test]
    fn dead_helpers() {
        assert!(is_ascii(b"plain text\0\xff"));
        assert!(!is_ascii("caf\u{e9}".as_bytes()));
        let mut buf = *b"abc";
        utf_8_cut_end(Some(&mut buf), 2);
        assert_eq!(buf, *b"abc");
        utf_8_cut_end(None, 0);
    }
}
