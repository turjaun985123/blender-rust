//! Rust port of upstream Blender file `source/blender/blenlib/intern/compression.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/compression.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Transpose+delta filter implementation (see the header port).
//! Byte arithmetic wraps, as in the C++ `uint8_t` code.

/// Output is first byte of all items (delta-coded), then second, etc.
pub fn filter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    debug_assert!(src.len() >= items_num * item_size);
    debug_assert!(dst.len() >= items_num * item_size);
    let mut dst_pos = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        let mut src_pos = ib;
        for _ in 0..items_num {
            let v = src[src_pos];
            dst[dst_pos] = v.wrapping_sub(prev);
            prev = v;
            src_pos += item_size;
            dst_pos += 1;
        }
    }
}

/// Inverse of [`filter_transpose_delta`].
pub fn unfilter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    debug_assert!(src.len() >= items_num * item_size);
    debug_assert!(dst.len() >= items_num * item_size);
    let mut src_pos = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        let mut dst_pos = ib;
        for _ in 0..items_num {
            let v = src[src_pos].wrapping_add(prev);
            prev = v;
            dst[dst_pos] = v;
            src_pos += 1;
            dst_pos += item_size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_transform() {
        // Items: [10, 20], [11, 25], [13, 25] -> byte0 deltas 10,1,2;
        // byte1 deltas 20,5,0.
        let src = [10u8, 20, 11, 25, 13, 25];
        let mut dst = [0u8; 6];
        filter_transpose_delta(&src, &mut dst, 3, 2);
        assert_eq!(dst, [10, 1, 2, 20, 5, 0]);
        let mut back = [0u8; 6];
        unfilter_transpose_delta(&dst, &mut back, 3, 2);
        assert_eq!(back, src);
        // Empty and single-item edge cases.
        filter_transpose_delta(&[], &mut [], 0, 4);
        let mut one = [0u8; 3];
        filter_transpose_delta(&[5, 6, 7], &mut one, 1, 3);
        assert_eq!(one, [5, 6, 7]);
    }
}
