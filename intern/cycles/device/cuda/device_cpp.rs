//! Rust port of `intern/cycles/device/cuda/device.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/device.cpp";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: native CUDA driver enumeration/attribute queries omitted; init gating (precompiled kernels or compiler), driver-version requirement, device filtering, peer/display/denoiser flags, PCI id formatting and capability dump modelled over stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfoStandIn {
    pub device_type: &'static str,
    pub description: String,
    pub id: String,
    pub num: i32,
    pub display_device: bool,
    pub has_nanovdb: bool,
    pub has_peer_memory: bool,
    pub has_gpu_queue: bool,
    pub use_hardware_raytracing: bool,
    pub meets_driver_requirement: bool,
    pub denoisers: u32,
    pub error_msg: String,
}

impl Default for DeviceInfoStandIn {
    fn default() -> Self {
        Self {
            device_type: "CPU",
            description: String::new(),
            id: "CPU".to_string(),
            num: 0,
            display_device: false,
            has_nanovdb: false,
            has_peer_memory: false,
            has_gpu_queue: false,
            use_hardware_raytracing: false,
            meets_driver_requirement: true,
            denoisers: 0,
            error_msg: String::new(),
        }
    }
}

pub const DENOISER_OPENIMAGEDENOISE: u32 = 4;
pub const DENOISER_DLSS: u32 = 8;

/// One probed GPU as reported by the driver enumeration.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbedDevice {
    pub name: String,
    pub supported: bool,
    pub pci_domain: u32,
    pub pci_bus: u32,
    pub pci_device: u32,
    pub peer_access: Vec<bool>,
    pub kernel_exec_timeout: bool,
    pub compute_preemption: bool,
    pub oidn_supported: bool,
    pub dlss_supported: bool,
    pub hardware_raytracing: bool,
}

/// One-time init state: dynload result is cached after first call.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CudaInitState {
    pub initialized: bool,
    pub result: bool,
}

pub fn device_cuda_init(
    state: &mut CudaInitState,
    compiled_in: bool,
    dynload: bool,
    cuew_success: bool,
    have_precompiled_kernels: bool,
    compiler_path_found: bool,
) -> bool {
    if !compiled_in {
        return false;
    }
    if !dynload {
        return true;
    }
    if state.initialized {
        return state.result;
    }
    state.initialized = true;
    state.result = cuew_success && (have_precompiled_kernels || compiler_path_found);
    state.result
}

pub fn cuew_init_failure_message(atexit_failed: bool) -> &'static str {
    if atexit_failed {
        "Error setting up atexit() handler"
    } else {
        "Error opening the library"
    }
}

/// Creating a CUDA device without compiled-in support is fatal in the
/// original; here it is an explicit error value.
pub fn device_cuda_create(compiled_in: bool, info: &DeviceInfoStandIn, headless: bool) -> Result<(DeviceInfoStandIn, bool), &'static str> {
    if compiled_in {
        Ok((info.clone(), headless))
    } else {
        Err("Request to create CUDA device without compiled-in support")
    }
}

/// Driver must support CUDA 13.x (driver 580+); the version arrives
/// as 1000*major + 10*minor.
pub fn meets_driver_requirement(driver_cuda_version: i32) -> bool {
    driver_cuda_version / 1000 >= 13
}

pub fn device_cuda_info(
    init_ok: bool,
    driver_cuda_version: i32,
    probed: &[ProbedDevice],
) -> Vec<DeviceInfoStandIn> {
    if !init_ok {
        return Vec::new();
    }
    let meets = meets_driver_requirement(driver_cuda_version);
    let mut normal = Vec::new();
    let mut display = Vec::new();
    for (num, device) in probed.iter().enumerate() {
        if !device.supported {
            continue;
        }
        let mut info = DeviceInfoStandIn {
            device_type: "CUDA",
            description: device.name.clone(),
            id: format!(
                "CUDA_{}_{:04x}:{:02x}:{:02x}",
                device.name, device.pci_domain, device.pci_bus, device.pci_device
            ),
            num: num as i32,
            has_nanovdb: true,
            has_gpu_queue: true,
            meets_driver_requirement: meets,
            has_peer_memory: device
                .peer_access
                .iter()
                .enumerate()
                .any(|(peer, access)| peer != num && *access),
            ..Default::default()
        };
        if device.oidn_supported {
            info.denoisers |= DENOISER_OPENIMAGEDENOISE;
        }
        if device.dlss_supported {
            info.denoisers |= DENOISER_DLSS;
        }
        // Kernel timeout without compute preemption implies a display
        // is attached and would freeze during long kernels.
        if device.kernel_exec_timeout && !device.compute_preemption {
            info.display_device = true;
            info.description += " (Display)";
            display.push(info);
        } else {
            normal.push(info);
        }
    }
    normal.extend(display);
    normal
}

/// Attribute names dumped by the capability query (subset order kept).
pub const CAPABILITY_ATTRIBUTES: &[&str] = &[
    "MAX_THREADS_PER_BLOCK", "MAX_BLOCK_DIM_X", "MAX_BLOCK_DIM_Y", "MAX_BLOCK_DIM_Z",
    "MAX_GRID_DIM_X", "MAX_GRID_DIM_Y", "MAX_GRID_DIM_Z", "MAX_SHARED_MEMORY_PER_BLOCK",
    "WARP_SIZE", "MULTIPROCESSOR_COUNT", "KERNEL_EXEC_TIMEOUT", "INTEGRATED",
    "CAN_MAP_HOST_MEMORY", "COMPUTE_CAPABILITY_MAJOR", "COMPUTE_CAPABILITY_MINOR",
    "MAX_THREADS_PER_MULTIPROCESSOR", "MANAGED_MEMORY",
];

pub fn device_cuda_capabilities(
    compiled_in: bool,
    init_error: Option<&str>,
    devices: &[(&str, &[(&str, i32)])],
) -> String {
    if !compiled_in {
        return String::new();
    }
    match init_error {
        Some("no_device") => "No CUDA device found\n".to_string(),
        Some(error) => format!("Error initializing CUDA: {error}"),
        None => {
            let mut out = String::new();
            for (name, attrs) in devices {
                out.push_str(&format!("\t{name}\n"));
                for (attr, value) in *attrs {
                    out.push_str(&format!("\t\tCU_DEVICE_ATTRIBUTE_{attr}\t\t\t{value}\n"));
                }
                out.push('\n');
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn probed(name: &str, display: bool) -> ProbedDevice {
        ProbedDevice {
            name: name.into(), supported: true, pci_domain: 0, pci_bus: 1, pci_device: 0,
            peer_access: vec![], kernel_exec_timeout: display, compute_preemption: !display,
            oidn_supported: true, dlss_supported: false, hardware_raytracing: false,
        }
    }
    #[test]
    fn init_caching_and_driver_gate() {
        let mut state = CudaInitState::default();
        assert!(device_cuda_init(&mut state, true, true, true, false, true));
        assert!(device_cuda_init(&mut state, true, true, false, false, false));
        assert!(!device_cuda_init(&mut CudaInitState::default(), false, true, true, true, true));
        assert!(meets_driver_requirement(13000));
        assert!(!meets_driver_requirement(12090));
    }
    #[test]
    fn info_and_capabilities() {
        let devices = device_cuda_info(true, 13000, &[probed("A", true), probed("B", false)]);
        assert_eq!(devices[0].description, "B");
        assert!(devices[1].display_device);
        assert_eq!(devices[0].denoisers, DENOISER_OPENIMAGEDENOISE);
        let caps = device_cuda_capabilities(true, None, &[("B", &[("WARP_SIZE", 32)])]);
        assert!(caps.contains("CU_DEVICE_ATTRIBUTE_WARP_SIZE"));
        assert_eq!(device_cuda_capabilities(false, None, &[]), "");
    }
}
