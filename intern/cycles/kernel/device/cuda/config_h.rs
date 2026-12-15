//! Rust port of upstream Blender file `intern/cycles/kernel/device/cuda/config.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cuda/config.h";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

/// Launch bounds for CUDA: occupancy limits and the tunable kernel
/// block size / register cap, with the header's sanity checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaunchConfig {
    pub multiprocessor_max_registers: u32, pub multiprocessor_max_blocks: u32,
    pub block_max_threads: u32, pub thread_max_registers: u32,
    pub kernel_block_num_threads: u32, pub kernel_max_registers: u32,
}

/// Arch <= 699 (5.x, 6.x): 256 threads; 64 registers from CUDA 9 on
/// arch >= 600, else 48. Arch 700..=1299 (7.x, 8.x, 12.x): 384/168.
pub fn config_for_arch(cuda_arch: u32, cudacc_major: u32) -> Option<LaunchConfig> {
    let base = LaunchConfig { multiprocessor_max_registers: 65536,
        multiprocessor_max_blocks: 32, block_max_threads: 1024,
        thread_max_registers: 255, kernel_block_num_threads: 256, kernel_max_registers: 48 };
    if cuda_arch <= 699 {
        let regs = if cudacc_major >= 9 && cuda_arch >= 600 { 64 } else { 48 };
        Some(LaunchConfig { kernel_max_registers: regs, ..base })
    } else if cuda_arch <= 1299 {
        Some(LaunchConfig { kernel_block_num_threads: 384, kernel_max_registers: 168, ..base })
    } else { None } // #error in the original
}
pub const ALL_CONFIGS: &[LaunchConfig] = &[
    LaunchConfig { multiprocessor_max_registers: 65536, multiprocessor_max_blocks: 32,
        block_max_threads: 1024, thread_max_registers: 255,
        kernel_block_num_threads: 256, kernel_max_registers: 64 },
    LaunchConfig { multiprocessor_max_registers: 65536, multiprocessor_max_blocks: 32,
        block_max_threads: 1024, thread_max_registers: 255,
        kernel_block_num_threads: 384, kernel_max_registers: 168 },
];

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
