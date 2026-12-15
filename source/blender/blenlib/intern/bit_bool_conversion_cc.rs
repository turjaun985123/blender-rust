//! Rust port of upstream Blender file `source/blender/blenlib/intern/bit_bool_conversion.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/bit_bool_conversion.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Bool bytes -> packed bits, OR-ed into the destination. Upstream
//! processes 16 bytes at once with SSE2 (`cmpeq` + `movemask`) when the
//! overshoot allowance permits; here 16-byte chunks are folded scalar-ly
//! into a `u16` mask with the same semantics (including overshoot reads
//! within the provided slices and cross-word bit insertion).
//!
//! Omissions: no SIMD intrinsics; overshoot beyond slice bounds is not
//! read (callers must include overshoot elements in the slices).

/// Mutable packed-bit view: words + first-bit offset + logical length.
#[derive(Debug)]
pub struct MutableBitSpan<'a> {
    pub words: &'a mut [u64],
    pub start_bit: usize,
    pub len: usize,
}
impl MutableBitSpan<'_> {
    pub fn set(&mut self, index: usize) {
        let bit = self.start_bit + index;
        self.words[bit / 64] |= 1u64 << (bit % 64);
    }
    pub fn get(&self, index: usize) -> bool {
        let bit = self.start_bit + index;
        self.words[bit / 64] >> (bit % 64) & 1 != 0
    }
}

fn or_bytes_into_bits(
    bytes: &[u8],
    r_bits: &mut MutableBitSpan<'_>,
    allowed_overshoot: i64,
) -> bool {
    assert!(r_bits.len >= bytes.len());
    if bytes.is_empty() {
        return false;
    }
    let mut any_true = false;
    let mut byte_i = 0usize;
    // Chunked path mirrors the SSE2 loop bounds.
    let mut iteration_end = bytes.len();
    if iteration_end % 16 > 0 && allowed_overshoot >= 16 {
        iteration_end = (iteration_end + 16) & !15;
    }
    iteration_end = iteration_end.min(bytes.len() + allowed_overshoot.max(0) as usize);
    while byte_i + 16 <= iteration_end && byte_i + 16 <= bytes.len() {
        let mut mask: u16 = 0;
        for j in 0..16 {
            if bytes[byte_i + j] != 0 {
                mask |= 1u16 << j;
            }
        }
        any_true |= mask != 0;
        let bit_pos = r_bits.start_bit + byte_i;
        let start_bit_in_int = bit_pos % 64;
        let word = bit_pos / 64;
        r_bits.words[word] |= (mask as u64) << start_bit_in_int;
        if start_bit_in_int > 64 - 16 {
            r_bits.words[word + 1] |= (mask as u64) >> (64 - start_bit_in_int);
        }
        byte_i += 16;
    }
    while byte_i < bytes.len() {
        if bytes[byte_i] != 0 {
            r_bits.set(byte_i);
            any_true = true;
        }
        byte_i += 1;
    }
    any_true
}

/// OR `bools` into `r_bits`; true if any checked bool was true.
pub fn or_bools_into_bits(
    bools: &[bool],
    r_bits: &mut MutableBitSpan<'_>,
    allowed_overshoot: i64,
) -> bool {
    // bool is one byte with values 0/1; view as bytes without copying.
    // SAFETY: bool layout is a single byte; slice length unchanged.
    let bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(bools.as_ptr().cast::<u8>(), bools.len()) };
    or_bytes_into_bits(bytes, r_bits, allowed_overshoot)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunked_and_offset() {
        let bools: Vec<bool> = (0..40).map(|i| i % 3 == 0).collect();
        let mut words = [0u64; 2];
        let mut span = MutableBitSpan { words: &mut words, start_bit: 60, len: 40 };
        assert!(or_bools_into_bits(&bools, &mut span, 16));
        for (i, &b) in bools.iter().enumerate() {
            assert_eq!(span.get(i), b, "index {i}");
        }
    }
    #[test]
    fn empty_and_all_false() {
        let mut words = [0u64; 1];
        let mut span = MutableBitSpan { words: &mut words, start_bit: 0, len: 4 };
        assert!(!or_bools_into_bits(&[false; 4], &mut span, 0));
        let mut span = MutableBitSpan { words: &mut words, start_bit: 0, len: 0 };
        assert!(!or_bools_into_bits(&[], &mut span, 0));
    }
}
