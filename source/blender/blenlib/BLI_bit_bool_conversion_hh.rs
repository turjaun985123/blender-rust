//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_bool_conversion.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_bool_conversion.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Declaration of bool-to-bit conversion (implementation in
//! `intern/bit_bool_conversion.cc`).

/// A mutable view over packed bits: `words` plus the bit offset of the
/// first logical bit (upstream `MutableBitSpan`).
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

/// OR `bools` into `r_bits` (pre-zero it for a pure conversion).
/// `allowed_overshoot` permits reading/writing that many elements past the
/// end for chunked processing; returns true if any checked bool (including
/// overshoot) was true. See the `.cc` port for the implementation.
pub fn or_bools_into_bits(bools: &[bool], r_bits: &mut MutableBitSpan<'_>, _allowed_overshoot: i64) -> bool {
    assert!(r_bits.len >= bools.len());
    let mut any = false;
    for (i, &b) in bools.iter().enumerate() {
        if b {
            r_bits.set(i);
            any = true;
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic() {
        let mut words = [0u64; 2];
        let mut span = MutableBitSpan { words: &mut words, start_bit: 3, len: 5 };
        assert!(or_bools_into_bits(&[true, false, true, false, false], &mut span, 0));
        assert!(span.get(0) && !span.get(1) && span.get(2));
    }
}
