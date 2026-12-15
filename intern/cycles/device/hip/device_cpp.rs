//! Rust port of `intern/cycles/device/hip/device.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/device.cpp";
pub const ORIGINAL_LINES: u32 = 336;
pub const STATUS: &str = "written-partial: native HIP driver enumeration/attribute queries omitted; init gating with driver-requirement reporting, HIPRT-vs-HIP creation choice, device filtering, peer/display/denoiser flags, PCI id formatting and capability dump modelled over stand-ins";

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HipInitState {
    pub initialized: bool,
    pub result: bool,
}

/// Init outcome plus whether the driver meets the requirement; an old
/// driver fails init but still reports the requirement miss so the UI
/// can explain it.
pub fn device_hip_init(
    state: &mut HipInitState,
    compiled_in: bool,
    dynload: bool,
    hipew_success: bool,
    driver_supported: bool,
    have_precompiled_kernels: bool,
    compiler_path_found: bool,
) -> (bool, bool) {
    if !compiled_in {
        return (false, true);
    }
    if !dynload {
        return (true, true);
    }
    if state.initialized {
        return (state.result, driver_supported);
    }
    state.initialized = true;
    if !hipew_success {
        state.result = false;
        return (false, driver_supported);
    }
    if !driver_supported {
        state.result = false;
        return (false, false);
    }
    state.result = have_precompiled_kernels || compiler_path_found;
    (state.result, true)
}

pub fn hipew_init_failure_message(kind: &str) -> &'static str {
    match kind {
        "atexit" => "Error setting up atexit() handler",
        "old_driver" => "Driver version too old",
        _ => "Error opening HIP dynamic library",
    }
}

/// Hardware raytracing selects the HIPRT implementation.
pub fn device_hip_create(
    compiled_in: bool,
    info: &DeviceInfoStandIn,
    headless: bool,
) -> Result<(&'static str, bool), &'static str> {
    if !compiled_in {
        return Err("Request to create HIP device without compiled-in support");
    }
    Ok((if info.use_hardware_raytracing { "HIPRT" } else { "HIP" }, headless))
}

pub fn device_hip_info(init_ok: bool, probed: &[ProbedDevice]) -> Vec<DeviceInfoStandIn> {
    if !init_ok {
        return Vec::new();
    }
    let mut normal = Vec::new();
    let mut display = Vec::new();
    for (num, device) in probed.iter().enumerate() {
        if !device.supported {
            continue;
        }
        let mut info = DeviceInfoStandIn {
            device_type: "HIP",
            description: device.name.clone(),
            id: format!(
                "HIP_{}_{:04x}:{:02x}:{:02x}",
                device.name, device.pci_domain, device.pci_bus, device.pci_device
            ),
            num: num as i32,
            has_nanovdb: true,
            has_gpu_queue: true,
            use_hardware_raytracing: device.hardware_raytracing,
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
        if device.kernel_exec_timeout {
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

pub fn device_hip_capabilities(
    compiled_in: bool,
    init_error: Option<&str>,
    devices: &[(&str, &[(&str, i32)])],
) -> String {
    if !compiled_in {
        return String::new();
    }
    match init_error {
        Some("no_device") => "No HIP device found\n".to_string(),
        Some(error) => format!("Error initializing HIP: {error}"),
        None => {
            let mut out = String::new();
            for (name, attrs) in devices {
                out.push_str(&format!("\t{name}\n"));
                for (attr, value) in *attrs {
                    out.push_str(&format!("\t\t{attr}\t\t\t{value}\n"));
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
    #[test]
    fn init_driver_reporting() {
        let mut state = HipInitState::default();
        assert_eq!(device_hip_init(&mut state, true, true, true, false, true, true), (false, false));
        let mut state = HipInitState::default();
        assert_eq!(device_hip_init(&mut state, true, true, true, true, false, true), (true, true));
    }
    #[test]
    fn create_and_info() {
        let mut info = DeviceInfoStandIn::default();
        info.use_hardware_raytracing = true;
        assert_eq!(device_hip_create(true, &info, true).unwrap().0, "HIPRT");
        assert!(device_hip_create(false, &info, true).is_err());
        let probed = vec![ProbedDevice {
            name: "RX".into(), supported: true, pci_domain: 0, pci_bus: 3, pci_device: 0,
            peer_access: vec![], kernel_exec_timeout: false, compute_preemption: true,
            oidn_supported: true, dlss_supported: false, hardware_raytracing: true,
        }];
        let devices = device_hip_info(true, &probed);
        assert_eq!(devices[0].id, "HIP_RX_0000:03:00");
        assert!(devices[0].use_hardware_raytracing);
    }
}
