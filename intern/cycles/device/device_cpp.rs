//! Rust port of `intern/cycles/device/device.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/device.cpp";
pub const ORIGINAL_LINES: u32 = 964;
pub const STATUS: &str = "written-partial: backend factory calls, lazy driver enumeration, texture-to-host eviction and generic GPU allocation internals omitted; type/name mapping, available types, dummy/multi-device aggregation incl. CPU thread reduction, capability assembly, error latching and image-info/headroom decisions modelled over stand-ins";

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

pub fn type_from_string(name: &str) -> DeviceType {
    match name {
        "CPU" => DeviceType::Cpu,
        "CUDA" => DeviceType::Cuda,
        "OPTIX" => DeviceType::Optix,
        "MULTI" => DeviceType::Multi,
        "HIP" => DeviceType::Hip,
        "METAL" => DeviceType::Metal,
        "ONEAPI" => DeviceType::Oneapi,
        "HIPRT" => DeviceType::Hiprt,
        _ => DeviceType::None,
    }
}

pub fn string_from_type(device_type: DeviceType) -> &'static str {
    match device_type {
        DeviceType::Cpu => "CPU",
        DeviceType::Cuda => "CUDA",
        DeviceType::Optix => "OPTIX",
        DeviceType::Multi => "MULTI",
        DeviceType::Hip => "HIP",
        DeviceType::Metal => "METAL",
        DeviceType::Oneapi => "ONEAPI",
        DeviceType::Hiprt => "HIPRT",
        DeviceType::None | DeviceType::Dummy => "",
    }
}

/// Compiled-in device types in enumeration order; CPU always first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CompiledBackends {
    pub cuda: bool,
    pub optix: bool,
    pub hip: bool,
    pub metal: bool,
    pub oneapi: bool,
    pub hiprt: bool,
}

pub fn available_types(backends: &CompiledBackends) -> Vec<DeviceType> {
    let mut types = vec![DeviceType::Cpu];
    if backends.cuda {
        types.push(DeviceType::Cuda);
    }
    if backends.optix {
        types.push(DeviceType::Optix);
    }
    if backends.hip {
        types.push(DeviceType::Hip);
    }
    if backends.metal {
        types.push(DeviceType::Metal);
    }
    if backends.oneapi {
        types.push(DeviceType::Oneapi);
    }
    if backends.hiprt {
        types.push(DeviceType::Hiprt);
    }
    types
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfoStandIn {
    pub device_type: DeviceType,
    pub description: String,
    pub id: String,
    pub num: i32,
    pub has_nanovdb: bool,
    pub has_mnee: bool,
    pub has_osl: bool,
    pub has_guiding: bool,
    pub has_profiling: bool,
    pub has_peer_memory: bool,
    pub use_hardware_raytracing: bool,
    pub denoisers: i32,
    pub cpu_threads: i32,
    pub multi_devices: Vec<DeviceInfoStandIn>,
    pub error_msg: String,
}

impl Default for DeviceInfoStandIn {
    fn default() -> Self {
        Self {
            device_type: DeviceType::Cpu,
            description: String::new(),
            id: "CPU".to_string(),
            num: 0,
            has_nanovdb: false,
            has_mnee: true,
            has_osl: false,
            has_guiding: false,
            has_profiling: false,
            has_peer_memory: false,
            use_hardware_raytracing: false,
            denoisers: 0,
            cpu_threads: 0,
            multi_devices: Vec::new(),
            error_msg: String::new(),
        }
    }
}

pub const DENOISER_ALL: i32 = !0;

/// Which concrete device the factory produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatedDevice {
    Multi,
    Cpu,
    Cuda,
    Optix,
    Hip,
    Metal,
    Oneapi,
    Dummy,
}

/// Factory decision: multi-device info always wins; GPU backends need
/// successful init; anything else falls back to the dummy device.
pub fn create_decision(
    info: &DeviceInfoStandIn,
    backends: &CompiledBackends,
    init_ok: &dyn Fn(DeviceType) -> bool,
) -> CreatedDevice {
    if !info.multi_devices.is_empty() {
        return CreatedDevice::Multi;
    }
    match info.device_type {
        DeviceType::Cpu => CreatedDevice::Cpu,
        DeviceType::Cuda if backends.cuda && init_ok(DeviceType::Cuda) => CreatedDevice::Cuda,
        DeviceType::Optix if backends.optix && init_ok(DeviceType::Optix) => CreatedDevice::Optix,
        DeviceType::Hip if backends.hip && init_ok(DeviceType::Hip) => CreatedDevice::Hip,
        DeviceType::Metal if backends.metal && init_ok(DeviceType::Metal) => CreatedDevice::Metal,
        DeviceType::Oneapi if backends.oneapi => CreatedDevice::Oneapi,
        _ => CreatedDevice::Dummy,
    }
}

pub fn dummy_device(error_msg: &str) -> DeviceInfoStandIn {
    DeviceInfoStandIn {
        device_type: DeviceType::Dummy,
        error_msg: error_msg.to_string(),
        ..Default::default()
    }
}

/// Aggregate subdevices into one multi-device info. A single device
/// passes through unchanged. Capabilities AND together (peer memory
/// and raytracing OR), ids concatenate, mixed types become MULTI.
/// In background renders the CPU keeps total threads minus one per
/// other device; interactively it is dropped entirely.
pub fn get_multi_device(
    subdevices: &[DeviceInfoStandIn],
    threads: i32,
    background: bool,
    max_concurrency: i32,
) -> DeviceInfoStandIn {
    if subdevices.len() == 1 {
        return subdevices[0].clone();
    }
    let mut info = DeviceInfoStandIn {
        device_type: DeviceType::None,
        description: "Multi Device".to_string(),
        id: "MULTI".to_string(),
        num: 0,
        has_nanovdb: true,
        has_mnee: true,
        has_osl: true,
        has_guiding: true,
        has_profiling: true,
        has_peer_memory: false,
        use_hardware_raytracing: false,
        denoisers: DENOISER_ALL,
        ..Default::default()
    };
    for device in subdevices {
        if device.device_type == DeviceType::Cpu && subdevices.len() > 1 {
            if background {
                let original = if threads != 0 { threads } else { max_concurrency };
                let cpu_threads = (original - (subdevices.len() as i32 - 1)).max(0);
                if cpu_threads >= 1 {
                    let mut cpu = device.clone();
                    cpu.cpu_threads = cpu_threads;
                    info.multi_devices.push(cpu);
                }
            }
            // Interactive: CPU render threads disabled, device dropped.
        } else {
            info.multi_devices.push(device.clone());
        }
        info.id += &device.id;
        if info.device_type == DeviceType::None {
            info.device_type = device.device_type;
        } else if device.device_type != info.device_type {
            info.device_type = DeviceType::Multi;
        }
        info.has_nanovdb &= device.has_nanovdb;
        info.has_mnee &= device.has_mnee;
        info.has_osl &= device.has_osl;
        info.has_guiding &= device.has_guiding;
        info.has_profiling &= device.has_profiling;
        info.has_peer_memory |= device.has_peer_memory;
        info.use_hardware_raytracing |= device.use_hardware_raytracing;
        info.denoisers &= device.denoisers;
    }
    info
}

/// Lazy enumeration bookkeeping: each backend initialises at most
/// once, only when its mask bit is requested.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnumerationState {
    pub initialized_mask: u32,
    pub need_types_update: bool,
    pub need_devices_update: bool,
}

impl EnumerationState {
    pub fn new() -> Self {
        Self { initialized_mask: 0, need_types_update: true, need_devices_update: true }
    }
    /// Returns backend masks that still need initialising for `mask`.
    pub fn pending_init(&mut self, mask: u32) -> u32 {
        let pending = mask & !self.initialized_mask;
        self.initialized_mask |= mask;
        pending
    }
    pub fn tag_update(&mut self) {
        self.need_types_update = true;
        self.need_devices_update = true;
    }
}

/// Capability report assembly: per-backend sections joined when the
/// backend initialises and reports something.
pub fn device_capabilities(mask: u32, sections: &[(u32, bool, &str)]) -> String {
    let mut out = String::new();
    for (bit, init_ok, text) in sections {
        if mask & bit != 0 && *init_ok && !text.is_empty() {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(text);
        }
    }
    out
}

/// Error latching: only the first error sticks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceError {
    pub error_msg: String,
}

impl DeviceError {
    pub fn set_error(&mut self, error: &str) {
        if self.error_msg.is_empty() {
            self.error_msg = error.to_string();
        }
    }
    pub fn have_error(&self) -> bool {
        !self.error_msg.is_empty()
    }
}

/// Default BVH build dispatch: packed BVH2 build or refit.
pub fn build_bvh_action(refit: bool) -> &'static str {
    if refit { "bvh2_refit" } else { "bvh2_build" }
}

/// Host allocation alignment for device memory.
pub const MIN_ALIGNMENT_DEVICE_MEMORY: usize = 64;

pub fn aligned_host_size(size: usize) -> usize {
    size.div_ceil(MIN_ALIGNMENT_DEVICE_MEMORY) * MIN_ALIGNMENT_DEVICE_MEMORY
}

/// Image-info growth shared by GPU devices.
pub fn image_info_new_size(current: usize, image_info_id: usize) -> usize {
    if image_info_id >= current {
        (image_info_id + 128).max(current * 2)
    } else {
        current
    }
}

/// Texture eviction decision: nothing moves while size + headroom
/// fits in free memory.
pub fn needs_texture_eviction(size: usize, headroom: usize, free: usize) -> bool {
    size + headroom >= free
}

/// Eviction candidate preference: images first, then largest.
pub fn eviction_better(
    candidate_is_image: bool,
    candidate_size: usize,
    best_is_image: bool,
    best_size: usize,
) -> bool {
    candidate_is_image > best_is_image
        || (candidate_is_image == best_is_image && candidate_size > best_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gpu(id: &str) -> DeviceInfoStandIn {
        DeviceInfoStandIn {
            device_type: DeviceType::Cuda,
            id: id.to_string(),
            has_nanovdb: true,
            denoisers: 4,
            ..Default::default()
        }
    }
    #[test]
    fn type_names_roundtrip() {
        for name in ["CPU", "CUDA", "OPTIX", "MULTI", "HIP", "METAL", "ONEAPI", "HIPRT"] {
            assert_eq!(string_from_type(type_from_string(name)), name);
        }
        assert_eq!(type_from_string("bogus"), DeviceType::None);
        assert_eq!(string_from_type(DeviceType::Dummy), "");
    }
    #[test]
    fn factory_decisions() {
        let backends = CompiledBackends { cuda: true, ..Default::default() };
        assert_eq!(create_decision(&gpu("CUDA_X"), &backends, &|_| true), CreatedDevice::Cuda);
        assert_eq!(create_decision(&gpu("CUDA_X"), &backends, &|_| false), CreatedDevice::Dummy);
        let mut multi = gpu("MULTI");
        multi.multi_devices.push(gpu("CUDA_X"));
        assert_eq!(create_decision(&multi, &backends, &|_| false), CreatedDevice::Multi);
    }
    #[test]
    fn multi_aggregation_and_cpu_threads() {
        let cpu = DeviceInfoStandIn { has_osl: true, has_nanovdb: true, denoisers: 4, ..Default::default() };
        let info = get_multi_device(&[cpu.clone(), gpu("CUDA_A")], 8, true, 16);
        assert_eq!(info.device_type, DeviceType::Multi);
        assert_eq!(info.id, "MULTICPUCUDA_A");
        assert_eq!(info.multi_devices[0].cpu_threads, 7);
        let interactive = get_multi_device(&[cpu, gpu("CUDA_A")], 8, false, 16);
        assert_eq!(interactive.multi_devices.len(), 1);
        let single = get_multi_device(&[gpu("CUDA_A")], 0, true, 16);
        assert_eq!(single.id, "CUDA_A");
    }
    #[test]
    fn misc_decisions() {
        let mut error = DeviceError::default();
        error.set_error("first");
        error.set_error("second");
        assert_eq!(error.error_msg, "first");
        assert_eq!(image_info_new_size(0, 200), 328);
        assert!(!needs_texture_eviction(10, 10, 100));
        assert!(eviction_better(true, 1, false, 100));
        assert_eq!(aligned_host_size(65), 128);
        let mut state = EnumerationState::new();
        assert_eq!(state.pending_init(0b110), 0b110);
        assert_eq!(state.pending_init(0b110), 0);
    }
}
