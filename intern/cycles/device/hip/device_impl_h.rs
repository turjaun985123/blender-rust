//! Rust port of `intern/cycles/device/hip/device_impl.h`: the HIP
//! device class declaration — handles, kernel cache, and the memory /
//! compilation / interop operations it implements.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/device_impl.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "GPUDevice";
pub const FORWARD_DECLS: [&str; 1] = ["DeviceQueue"];
/// The context-scope helper is a friend: it reaches the context handle.
pub const FRIENDS: [&str; 1] = ["HIPContextScope"];

pub const OPERATIONS: [&str; 30] = [
    "have_precompiled_kernels",
    "get_bvh_layout_mask",
    "set_error",
    "support_device",
    "check_peer_access",
    "use_adaptive_compilation",
    "compile_kernel_get_common_cflags",
    "compile_kernel",
    "load_kernels",
    "reserve_local_memory",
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
    "get_device_memory_info",
    "alloc_device",
    "free_device",
    "shared_alloc",
    "shared_free",
    "shared_to_device_pointer",
    "copy_host_to_device",
];

/// Device descriptor mirroring the header's public members. Handles
/// are stand-in ids; 0/null means not yet created.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HipDevice {
    pub hip_device: i32,
    pub hip_context: u64,
    pub hip_module: u64,
    pub pitch_alignment: i32,
    pub hip_dev_id: i32,
    pub hip_dev_architecture: i32,
    pub hip_runtime_version: i32,
    pub first_error: bool,
    pub loaded_kernels: usize,
}

impl HipDevice {
    pub fn new(hip_dev_id: i32) -> Self {
        Self { hip_dev_id, first_error: true, ..Self::default() }
    }
    /// Architecture encoding from compute-capability major/minor.
    pub fn architecture_from_capability(major: i32, minor: i32) -> i32 {
        major * 100 + minor * 10
    }
    pub fn kernels_loaded(&self) -> bool {
        self.hip_module != 0
    }
    /// First error also prints the GPU-rendering documentation hint;
    /// returns whether the hint should be shown this time.
    pub fn note_error(&mut self) -> bool {
        let show_hint = self.first_error;
        self.first_error = false;
        show_hint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut device = HipDevice::new(1);
        assert_eq!(device.hip_dev_id, 1);
        assert!(!device.kernels_loaded());
        device.hip_module = 9;
        assert!(device.kernels_loaded());
        assert_eq!(HipDevice::architecture_from_capability(11, 0), 1100);
        assert_eq!(HipDevice::architecture_from_capability(10, 3), 1030);
        assert!(device.note_error());
        assert!(!device.note_error());
        assert_eq!(OPERATIONS.len(), 30);
    }
}
