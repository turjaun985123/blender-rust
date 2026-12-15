//! Rust port of `intern/cycles/device/cuda/kernel.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/kernel.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

/// Number of device kernels in the cache (stand-in count).
pub const DEVICE_KERNEL_NUM: usize = 64;

/// One CUDA kernel plus its occupancy-derived launch shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CudaDeviceKernel {
    pub function_set: bool,
    pub num_threads_per_block: i32,
    pub min_blocks: i32,
}

impl CudaDeviceKernel {
    pub fn available(&self) -> bool {
        self.function_set
    }
}

/// Cache of CUDA kernels indexed by device-kernel id.
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceKernels {
    pub kernels: Vec<CudaDeviceKernel>,
    pub loaded: bool,
}

impl Default for CudaDeviceKernels {
    fn default() -> Self {
        Self { kernels: vec![CudaDeviceKernel::default(); DEVICE_KERNEL_NUM], loaded: false }
    }
}

impl CudaDeviceKernels {
    pub fn get(&self, kernel: usize) -> &CudaDeviceKernel {
        &self.kernels[kernel]
    }
    pub fn available(&self, kernel: usize) -> bool {
        self.kernels[kernel].available()
    }
    pub fn function_name(kernel_name: &str) -> String {
        format!("kernel_gpu_{kernel_name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_defaults_unavailable() {
        let kernels = CudaDeviceKernels::default();
        assert_eq!(kernels.kernels.len(), DEVICE_KERNEL_NUM);
        assert!(!kernels.available(0));
        assert_eq!(CudaDeviceKernels::function_name("integrator"), "kernel_gpu_integrator");
    }
}
