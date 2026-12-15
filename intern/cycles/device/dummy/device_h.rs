//! Rust port of `intern/cycles/device/dummy/device.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/dummy/device.h";
pub const ORIGINAL_LINES: u32 = 21;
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

#[derive(Clone, Debug, PartialEq)]
pub struct DummyDeviceHandle {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
    pub error_msg: String,
}

/// Declaration of the dummy-device factory, used when creating a real
/// rendering device fails.
pub fn device_dummy_create(info: &DeviceInfoStandIn, headless: bool) -> DummyDeviceHandle {
    DummyDeviceHandle { info: info.clone(), headless, error_msg: info.error_msg.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn factory_carries_error() {
        let mut info = DeviceInfoStandIn::default();
        info.error_msg = "no device".to_string();
        assert_eq!(device_dummy_create(&info, true).error_msg, "no device");
    }
}
