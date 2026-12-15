//! Rust port of upstream Blender file `source/blender/blenlib/BLI_array_store_utils.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array_store_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Opaque array store (full type lives in the array-store module).
#[derive(Debug)]
pub struct BArrayStore {
    pub stride: i32,
    pub chunk_count: u32,
    pub size_expanded: usize,
    pub size_compacted: usize,
}
impl BArrayStore {
    pub fn create(stride: i32, chunk_count: u32) -> Self {
        Self { stride, chunk_count, size_expanded: 0, size_compacted: 0 }
    }
}
/// Stores indexed by stride minus one; `None` when not yet used.
#[derive(Default, Debug)]
pub struct BArrayStoreAtSize { pub stride_table: Vec<Option<Box<BArrayStore>>> }
fn power_of_2_max_u(mut v: u32) -> u32 {
    if v == 0 { return 0; }
    v |= v >> 1; v |= v >> 2; v |= v >> 4; v |= v >> 8; v |= v >> 16;
    v - (v >> 1)
}
const MEM_SIZE_OVERHEAD: u32 = 16;

/// Declaration-side API (implementation in `array_store_utils.cc` port).
/// Ensure a store exists for `stride` (see .cc port for sizing logic).
pub fn bli_array_store_at_size_ensure(bs: &mut BArrayStoreAtSize, stride: i32,
                                      chunk_size: i32) -> &mut BArrayStore {
    if bs.stride_table.len() < stride as usize {
        bs.stride_table.resize_with(stride as usize, || None);
    }
    let slot = &mut bs.stride_table[(stride - 1) as usize];
    if slot.is_none() {
        let size = power_of_2_max_u(chunk_size as u32 * stride as u32)
            .saturating_sub(MEM_SIZE_OVERHEAD);
        *slot = Some(Box::new(BArrayStore::create(stride, size / stride as u32)));
    }
    slot.as_mut().expect("ensured")
}
pub fn bli_array_store_at_size_get(bs: &BArrayStoreAtSize, stride: i32)
    -> Option<&BArrayStore> {
    assert!(stride > 0 && stride as usize <= bs.stride_table.len());
    bs.stride_table[(stride - 1) as usize].as_deref()
}
pub fn bli_array_store_at_size_clear(bs: &mut BArrayStoreAtSize) {
    bs.stride_table.clear();
    bs.stride_table.shrink_to_fit();
}
pub fn bli_array_store_at_size_calc_memory_usage(bs: &BArrayStoreAtSize) -> (usize, usize) {
    bs.stride_table.iter().flatten().fold((0, 0), |(e, c), s| {
        (e + s.size_expanded, c + s.size_compacted)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table() {
        let mut bs = BArrayStoreAtSize::default();
        bli_array_store_at_size_ensure(&mut bs, 2, 512);
        assert!(bli_array_store_at_size_get(&bs, 2).is_some());
        assert!(bli_array_store_at_size_get(&bs, 1).is_none());
    }
}
