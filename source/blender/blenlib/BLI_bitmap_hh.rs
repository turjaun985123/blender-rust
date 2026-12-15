//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bitmap.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bitmap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicU32, Ordering};

/// One bitmap block: 32 bits. The bitmap itself does not track its size.
pub type BliBitmap = u32;
pub const BITMAP_POWER: u32 = 5;
pub const BITMAP_MASK: usize = 31;
/// Number of blocks needed to hold `num` bits.
pub const fn bitmap_num_blocks(num: usize) -> usize { (num + BITMAP_MASK) >> BITMAP_POWER }
/// Size in bytes used to hold `num` bits.
pub const fn bli_bitmap_size(num: usize) -> usize { bitmap_num_blocks(num) * size_of::<BliBitmap>() }
/// Allocate a zeroed bitmap for `num` bits (upstream `BLI_BITMAP_NEW`).
pub fn bli_bitmap_new(num: usize) -> Vec<BliBitmap> { vec![0; bitmap_num_blocks(num)] }

#[inline] fn block_bit(index: usize) -> (usize, u32) {
    (index >> BITMAP_POWER, 1u32 << (index & BITMAP_MASK))
}
/// Raw test: non-zero when the bit is set.
pub fn bli_bitmap_test(bitmap: &[BliBitmap], index: usize) -> u32 {
    let (b, m) = block_bit(index); bitmap[b] & m
}
pub fn bli_bitmap_test_bool(bitmap: &[BliBitmap], index: usize) -> bool {
    bli_bitmap_test(bitmap, index) != 0
}
/// Atomically set the bit; returns the previous raw masked value.
pub fn bli_bitmap_test_and_set_atomic(bitmap: &[AtomicU32], index: usize) -> u32 {
    let (b, m) = block_bit(index);
    bitmap[b].fetch_or(m, Ordering::SeqCst) & m
}
pub fn bli_bitmap_enable(bitmap: &mut [BliBitmap], index: usize) {
    let (b, m) = block_bit(index); bitmap[b] |= m;
}
pub fn bli_bitmap_disable(bitmap: &mut [BliBitmap], index: usize) {
    let (b, m) = block_bit(index); bitmap[b] &= !m;
}
pub fn bli_bitmap_set(bitmap: &mut [BliBitmap], index: usize, set: bool) {
    if set { bli_bitmap_enable(bitmap, index) } else { bli_bitmap_disable(bitmap, index) }
}
/// Set or clear all bits (whole blocks covering `bits`, as upstream memset).
pub fn bli_bitmap_set_all(bitmap: &mut [BliBitmap], set: bool, bits: usize) {
    let n = bitmap_num_blocks(bits).min(bitmap.len());
    bitmap[..n].fill(if set { u32::MAX } else { 0 });
}
pub fn bli_bitmap_copy_all(dst: &mut [BliBitmap], src: &[BliBitmap], bits: usize) {
    let n = bitmap_num_blocks(bits).min(dst.len()).min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bits() {
        let mut bm = bli_bitmap_new(70);
        assert_eq!(bm.len(), 3);
        bli_bitmap_enable(&mut bm, 33);
        assert!(bli_bitmap_test_bool(&bm, 33));
        bli_bitmap_set(&mut bm, 33, false);
        assert!(!bli_bitmap_test_bool(&bm, 33));
        bli_bitmap_set_all(&mut bm, true, 70);
        assert!(bli_bitmap_test_bool(&bm, 69));
        let at: Vec<AtomicU32> = (0..2).map(|_| AtomicU32::new(0)).collect();
        assert_eq!(bli_bitmap_test_and_set_atomic(&at, 5), 0);
        assert_ne!(bli_bitmap_test_and_set_atomic(&at, 5), 0);
    }
}
