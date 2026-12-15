//! Rust port of `intern/cycles/device/cuda/kernel.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CudaDeviceKernel {
    pub function_set: bool,
    pub num_threads_per_block: i32,
    pub min_blocks: i32,
}

/// Recorded module-load action per kernel.
#[derive(Clone, Debug, PartialEq)]
pub enum KernelLoadAction {
    SkipNoGpuFunction { kernel: usize },
    LoadFunction { name: String },
    SetCachePreferL1 { name: String },
    QueryOccupancy { name: String },
    LogUnableToLoad { name: String },
}

/// Kernel cache load: for each device kernel with a GPU function,
/// resolve kernel_gpu_<name> in the module, prefer L1 cache, and
/// query occupancy for the launch shape.
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceKernels {
    pub kernels: Vec<CudaDeviceKernel>,
    pub loaded: bool,
    pub actions: Vec<KernelLoadAction>,
}

impl CudaDeviceKernels {
    pub fn new(count: usize) -> Self {
        Self { kernels: vec![CudaDeviceKernel::default(); count], loaded: false, actions: Vec::new() }
    }

    pub fn load(
        &mut self,
        kernel_names: &[&str],
        has_gpu_function: &[bool],
        function_found: &[bool],
        occupancy: &[(i32, i32)],
    ) {
        for (i, name) in kernel_names.iter().enumerate() {
            if !has_gpu_function.get(i).copied().unwrap_or(false) {
                self.actions.push(KernelLoadAction::SkipNoGpuFunction { kernel: i });
                continue;
            }
            let function_name = format!("kernel_gpu_{name}");
            self.actions.push(KernelLoadAction::LoadFunction { name: function_name.clone() });
            if function_found.get(i).copied().unwrap_or(false) {
                self.actions.push(KernelLoadAction::SetCachePreferL1 { name: function_name.clone() });
                self.actions.push(KernelLoadAction::QueryOccupancy { name: function_name });
                let (min_blocks, threads) = occupancy.get(i).copied().unwrap_or((0, 0));
                self.kernels[i] = CudaDeviceKernel {
                    function_set: true,
                    num_threads_per_block: threads,
                    min_blocks,
                };
            } else {
                self.actions.push(KernelLoadAction::LogUnableToLoad { name: function_name });
            }
        }
        self.loaded = true;
    }

    pub fn get(&self, kernel: usize) -> &CudaDeviceKernel {
        &self.kernels[kernel]
    }
    pub fn available(&self, kernel: usize) -> bool {
        self.kernels[kernel].function_set
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_skips_and_logs() {
        let mut kernels = CudaDeviceKernels::new(3);
        kernels.load(
            &["a", "b", "c"],
            &[true, false, true],
            &[true, false, false],
            &[(2, 256), (0, 0), (0, 0)],
        );
        assert!(kernels.loaded);
        assert!(kernels.available(0));
        assert_eq!(kernels.get(0).num_threads_per_block, 256);
        assert!(!kernels.available(2));
        assert!(kernels
            .actions
            .iter()
            .any(|a| matches!(a, KernelLoadAction::LogUnableToLoad { .. })));
    }
}
