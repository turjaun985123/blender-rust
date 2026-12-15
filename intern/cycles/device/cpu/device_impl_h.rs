//! Rust port of `intern/cycles/device/cpu/device_impl.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/device_impl.h";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

/// Recorded CPU-device operation (the declaration surface).
#[derive(Clone, Debug, PartialEq)]
pub enum CpuDeviceOp {
    MemAlloc,
    MemCopyTo,
    MemMoveToHost,
    MemCopyFrom { y: usize, w: usize, h: usize, elem: usize },
    MemZero,
    MemFree,
    MemOrFromDevice,
    MemAllocSubPtr { offset: usize },
    ConstCopyTo { name: String, size: usize },
    GlobalAlloc,
    GlobalFree,
    ImageAlloc,
    ImageFree,
    BuildBvh { refit: bool },
    LoadKernels { kernel_features: u64 },
}

/// CPU device declaration state: kernel globals counts, image-info
/// generations, and optional OSL/Embree/guiding handles as flags.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuDevice {
    pub thread_globals_count: usize,
    pub image_info_size: usize,
    pub old_image_info_generations: usize,
    pub has_osl_globals: bool,
    pub has_embree_device: bool,
    pub embree_traversable_set: bool,
    pub has_guiding_device: bool,
    pub ops: Vec<CpuDeviceOp>,
}

impl CpuDevice {
    pub fn new(with_osl: bool, with_embree: bool, with_guiding: bool) -> Self {
        Self {
            thread_globals_count: 0,
            image_info_size: 0,
            old_image_info_generations: 0,
            has_osl_globals: with_osl,
            has_embree_device: with_embree,
            embree_traversable_set: false,
            has_guiding_device: with_guiding,
            ops: Vec::new(),
        }
    }
    /// BVH2 always; Embree layout added when built with Embree.
    pub fn get_bvh_layout_mask(&self) -> i32 {
        let mut mask = 1 << 1;
        if self.has_embree_device {
            mask |= 1 << 4;
        }
        mask
    }
    pub fn has_unified_image_memory_all(&self) -> bool {
        true
    }
    pub fn record(&mut self, op: CpuDeviceOp) {
        self.ops.push(op);
    }
    pub fn acquire_thread_globals(&mut self, count: usize) -> usize {
        self.thread_globals_count = count;
        count
    }
    pub fn release_thread_globals(&mut self) {
        self.thread_globals_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_state() {
        let mut device = CpuDevice::new(true, true, false);
        assert_eq!(device.get_bvh_layout_mask(), (1 << 1) | (1 << 4));
        assert!(device.has_unified_image_memory_all());
        device.record(CpuDeviceOp::BuildBvh { refit: true });
        assert_eq!(device.ops.len(), 1);
        assert_eq!(device.acquire_thread_globals(8), 8);
        device.release_thread_globals();
        assert_eq!(device.thread_globals_count, 0);
    }
}
