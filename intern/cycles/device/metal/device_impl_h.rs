//! Rust port of `intern/cycles/device/metal/device_impl.h`: the
//! Metal device declaration — libraries per pipeline type, residency
//! set state, allocation map record, image/sampler bindings, and the
//! operation surface.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/device_impl.h";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "Device";
pub const FORWARD_DECLS: [&str; 1] = ["DeviceQueue"];
/// Pipeline types with a library/source/md5 slot each.
pub const PSO_NUM: usize = 3;
/// Sampler states in the sampler table.
pub const SAMPLER_COUNT: usize = 8;

pub const OPERATIONS: [&str; 32] = [
    "prepare_residency",
    "metal_mem_alloc",
    "metal_mem_free",
    "add_to_residency_set",
    "remove_from_residency_set",
    "is_texture",
    "is_device_cancelled",
    "get_device_by_ID",
    "is_ready",
    "cancel",
    "get_bvh_layout_mask",
    "set_error",
    "support_device",
    "check_peer_access",
    "use_adaptive_compilation",
    "use_local_atomic_sort",
    "preprocess_source",
    "refresh_source_and_kernels_md5",
    "make_source",
    "load_kernels",
    "load_image_info",
    "erase_allocation",
    "should_use_graphics_interop",
    "get_native_buffer",
    "gpu_queue_create",
    "build_bvh",
    "set_bvh_limits",
    "optimize_for_scene",
    "compile_and_load",
    "max_working_set_exceeded",
    "generic_alloc",
    "generic_copy_to",
];

/// One tracked allocation: buffer or texture, offset/size within it,
/// and the kernel-global pointer index it is bound at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetalMem {
    pub pointer_index: i32,
    pub mtl_buffer: u64,
    pub mtl_texture: u64,
    pub offset: u64,
    pub size: u64,
    pub has_host_ptr: bool,
}

impl Default for MetalMem {
    fn default() -> Self {
        Self {
            pointer_index: -1,
            mtl_buffer: 0,
            mtl_texture: 0,
            offset: 0,
            size: 0,
            has_host_ptr: false,
        }
    }
}

impl MetalMem {
    pub fn is_texture(&self) -> bool {
        self.mtl_texture != 0
    }
    pub fn is_allocated(&self) -> bool {
        self.mtl_buffer != 0 || self.mtl_texture != 0
    }
}

/// Device descriptor mirroring the header's members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetalDevice {
    pub mtl_device: u64,
    pub mtl_library: [u64; PSO_NUM],
    pub compute_command_queue: u64,
    pub general_command_queue: u64,
    pub counter_sample_buffer: u64,
    pub source_lengths: [usize; PSO_NUM],
    pub capture_enabled: bool,
    pub launch_params_buffer: u64,
    pub use_metalrt: bool,
    pub use_metalrt_extended_limits: bool,
    pub motion_blur: bool,
    pub use_pcmi: bool,
    pub blas_buffer: u64,
    pub unique_blas_count: usize,
    pub blas_count: usize,
    pub accel_struct: u64,
    pub residency_set_enabled: bool,
    pub residency_set_dirty: bool,
    pub kernel_features: u64,
    pub using_nanovdb: bool,
    pub max_threads_per_threadgroup: i32,
    pub mtl_dev_id: i32,
    pub has_error: bool,
    pub allocation_count: usize,
    pub delayed_free_count: usize,
    pub image_info_count: usize,
    pub image_bindings: u64,
    pub sampler_bindings: u64,
    /// 0 generic, 1 specialised intersect, 2 specialised shade.
    pub kernel_specialization_level: i32,
    pub device_id: i32,
}

impl MetalDevice {
    pub fn new(mtl_dev_id: i32) -> Self {
        Self { mtl_dev_id, ..Self::default() }
    }
    /// BVH layout: MetalRT structures when hardware raytracing is on,
    /// plain BVH2 otherwise.
    pub fn bvh_layout(&self) -> &'static str {
        if self.use_metalrt {
            "BVH_LAYOUT_METAL"
        } else {
            "BVH_LAYOUT_BVH2"
        }
    }
    pub fn library_loaded(&self, pso_type: usize) -> bool {
        self.mtl_library.get(pso_type).is_some_and(|lib| *lib != 0)
    }
    /// Residency commit is needed only when enabled and dirty.
    pub fn residency_needs_commit(&self) -> bool {
        self.residency_set_enabled && self.residency_set_dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut device = MetalDevice::new(0);
        assert_eq!(device.bvh_layout(), "BVH_LAYOUT_BVH2");
        device.use_metalrt = true;
        assert_eq!(device.bvh_layout(), "BVH_LAYOUT_METAL");
        assert!(!device.library_loaded(0));
        device.mtl_library[0] = 5;
        assert!(device.library_loaded(0));
        assert!(!device.library_loaded(99));
        device.residency_set_enabled = true;
        assert!(!device.residency_needs_commit());
        device.residency_set_dirty = true;
        assert!(device.residency_needs_commit());
        let mem = MetalMem::default();
        assert_eq!(mem.pointer_index, -1);
        assert!(!mem.is_allocated());
        assert_eq!(OPERATIONS.len(), 32);
        assert_eq!(SAMPLER_COUNT, 8);
    }
}
