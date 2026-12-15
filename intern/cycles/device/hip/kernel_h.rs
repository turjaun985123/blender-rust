//! Rust port of `intern/cycles/device/hip/kernel.h`: one loaded HIP
//! kernel with its occupancy figures, and the per-kernel cache.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/kernel.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

pub const BASE_INCLUDE: &str = "device/kernel.h";
pub const FORWARD_DECLS: [&str; 1] = ["HIPDevice"];

/// A single HIP function handle plus the occupancy query results used
/// for launch sizing. Handle 0 means not loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HipDeviceKernel {
    pub function: u64,
    pub num_threads_per_block: i32,
    pub min_blocks: i32,
}

impl HipDeviceKernel {
    pub fn is_loaded(&self) -> bool {
        self.function != 0
    }
    /// Blocks needed to cover a work size at the occupancy block size;
    /// 0 when the kernel is not loaded or has no block size.
    pub fn blocks_for(&self, work_size: i32) -> i32 {
        if !self.is_loaded() || self.num_threads_per_block <= 0 || work_size <= 0 {
            return 0;
        }
        (work_size + self.num_threads_per_block - 1) / self.num_threads_per_block
    }
}

/// Cache indexed by device-kernel ordinal, sized by the caller to the
/// kernel count of the build.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HipDeviceKernels {
    pub kernels: Vec<HipDeviceKernel>,
}

impl HipDeviceKernels {
    pub const OPERATIONS: [&'static str; 4] = ["load_all", "load_raytrace", "get", "available"];
    pub fn new(kernel_count: usize) -> Self {
        Self { kernels: vec![HipDeviceKernel::default(); kernel_count] }
    }
    pub fn get(&self, kernel: usize) -> Option<&HipDeviceKernel> {
        self.kernels.get(kernel)
    }
    pub fn available(&self, kernel: usize) -> bool {
        self.get(kernel).is_some_and(|k| k.is_loaded())
    }
    pub fn loaded_count(&self) -> usize {
        self.kernels.iter().filter(|k| k.is_loaded()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_basics() {
        let mut cache = HipDeviceKernels::new(4);
        assert!(!cache.available(0));
        assert!(!cache.available(99));
        cache.kernels[1] =
            HipDeviceKernel { function: 5, num_threads_per_block: 256, min_blocks: 2 };
        assert!(cache.available(1));
        assert_eq!(cache.loaded_count(), 1);
        assert_eq!(cache.get(1).unwrap().blocks_for(1000), 4);
        assert_eq!(cache.get(1).unwrap().blocks_for(0), 0);
        assert_eq!(HipDeviceKernel::default().blocks_for(100), 0);
    }
}
