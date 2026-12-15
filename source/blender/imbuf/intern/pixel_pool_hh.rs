//! Pixel-pool allocation interface. A fresh sharing identity per
//! allocation, even on reuse, so weak refs cannot confuse reused memory.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/pixel_pool.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: allocation in pixel_pool_cc; sharing identity is a generation counter";
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);
#[derive(Debug)]
pub struct PixelPoolAllocation {
    pub data: Vec<u8>, pub generation: u64,
    pub alignment: usize, pub pooled: bool,
}
impl PixelPoolAllocation {
    pub fn new(data: Vec<u8>, alignment: usize, pooled: bool) -> Self {
        Self { data, generation: NEXT_GENERATION.fetch_add(1, Ordering::Relaxed), alignment, pooled } }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn generations_differ(){
        let a=PixelPoolAllocation::new(vec![0;4],0,false);
        let b=PixelPoolAllocation::new(vec![0;4],0,false);
        assert_ne!(a.generation,b.generation); } }
