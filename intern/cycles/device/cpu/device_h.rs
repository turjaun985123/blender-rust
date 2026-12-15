//! Rust port of `intern/cycles/device/cpu/device.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/device.h";
pub const ORIGINAL_LINES: u32 = 27;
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

/// Declaration of the CPU device factory.
pub fn device_cpu_create(info: &DeviceInfoStandIn, headless: bool) -> CpuDeviceHandle {
    CpuDeviceHandle { info: info.clone(), headless }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CpuDeviceHandle {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
}

/// Declaration of CPU device enumeration (prepends the CPU entry).
pub fn device_cpu_info(devices: &mut Vec<DeviceInfoStandIn>, cpu_brand: &str, guiding: bool, oidn: bool) {
    devices.insert(0, cpu_device_info(cpu_brand, guiding, oidn));
}

pub fn cpu_device_info(cpu_brand: &str, guiding: bool, oidn: bool) -> DeviceInfoStandIn {
    DeviceInfoStandIn {
        device_type: "CPU",
        description: cpu_brand.to_string(),
        id: "CPU".to_string(),
        num: 0,
        has_osl: true,
        has_nanovdb: true,
        has_profiling: true,
        has_guiding: guiding,
        denoisers: if oidn { 4 } else { 0 },
        ..Default::default()
    }
}

/// Declaration of the CPU capability string query.
pub fn device_cpu_capabilities(supports_avx2: bool) -> &'static str {
    if supports_avx2 { "AVX2" } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declarations_behave() {
        let mut devices = vec![DeviceInfoStandIn::default()];
        device_cpu_info(&mut devices, "Test CPU", true, true);
        assert_eq!(devices[0].description, "Test CPU");
        assert_eq!(device_cpu_capabilities(true), "AVX2");
        assert!(device_cpu_create(&devices[0], true).headless);
    }
}
