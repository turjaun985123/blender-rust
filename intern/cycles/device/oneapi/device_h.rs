//! Rust port of `intern/cycles/device/oneapi/device.h`: declarations for
//! SYCL/oneAPI device initialisation, enumeration, creation and the
//! human-readable capability summary.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/device.h";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// Types the header only forward-declares, in declaration order.
pub const FORWARD_DECLS: [&str; 4] = ["Device", "DeviceInfo", "Profiler", "Stats"];

/// One exported function of the header, described rather than linked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportDecl {
    pub name: &'static str,
    pub purpose: &'static str,
}

/// All four declarations, in header order.
pub const EXPORTS: [ExportDecl; 4] = [
    ExportDecl { name: "device_oneapi_init", purpose: "load SYCL runtime, report success" },
    ExportDecl { name: "device_oneapi_create", purpose: "construct device from DeviceInfo" },
    ExportDecl { name: "device_oneapi_info", purpose: "append enumerated devices to list" },
    ExportDecl { name: "device_oneapi_capabilities", purpose: "describe supported features" },
];

pub fn export_named(name: &str) -> Option<&'static ExportDecl> {
    EXPORTS.iter().find(|e| e.name == name)
}

/// Lifecycle gate mirroring init-then-use: enumeration and creation are
/// only meaningful after a successful init.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OneapiLifecycle {
    #[default]
    Uninitialised,
    Ready,
    Failed,
}

impl OneapiLifecycle {
    pub fn init(&mut self, runtime_loaded: bool) -> bool {
        *self = if runtime_loaded { Self::Ready } else { Self::Failed };
        runtime_loaded
    }
    pub fn can_enumerate(&self) -> bool {
        matches!(self, Self::Ready)
    }
    pub fn can_create(&self) -> bool {
        matches!(self, Self::Ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exports_and_lifecycle() {
        assert_eq!(EXPORTS.len(), 4);
        assert!(export_named("device_oneapi_info").is_some());
        let mut life = OneapiLifecycle::default();
        assert!(!life.can_create());
        assert!(life.init(true));
        assert!(life.can_enumerate() && life.can_create());
        assert!(!life.init(false));
        assert!(!life.can_create());
    }
}
