//! Rust port of upstream Blender file `source/blender/blenlib/intern/bitmap.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/bitmap.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Variable-size bit-mask bulk operations (32-bit blocks).
pub type BliBitmap = u32;
pub const BITMAP_POWER: u32 = 5;
pub const BITMAP_MASK: usize = 31;
pub const fn bitmap_num_blocks(num: usize) -> usize { (num + BITMAP_MASK) >> BITMAP_POWER }
pub const fn bli_bitmap_size(num: usize) -> usize {
    bitmap_num_blocks(num) * size_of::<BliBitmap>()
}
/// Set or clear all bits covering `bits` (whole blocks, as upstream memset).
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
    #[test] fn set_and_copy() {
        let mut a = [0u32; 3];
        bli_bitmap_set_all(&mut a, true, 40);
        assert_eq!(a, [u32::MAX, u32::MAX, 0]);
        let mut b = [0u32; 3];
        bli_bitmap_copy_all(&mut b, &a, 40);
        assert_eq!(a, b);
        bli_bitmap_set_all(&mut a, false, 40);
        assert_eq!(a[0], 0);
    }
}
