//! Rust port of `intern/cycles/device/optix/device.h`: OptiX device
//! initialisation (with optional driver-requirement report), creation,
//! and derivation of OptiX device infos from CUDA device infos.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/device.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// Types the header only forward-declares, in declaration order.
pub const FORWARD_DECLS: [&str; 4] = ["Device", "DeviceInfo", "Profiler", "Stats"];

/// One exported function of the header, described rather than linked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportDecl {
    pub name: &'static str,
    pub purpose: &'static str,
}

pub const EXPORTS: [ExportDecl; 3] = [
    ExportDecl { name: "device_optix_init", purpose: "load OptiX, optionally report driver check" },
    ExportDecl { name: "device_optix_create", purpose: "construct device from DeviceInfo" },
    ExportDecl { name: "device_optix_info", purpose: "derive OptiX infos from CUDA infos" },
];

/// Result of initialisation: the boolean return plus the optional
/// out-parameter telling whether the driver is new enough. Keeping the
/// two apart matters: OptiX may load yet still refuse old drivers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptixInitResult {
    pub loaded: bool,
    pub meets_driver_requirement: Option<bool>,
}

impl OptixInitResult {
    pub fn usable(&self) -> bool {
        self.loaded && self.meets_driver_requirement != Some(false)
    }
}

/// Minimum driver generation the requirement check refers to, as
/// (major, minor) so callers can compare without parsing strings.
pub const MIN_DRIVER: (u32, u32) = (470, 0);

pub fn driver_meets_requirement(major: u32, minor: u32) -> bool {
    (major, minor) >= MIN_DRIVER
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_result_logic() {
        assert!(OptixInitResult { loaded: true, meets_driver_requirement: None }.usable());
        assert!(!OptixInitResult { loaded: true, meets_driver_requirement: Some(false) }.usable());
        assert!(!OptixInitResult::default().usable());
        assert!(driver_meets_requirement(535, 1));
        assert!(!driver_meets_requirement(460, 90));
        assert_eq!(EXPORTS[2].name, "device_optix_info");
    }
}
