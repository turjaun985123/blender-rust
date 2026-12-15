//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_compute_context_cache_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Forward declaration of `ComputeContextCache` so headers can hold a
//! reference without the full definition; here an opaque handle type.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_compute_context_cache_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 15;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::marker::PhantomData;

/// Opaque forward-declared cache handle. The full type lives in
/// `BKE_compute_context_cache_hh`; this handle only carries identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComputeContextCacheRef {
    id: u64,
    _marker: PhantomData<*const ()>,
}
impl ComputeContextCacheRef {
    pub fn new(id: u64) -> Self { Self { id, _marker: PhantomData } }
    pub fn id(&self) -> u64 { self.id }
    pub fn is_null(&self) -> bool { self.id == 0 }
    pub const NULL: Self = Self { id: 0, _marker: PhantomData };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handle() {
        assert!(ComputeContextCacheRef::NULL.is_null());
        assert_eq!(ComputeContextCacheRef::new(7).id(), 7);
    }
}
