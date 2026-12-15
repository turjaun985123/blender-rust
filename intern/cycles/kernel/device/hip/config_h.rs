//! Rust port of upstream Blender file `intern/cycles/kernel/device/hip/config.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hip/config.h";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

/// Launch bounds for HIP: occupancy limits and the tunable kernel
/// block size / register cap, with the header's sanity checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaunchConfig {
    pub multiprocessor_max_registers: u32, pub multiprocessor_max_blocks: u32,
    pub block_max_threads: u32, pub thread_max_registers: u32,
    pub kernel_block_num_threads: u32, pub kernel_max_registers: u32,
}

pub const GPU_MULTIPRESSOR_MAX_REGISTERS: u32 = 65536;
pub const GPU_MULTIPROCESSOR_MAX_BLOCKS: u32 = 64;
pub const GPU_BLOCK_MAX_THREADS: u32 = 1024;
pub const GPU_THREAD_MAX_REGISTERS: u32 = 255;
pub const GPU_KERNEL_BLOCK_NUM_THREADS: u32 = 1024;
pub const GPU_KERNEL_MAX_REGISTERS: u32 = 64;
/// HIPRT kernels use their own block size for local-memory tuning.
pub const GPU_HIPRT_KERNEL_BLOCK_NUM_THREADS: u32 = 1024;
pub const ALL_CONFIGS: &[LaunchConfig] = &[LaunchConfig {
    multiprocessor_max_registers: GPU_MULTIPRESSOR_MAX_REGISTERS,
    multiprocessor_max_blocks: GPU_MULTIPROCESSOR_MAX_BLOCKS,
    block_max_threads: GPU_BLOCK_MAX_THREADS,
    thread_max_registers: GPU_THREAD_MAX_REGISTERS,
    kernel_block_num_threads: GPU_KERNEL_BLOCK_NUM_THREADS,
    kernel_max_registers: GPU_KERNEL_MAX_REGISTERS,
}];
pub fn hiprt_grid_blocks(work_size: u32) -> u32 {
    work_size.div_ceil(GPU_HIPRT_KERNEL_BLOCK_NUM_THREADS)
}

impl LaunchConfig {
    /// __launch_bounds__(threads, min_blocks) second argument.
    pub fn min_blocks_per_multiprocessor(&self) -> u32 {
        self.multiprocessor_max_registers
            / (self.kernel_block_num_threads * self.kernel_max_registers)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.kernel_block_num_threads > self.block_max_threads {
            return Err("Maximum number of threads per block exceeded");
        }
        if self.min_blocks_per_multiprocessor() > self.multiprocessor_max_blocks {
            return Err("Maximum number of blocks per multiprocessor exceeded");
        }
        if self.kernel_max_registers > self.thread_max_registers {
            return Err("Maximum number of registers per thread exceeded");
        }
        Ok(())
    }
    pub fn occupancy_threads(&self) -> u32 {
        self.min_blocks_per_multiprocessor().min(self.multiprocessor_max_blocks)
            * self.kernel_block_num_threads
    }
    pub fn grid_blocks(&self, work_size: u32) -> u32 {
        work_size.div_ceil(self.kernel_block_num_threads)
    }
}
pub fn kernel_name(name: &str) -> String { format!("kernel_gpu_{name}") }
pub fn within_bounds(index: u32, work_size: u32) -> bool { index < work_size }
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelLambda { pub kernel_index: i32 }
impl KernelLambda { pub fn call(&self, queued: i32) -> bool { queued == self.kernel_index } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn configs_validate() {
        for c in ALL_CONFIGS { assert!(c.validate().is_ok(), "{c:?}"); }
        assert!(within_bounds(3, 4) && !within_bounds(4, 4));
        assert_eq!(kernel_name("integrator_reset"), "kernel_gpu_integrator_reset");
    }
}
