//! Rust port of `intern/cycles/device/oneapi/device_impl.h`: the oneAPI
//! device class declaration — SYCL queue, kernel parameter block,
//! Embree GPU handles, memory operations and feature state. Native
//! handles become presence descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/device_impl.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written";

/// Base class and feature gates from the header.
pub const BASE_CLASS: &str = "GPUDevice";
pub const FEATURE_GATES: [&str; 2] = ["WITH_ONEAPI", "WITH_EMBREE_GPU"];
pub const INCLUDES: [&str; 6] = [
    "device/device.h",
    "device/oneapi/device.h",
    "device/oneapi/queue.h",
    "kernel/device/oneapi/kernel.h",
    "util/map.h",
    "util/unique_ptr.h",
];

/// Enumeration callback signature: (id, description, index, and four
/// capability booleans) plus an opaque user pointer upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceIteratorCallback {
    pub capability_flags: usize,
}
pub const ITERATOR_CALLBACK: DeviceIteratorCallback =
    DeviceIteratorCallback { capability_flags: 4 };

/// Per-kernel info slot kept for every device kernel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OneapiKernelInfo {
    pub loaded: bool,
    pub work_group_size: u32,
}

/// Memory operations the class overrides/provides.
pub const MEMORY_OPERATIONS: [&str; 14] = [
    "mem_alloc",
    "mem_copy_to",
    "mem_move_to_host",
    "mem_copy_from",
    "mem_zero",
    "mem_free",
    "mem_alloc_sub_ptr",
    "global_alloc",
    "global_copy_to",
    "global_free",
    "image_alloc",
    "image_copy_to",
    "image_free",
    "host_alloc",
];

/// Device class state mirroring the header members.
#[derive(Clone, Debug)]
pub struct OneapiDevice {
    pub device_id: String,
    pub headless: bool,
    pub has_sycl_queue: bool,
    pub has_embree_device: bool,
    pub has_embree_traversable: bool,
    pub has_kernel_params: bool,
    pub max_memory_on_device: usize,
    pub error_string: String,
    pub use_hardware_raytracing: bool,
    pub kernel_features: u64,
    pub scene_max_shaders: i32,
    pub kernel_infos: Vec<OneapiKernelInfo>,
    /// Workaround flag for the Intel copy path, set at enumeration.
    pub use_intel_copy_optimization: bool,
}

impl OneapiDevice {
    pub fn new(device_id: impl Into<String>, headless: bool, num_kernels: usize) -> Self {
        Self {
            device_id: device_id.into(),
            headless,
            has_sycl_queue: false,
            has_embree_device: false,
            has_embree_traversable: false,
            has_kernel_params: false,
            max_memory_on_device: 0,
            error_string: String::new(),
            use_hardware_raytracing: false,
            kernel_features: 0,
            scene_max_shaders: 0,
            kernel_infos: vec![OneapiKernelInfo::default(); num_kernels],
            use_intel_copy_optimization: true,
        }
    }
    pub fn kernels_loaded(&self) -> usize {
        self.kernel_infos.iter().filter(|k| k.loaded).count()
    }
    pub fn all_kernels_loaded(&self) -> bool {
        !self.kernel_infos.is_empty() && self.kernel_infos.iter().all(|k| k.loaded)
    }
    pub fn set_error(&mut self, message: impl Into<String>) {
        self.error_string = message.into();
    }
    pub fn has_error(&self) -> bool {
        !self.error_string.is_empty()
    }
    /// Hardware ray tracing needs both the Embree device and a built
    /// traversable; either missing falls back to software traversal.
    pub fn hardware_raytracing_ready(&self) -> bool {
        self.use_hardware_raytracing && self.has_embree_device && self.has_embree_traversable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_state() {
        let mut d = OneapiDevice::new("ONEAPI_0", false, 4);
        assert!(!d.all_kernels_loaded());
        assert!(d.use_intel_copy_optimization);
        for info in &mut d.kernel_infos {
            info.loaded = true;
        }
        assert!(d.all_kernels_loaded());
        assert_eq!(d.kernels_loaded(), 4);
        d.use_hardware_raytracing = true;
        assert!(!d.hardware_raytracing_ready());
        d.has_embree_device = true;
        d.has_embree_traversable = true;
        assert!(d.hardware_raytracing_ready());
        assert_eq!(MEMORY_OPERATIONS.len(), 14);
    }
}
