//! Rust port of `intern/cycles/device/device.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/device.h";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written-partial: trait surface modelled with default behaviours; concrete backend overrides live in their own modules";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DeviceType {
    None = 0,
    Cpu,
    Cuda,
    Multi,
    Optix,
    Hip,
    Hiprt,
    Metal,
    Oneapi,
    Dummy,
}

pub fn device_mask(device_type: DeviceType) -> u32 {
    1u32 << device_type as i32
}

pub const DEVICE_MASK_CPU: u32 = 1 << 1;
pub const DEVICE_MASK_CUDA: u32 = 1 << 2;
pub const DEVICE_MASK_OPTIX: u32 = 1 << 4;
pub const DEVICE_MASK_HIP: u32 = 1 << 5;
pub const DEVICE_MASK_METAL: u32 = 1 << 7;
pub const DEVICE_MASK_ONEAPI: u32 = 1 << 8;
pub const DEVICE_MASK_ALL: u32 = !0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum KernelOptimizationLevel {
    Off = 0,
    Intersect = 1,
    Full = 2,
}

pub const KERNEL_OPTIMIZATION_NUM_LEVELS: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MetalRtSetting {
    Off = 0,
    On = 1,
    Auto = 2,
}

pub const METALRT_NUM_SETTINGS: i32 = 3;

/// Everything the UI/session needs to know about one device.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfo {
    pub device_type: DeviceType,
    pub description: String,
    pub id: String,
    pub num: i32,
    pub display_device: bool,
    pub has_nanovdb: bool,
    pub has_mnee_: bool,
    pub has_osl: bool,
    pub has_guiding: bool,
    pub has_profiling: bool,
    pub has_peer_memory: bool,
    pub has_gpu_queue: bool,
    pub use_hardware_raytracing: bool,
    pub use_metalrt_by_default: bool,
    pub has_execution_optimization: bool,
    pub meets_driver_requirement: bool,
    pub kernel_optimization_level: KernelOptimizationLevel,
    pub denoisers: i32,
    pub cpu_threads: i32,
    pub multi_devices: Vec<DeviceInfo>,
    pub error_msg: String,
}

impl Default for DeviceInfo {
    fn default() -> Self {
        Self {
            device_type: DeviceType::Cpu,
            description: String::new(),
            id: "CPU".to_string(),
            num: 0,
            display_device: false,
            has_nanovdb: false,
            has_mnee_: true,
            has_osl: false,
            has_guiding: false,
            has_profiling: false,
            has_peer_memory: false,
            has_gpu_queue: false,
            use_hardware_raytracing: false,
            use_metalrt_by_default: false,
            has_execution_optimization: true,
            meets_driver_requirement: true,
            kernel_optimization_level: KernelOptimizationLevel::Full,
            denoisers: 0,
            cpu_threads: 0,
            multi_devices: Vec::new(),
            error_msg: String::new(),
        }
    }
}

impl DeviceInfo {
    /// Identity is id + raytracing flag + optimisation level.
    pub fn same_device(&self, other: &DeviceInfo) -> bool {
        self.id == other.id
            && self.use_hardware_raytracing == other.use_hardware_raytracing
            && self.kernel_optimization_level == other.kernel_optimization_level
    }
    /// MNEE shadow caustics need hardware raytracing on HIP devices,
    /// including every HIP sub-device of a multi device.
    pub fn has_mnee(&self) -> bool {
        if !self.has_mnee_ {
            return false;
        }
        if self.device_type == DeviceType::Hip && !self.use_hardware_raytracing {
            return false;
        }
        !self
            .multi_devices
            .iter()
            .any(|d| d.device_type == DeviceType::Hip && !d.use_hardware_raytracing)
    }
}

/// Memory kinds a device allocates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryType {
    Global,
    ImageTexture,
    DeviceOnly,
    ReadWrite,
    Host,
}

/// Base device contract with the original default behaviours;
/// backends override what they support.
pub trait Device {
    fn info(&self) -> &DeviceInfo;
    fn error_message(&self) -> &str;
    fn set_error(&mut self, error: &str);
    fn get_bvh_layout_mask(&self, kernel_features: u64) -> i32;
    fn const_copy_to(&mut self, name: &str, size: usize);
    fn mem_alloc(&mut self, memory_type: MemoryType, size: usize);
    fn mem_copy_to(&mut self, memory_type: MemoryType, size: usize);
    fn mem_move_to_host(&mut self, memory_type: MemoryType, size: usize);
    fn mem_copy_from(&mut self, y: usize, w: usize, h: usize, elem: usize);
    fn mem_zero(&mut self, size: usize);
    fn mem_free(&mut self, memory_type: MemoryType, size: usize);

    fn have_error(&self) -> bool {
        !self.error_message().is_empty()
    }
    fn load_kernels(&mut self, _kernel_features: u64) -> bool {
        true
    }
    fn load_osl_kernels(&mut self) -> bool {
        true
    }
    fn cancel(&mut self) {}
    fn is_ready(&self) -> (bool, String) {
        (true, String::new())
    }
    fn has_gpu_queue(&self) -> bool {
        false
    }
    fn build_bvh(&mut self, _refit: bool) {}
    fn release_bvh(&mut self) {}
    fn set_bvh_limits(&mut self, _instances: usize, _max_prims: usize) -> bool {
        false
    }
    fn device_number(&self) -> i32 {
        0
    }
    fn is_resident(&self) -> bool {
        true
    }
    fn check_peer_access(&self) -> bool {
        false
    }
    fn has_unified_image_memory_all(&self) -> bool {
        false
    }
    fn should_use_graphics_interop(&self, _log: bool) -> bool {
        false
    }
    fn mem_alloc_sub_ptr(&mut self, _offset: usize, _size: usize) -> u64 {
        0
    }
    fn mem_free_sub_ptr(&mut self, _ptr: u64) {}
}

/// GPU device extra state: image-info upload flag, host-mapping
/// capability, and the generic allocation record.
#[derive(Clone, Debug, PartialEq)]
pub struct GpuDeviceState {
    pub need_image_info: bool,
    pub can_map_host: bool,
    pub image_info_size: usize,
    pub device_working_headroom: usize,
    pub device_image_headroom: usize,
}

impl Default for GpuDeviceState {
    fn default() -> Self {
        Self {
            need_image_info: false,
            can_map_host: false,
            image_info_size: 0,
            device_working_headroom: 0,
            device_image_headroom: 0,
        }
    }
}

impl GpuDeviceState {
    /// Image-info table grows geometrically: max(id + 128, double).
    pub fn image_info_update(&mut self, image_info_id: usize) {
        if image_info_id >= self.image_info_size {
            self.image_info_size = (image_info_id + 128).max(self.image_info_size * 2);
        }
        self.need_image_info = true;
    }
    /// Upload pending image info once; returns whether it uploaded.
    pub fn load_image_info(&mut self) -> bool {
        if !self.need_image_info {
            return false;
        }
        self.need_image_info = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_and_identity() {
        assert_eq!(device_mask(DeviceType::Cuda), DEVICE_MASK_CUDA);
        let a = DeviceInfo::default();
        let mut b = DeviceInfo::default();
        assert!(a.same_device(&b));
        b.use_hardware_raytracing = true;
        assert!(!a.same_device(&b));
    }
    #[test]
    fn mnee_hip_rule() {
        let mut info = DeviceInfo { device_type: DeviceType::Hip, ..Default::default() };
        assert!(!info.has_mnee());
        info.use_hardware_raytracing = true;
        assert!(info.has_mnee());
        let mut multi = DeviceInfo::default();
        multi.multi_devices.push(DeviceInfo { device_type: DeviceType::Hip, ..Default::default() });
        assert!(!multi.has_mnee());
    }
    #[test]
    fn image_info_growth() {
        let mut state = GpuDeviceState::default();
        state.image_info_update(200);
        assert_eq!(state.image_info_size, 328);
        assert!(state.load_image_info());
        assert!(!state.load_image_info());
    }
}
