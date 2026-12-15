//! Rust port of `intern/cycles/device/metal/device.h`: the Metal
//! backend entry points declared for the generic device layer.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/device.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

pub const FORWARD_DECLS: [&str; 4] = ["Device", "DeviceInfo", "Profiler", "Stats"];

/// Entry points, in declaration order.
pub const FUNCTIONS: [&str; 5] = [
    "device_metal_init",
    "device_metal_exit",
    "device_metal_create",
    "device_metal_info",
    "device_metal_capabilities",
];

/// Whether the backend was compiled in; without it init fails, create
/// yields nothing, info is empty and capabilities are blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetalBackend {
    pub compiled_in: bool,
}

impl MetalBackend {
    pub fn new(compiled_in: bool) -> Self {
        Self { compiled_in }
    }
    pub fn device_metal_init(&self) -> bool {
        self.compiled_in
    }
    /// Exit deinitialises the kernel shader cache.
    pub fn device_metal_exit(&self) -> Option<&'static str> {
        self.compiled_in.then_some("MetalDeviceKernels::static_deinitialize")
    }
    pub fn device_metal_create(&self) -> Option<&'static str> {
        self.compiled_in.then_some("MetalDevice")
    }
    pub fn device_metal_capabilities(&self, device_names: &[String]) -> String {
        if !self.compiled_in {
            return String::new();
        }
        if device_names.is_empty() {
            return "No Metal devices found\n".to_string();
        }
        let mut result = format!("Number of devices: {}\n", device_names.len());
        for name in device_names {
            result += &format!("\t\tDevice: {name}\n");
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiled_in_and_out() {
        let on = MetalBackend::new(true);
        assert!(on.device_metal_init());
        assert_eq!(on.device_metal_create(), Some("MetalDevice"));
        assert!(on.device_metal_exit().is_some());
        assert_eq!(on.device_metal_capabilities(&[]), "No Metal devices found\n");
        let caps = on.device_metal_capabilities(&["Apple M2 (GPU - 10 cores)".to_string()]);
        assert!(caps.contains("Number of devices: 1"));
        assert!(caps.contains("\t\tDevice: Apple M2"));
        let off = MetalBackend::new(false);
        assert!(!off.device_metal_init());
        assert_eq!(off.device_metal_create(), None);
        assert_eq!(off.device_metal_capabilities(&["x".to_string()]), "");
        assert_eq!(FUNCTIONS.len(), 5);
    }
}
