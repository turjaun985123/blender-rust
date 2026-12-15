//! Rust port of `intern/cycles/device/cuda/device.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/device.h";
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

/// Declaration: one-time CUDA library initialisation.
pub fn device_cuda_init(compiled_in: bool, dynload_ok: bool, kernels_or_compiler: bool) -> bool {
    compiled_in && dynload_ok && kernels_or_compiler
}

#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceHandle {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
}

/// Declaration of the CUDA device factory.
pub fn device_cuda_create(info: &DeviceInfoStandIn, headless: bool) -> CudaDeviceHandle {
    CudaDeviceHandle { info: info.clone(), headless }
}

/// Declaration of CUDA device enumeration.
pub fn device_cuda_info(devices: &mut Vec<DeviceInfoStandIn>, probed: &[ProbedDevice], driver_cuda_version: i32) {
    devices.extend(enumerate_cuda_devices(probed, driver_cuda_version));
}

pub fn enumerate_cuda_devices(probed: &[ProbedDevice], driver_cuda_version: i32) -> Vec<DeviceInfoStandIn> {
    let meets = driver_cuda_version / 1000 >= 13;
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

/// Declaration of the CUDA capability dump.
pub fn device_cuda_capabilities(init_error: Option<&str>, device_names: &[&str]) -> String {
    match init_error {
        Some("no_device") => "No CUDA device found\n".to_string(),
        Some(error) => format!("Error initializing CUDA: {error}"),
        None => device_names.iter().map(|n| format!("\t{n}\n\n")).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enumeration_orders_display_last() {
        let probed = vec![
            ProbedDevice {
                name: "DisplayGPU".into(), supported: true, pci_domain: 0, pci_bus: 1,
                pci_device: 0, peer_access: vec![false, true], kernel_exec_timeout: true,
                compute_preemption: false, oidn_supported: true, dlss_supported: false,
                hardware_raytracing: false,
            },
            ProbedDevice {
                name: "ComputeGPU".into(), supported: true, pci_domain: 0, pci_bus: 2,
                pci_device: 0, peer_access: vec![true, false], kernel_exec_timeout: false,
                compute_preemption: true, oidn_supported: false, dlss_supported: true,
                hardware_raytracing: false,
            },
        ];
        let devices = enumerate_cuda_devices(&probed, 12000);
        assert_eq!(devices[0].description, "ComputeGPU");
        assert!(devices[1].display_device);
        assert!(!devices[0].meets_driver_requirement);
        assert!(devices[0].has_peer_memory);
        assert_eq!(devices[1].id, "CUDA_DisplayGPU_0000:01:00");
    }
}
