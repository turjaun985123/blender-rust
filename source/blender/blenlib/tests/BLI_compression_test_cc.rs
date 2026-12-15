//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_compression_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (transpose-delta filter, ported from
//! `intern/compression.cc`) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_compression_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub fn filter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    let mut dst_index = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let v = src[ib + it * item_size];
            dst[dst_index] = v.wrapping_sub(prev);
            prev = v;
            dst_index += 1;
        }
    }
}

pub fn unfilter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    let mut src_index = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let v = src[src_index].wrapping_add(prev);
            prev = v;
            dst[ib + it * item_size] = v;
            src_index += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_transpose_delta_test() {
        const NUM: usize = 5;
        const SIZE: usize = 3;
        let input: [u8; NUM * SIZE] = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 5, 4, 3];
        let filtered_exp: [u8; NUM * SIZE] =
            [0, 2, 6, 26, 227, 1, 2, 10, 42, 205, 1, 4, 16, 68, 170];
        let mut filtered = [0u8; NUM * SIZE];
        let mut unfiltered = [0u8; NUM * SIZE];
        filter_transpose_delta(&input, &mut filtered, NUM, SIZE);
        assert_eq!(filtered_exp, filtered);
        unfilter_transpose_delta(&filtered, &mut unfiltered, NUM, SIZE);
        assert_eq!(input, unfiltered);
    }

    fn pcg_rand(rng_state: &mut u32) -> u32 {
        let state = *rng_state;
        *rng_state = rng_state.wrapping_mul(747796405).wrapping_add(2891336453);
        let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277803737);
        (word >> 22) ^ word
    }

    #[test]
    fn filter_transpose_delta_stress() {
        let mut rng: u32 = 1;
        const SIZE: usize = 64 * 1024;
        let mut input = vec![0u8; SIZE];
        let mut filtered = vec![0u8; SIZE];
        let mut unfiltered = vec![0u8; SIZE];
        for val in input.iter_mut() {
            *val = pcg_rand(&mut rng) as u8;
        }
        let strides = [1, 2, 3, 4, 5, 8, 13, 16, 25, 48, 64, 65, 101, 300, 512, 513, SIZE];
        for stride in strides {
            let num = SIZE / stride;
            filter_transpose_delta(&input, &mut filtered, num, stride);
            unfilter_transpose_delta(&filtered, &mut unfiltered, num, stride);
            assert_eq!(&input[..num * stride], &unfiltered[..num * stride]);
        }
    }
}
