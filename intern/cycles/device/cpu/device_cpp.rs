//! Rust port of `intern/cycles/device/cpu/device.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/device.cpp";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfoStandIn {
    pub device_type: &'static str,
    pub description: String,
    pub id: String,
    pub num: i32,
    pub has_osl: bool,
    pub has_nanovdb: bool,
    pub has_profiling: bool,
    pub has_guiding: bool,
    pub denoisers: u32,
    pub cpu_threads: i32,
    pub error_msg: String,
}

impl Default for DeviceInfoStandIn {
    fn default() -> Self {
        Self {
            device_type: "CPU",
            description: String::new(),
            id: "CPU".to_string(),
            num: 0,
            has_osl: false,
            has_nanovdb: false,
            has_profiling: false,
            has_guiding: false,
            denoisers: 0,
            cpu_threads: 0,
            error_msg: String::new(),
        }
    }
}

pub const DENOISER_OPENIMAGEDENOISE: u32 = 4;

#[derive(Clone, Debug, PartialEq)]
pub struct CpuDevice {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
}

pub fn device_cpu_create(info: &DeviceInfoStandIn, headless: bool) -> CpuDevice {
    CpuDevice { info: info.clone(), headless }
}

/// Enumerate the CPU: brand string as description, OSL/NanoVDB/
/// profiling always on, guiding and OpenImageDenoise when supported.
/// The CPU entry goes first in the device list.
pub fn device_cpu_info(
    devices: &mut Vec<DeviceInfoStandIn>,
    cpu_brand: &str,
    guiding_supported: bool,
    openimagedenoise_supported: bool,
) {
    let mut info = DeviceInfoStandIn {
        device_type: "CPU",
        description: cpu_brand.to_string(),
        id: "CPU".to_string(),
        num: 0,
        has_osl: true,
        has_nanovdb: true,
        has_profiling: true,
        has_guiding: guiding_supported,
        ..Default::default()
    };
    if openimagedenoise_supported {
        info.denoisers |= DENOISER_OPENIMAGEDENOISE;
    }
    devices.insert(0, info);
}

pub fn device_cpu_capabilities(supports_avx2: bool) -> &'static str {
    if supports_avx2 { "AVX2" } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_info_prepended_with_flags() {
        let mut devices = Vec::new();
        device_cpu_info(&mut devices, "Ryzen", false, true);
        assert_eq!(devices[0].id, "CPU");
        assert!(devices[0].has_osl && devices[0].has_nanovdb && devices[0].has_profiling);
        assert!(!devices[0].has_guiding);
        assert_eq!(devices[0].denoisers, DENOISER_OPENIMAGEDENOISE);
        assert_eq!(device_cpu_capabilities(false), "");
    }
}
