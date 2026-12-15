//! Rust port of `intern/cycles/device/hip/kernel.cpp`: loading HIP
//! module functions into the kernel cache, with L1 cache preference
//! and occupancy queries recorded as backend actions.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written";

/// GPU function name for a device kernel: `kernel_gpu_` plus the kernel
/// string name.
pub fn gpu_function_name(kernel_name: &str) -> String {
    format!("kernel_gpu_{kernel_name}")
}

/// Kernels with no GPU function (megakernel and the MNEE pending pass)
/// are skipped by the loader.
pub fn has_gpu_function(kernel_name: &str) -> bool {
    !matches!(kernel_name, "integrator_megakernel" | "integrator_shadow_path_mnee_pending")
}

/// The ray-tracing subset loaded for HIP-RT: six intersection kernels
/// plus the raytrace shading kernel.
pub const RAYTRACE_KERNELS: [&str; 7] = [
    "integrator_intersect_closest",
    "integrator_intersect_shadow",
    "integrator_intersect_subsurface",
    "integrator_intersect_volume_stack",
    "integrator_intersect_dedicated_light",
    "integrator_intersect_mnee",
    "integrator_shade_surface_raytrace",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedKernel {
    pub function: u64,
    pub num_threads_per_block: i32,
    pub min_blocks: i32,
}

/// Kernel cache over a stand-in module resolver. The resolver stands in
/// for `hipModuleGetFunction` plus the occupancy query.
#[derive(Clone, Debug, Default)]
pub struct HipDeviceKernels {
    pub kernels: Vec<LoadedKernel>,
    pub actions: Vec<String>,
    pub errors: Vec<String>,
}

impl HipDeviceKernels {
    pub fn new(kernel_count: usize) -> Self {
        Self { kernels: vec![LoadedKernel::default(); kernel_count], ..Self::default() }
    }
    pub fn available(&self, kernel: usize) -> bool {
        self.kernels.get(kernel).is_some_and(|k| k.function != 0)
    }
    pub fn get(&self, kernel: usize) -> Option<&LoadedKernel> {
        self.kernels.get(kernel)
    }

    /// Load one kernel. Already-loaded kernels and kernels without a
    /// GPU function short-circuit; a resolver returning handle 0 is an
    /// error naming the missing function.
    pub fn load_kernel(
        &mut self,
        kernel: usize,
        kernel_name: &str,
        resolve: impl Fn(&str) -> LoadedKernel,
    ) -> bool {
        if self.available(kernel) {
            return true;
        }
        if !has_gpu_function(kernel_name) || kernel >= self.kernels.len() {
            return false;
        }
        let function_name = gpu_function_name(kernel_name);
        let loaded = resolve(&function_name);
        if loaded.function == 0 {
            self.errors.push(format!("Unable to load kernel {function_name}"));
            return false;
        }
        self.actions.push(format!("hipFuncSetCacheConfig({function_name}, PreferL1)"));
        self.actions.push(format!("hipModuleOccupancyMaxPotentialBlockSize({function_name})"));
        self.kernels[kernel] = loaded;
        true
    }

    /// Load every kernel in ordinal order; names come from the caller's
    /// kernel table.
    pub fn load_all(&mut self, kernel_names: &[&str], resolve: impl Fn(&str) -> LoadedKernel) -> usize {
        let mut loaded = 0;
        for (i, name) in kernel_names.iter().enumerate() {
            if self.load_kernel(i, name, &resolve) {
                loaded += 1;
            }
        }
        loaded
    }

    /// Load only the ray-tracing subset, matched by name.
    pub fn load_raytrace(
        &mut self,
        kernel_names: &[&str],
        resolve: impl Fn(&str) -> LoadedKernel,
    ) -> usize {
        let mut loaded = 0;
        for name in RAYTRACE_KERNELS {
            if let Some(i) = kernel_names.iter().position(|n| *n == name) {
                if self.load_kernel(i, name, &resolve) {
                    loaded += 1;
                }
            }
        }
        loaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn resolver(_: &str) -> LoadedKernel {
        LoadedKernel { function: 1, num_threads_per_block: 128, min_blocks: 1 }
    }
    #[test]
    fn loading() {
        let names = ["integrator_megakernel", "integrator_intersect_closest", "integrator_reset"];
        let mut cache = HipDeviceKernels::new(3);
        assert_eq!(cache.load_all(&names, resolver), 2);
        assert!(!cache.available(0));
        assert!(cache.available(1));
        assert!(cache.load_kernel(1, names[1], resolver));
        assert_eq!(gpu_function_name("integrator_reset"), "kernel_gpu_integrator_reset");
    }
    #[test]
    fn missing_function_and_raytrace() {
        let names = ["integrator_intersect_shadow", "integrator_shade_surface"];
        let mut cache = HipDeviceKernels::new(2);
        assert_eq!(cache.load_raytrace(&names, |_| LoadedKernel::default()), 0);
        assert_eq!(cache.errors.len(), 1);
        assert!(cache.errors[0].contains("kernel_gpu_integrator_intersect_shadow"));
        assert_eq!(RAYTRACE_KERNELS.len(), 7);
    }
}
