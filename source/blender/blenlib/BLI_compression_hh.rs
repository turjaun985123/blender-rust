//! Rust port of upstream Blender file `source/blender/blenlib/BLI_compression.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_compression.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Lossless-compression preprocessing: transpose an array of fixed-size
//! items into per-byte streams, delta-encoding each stream, so smoothly
//! varying data compresses better with a general-purpose compressor.
//! Implementation is in the `intern/compression.cc` port; provided here
//! too so the header port stands alone.

/// Transform `src` (items_num * item_size bytes) into `dst`.
pub fn filter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    debug_assert!(src.len() >= items_num * item_size);
    debug_assert!(dst.len() >= items_num * item_size);
    let mut out = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let v = src[it * item_size + ib];
            dst[out] = v.wrapping_sub(prev);
            prev = v;
            out += 1;
        }
    }
}

/// Reverse [`filter_transpose_delta`].
pub fn unfilter_transpose_delta(src: &[u8], dst: &mut [u8], items_num: usize, item_size: usize) {
    debug_assert!(src.len() >= items_num * item_size);
    debug_assert!(dst.len() >= items_num * item_size);
    let mut input = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let v = src[input].wrapping_add(prev);
            prev = v;
            dst[it * item_size + ib] = v;
            input += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let src: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(37)).collect();
        let mut filtered = vec![0u8; 64];
        let mut back = vec![0u8; 64];
        filter_transpose_delta(&src, &mut filtered, 16, 4);
        unfilter_transpose_delta(&filtered, &mut back, 16, 4);
        assert_eq!(back, src);
        // Smooth data: deltas are small.
        let smooth: Vec<u8> = (0..16u8).flat_map(|i| [i, i, i, i]).collect();
        filter_transpose_delta(&smooth, &mut filtered, 16, 4);
        assert!(filtered.iter().all(|&b| b <= 1));
    }
}
