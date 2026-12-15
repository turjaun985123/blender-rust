//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_math_bits_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (bit helpers) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_bits_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Returns the number of leading zero bits of `*a` and clears its highest set bit.
pub fn bitscan_reverse_clear_uint(a: &mut u32) -> i32 {
    let index = a.leading_zeros() as i32;
    *a &= !(1u32 << (31 - index));
    index
}
pub fn count_bits_i(value: i32) -> i32 {
    value.count_ones() as i32
}
pub fn count_bits_uint64(value: u64) -> i32 {
    value.count_ones() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitscan_reverse_clear_uint_test() {
        let mut a: u32 = 1234;
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 21);
        assert_eq!(a, 210);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 24);
        assert_eq!(a, 82);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 25);
        assert_eq!(a, 18);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 27);
        assert_eq!(a, 2);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 30);
        assert_eq!(a, 0);

        a = 3563987529;
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 0);
        assert_eq!(a, 1416503881);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 1);
        assert_eq!(a, 342762057);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 3);
        assert_eq!(a, 74326601);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 5);
        assert_eq!(a, 7217737);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 9);
        assert_eq!(a, 3023433);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 10);
        assert_eq!(a, 926281);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 12);
        assert_eq!(a, 401993);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 13);
        assert_eq!(a, 139849);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 14);
        assert_eq!(a, 8777);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 18);
        assert_eq!(a, 585);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 22);
        assert_eq!(a, 73);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 25);
        assert_eq!(a, 9);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 28);
        assert_eq!(a, 1);
        assert_eq!(bitscan_reverse_clear_uint(&mut a), 31);
        assert_eq!(a, 0);
    }

    #[test]
    fn pop_count() {
        {
            assert_eq!(count_bits_i(0), 0);
            assert_eq!(count_bits_uint64(0), 0);
        }
        {
            let value: i32 = (1 << 0) | (1 << 5) | (1 << 7);
            let count_32 = count_bits_i(value);
            let count_64 = count_bits_uint64(value as u64);
            assert_eq!(count_32, 3);
            assert_eq!(count_64, 3);
        }
        {
            let value: u64 = (1u64 << 0) | (1u64 << 50);
            assert_eq!(count_bits_uint64(value), 2);
        }
        {
            let value: i32 = -1;
            assert_eq!(count_bits_i(value), 32);
        }
        {
            let value: u64 = u64::MAX; // C++ `uint64_t value = -1;`
            assert_eq!(count_bits_uint64(value), 64);
        }
    }
}
