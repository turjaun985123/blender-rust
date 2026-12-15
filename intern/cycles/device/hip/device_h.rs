//! Rust port of `intern/cycles/device/hip/device.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/device.h";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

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

/// Declaration: one-time HIP library initialisation; also reports
/// whether the driver meets the minimum requirement.
pub fn device_hip_init(
    compiled_in: bool,
    dynload_ok: bool,
    driver_supported: bool,
    kernels_or_compiler: bool,
) -> (bool, bool) {
    if !compiled_in {
        return (false, true);
    }
    if !dynload_ok {
        return (false, driver_supported);
    }
    if !driver_supported {
        return (false, false);
    }
    (kernels_or_compiler, true)
}

#[derive(Clone, Debug, PartialEq)]
pub struct HipDeviceHandle {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
    pub hiprt: bool,
}

/// Declaration of the HIP device factory; hardware raytracing picks
/// the HIPRT device implementation.
pub fn device_hip_create(info: &DeviceInfoStandIn, headless: bool) -> HipDeviceHandle {
    HipDeviceHandle { info: info.clone(), headless, hiprt: info.use_hardware_raytracing }
}

/// Declaration of HIP device enumeration.
pub fn device_hip_info(devices: &mut Vec<DeviceInfoStandIn>, probed: &[ProbedDevice]) {
    devices.extend(enumerate_hip_devices(probed));
}

pub fn enumerate_hip_devices(probed: &[ProbedDevice]) -> Vec<DeviceInfoStandIn> {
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

/// Declaration of the HIP capability dump.
pub fn device_hip_capabilities(init_error: Option<&str>, device_names: &[&str]) -> String {
    match init_error {
        Some("no_device") => "No HIP device found\n".to_string(),
        Some(error) => format!("Error initializing HIP: {error}"),
        None => device_names.iter().map(|n| format!("\t{n}\n\n")).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_and_create() {
        assert_eq!(device_hip_init(true, true, false, true), (false, false));
        assert_eq!(device_hip_init(true, true, true, true), (true, true));
        let mut info = DeviceInfoStandIn::default();
        info.use_hardware_raytracing = true;
        assert!(device_hip_create(&info, true).hiprt);
    }
}
