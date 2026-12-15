//! Private platform state: the global record of device/OS/driver/backend,
//! support level, vendor/renderer/version strings, device list and the
//! UUID/LUID identifiers.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_platform_private.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: platform probing that fills this state is recorded by the platform unit";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceType(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsType(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriverType(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackendType(pub u32);
impl DeviceType {
    pub const ANY: Self = Self(u32::MAX);
    pub const NVIDIA: Self = Self(1 << 0);
    pub const AMD: Self = Self(1 << 1);
    pub const INTEL: Self = Self(1 << 2);
    pub const APPLE: Self = Self(1 << 3);
    pub const QUALCOMM: Self = Self(1 << 4);
    pub const UNKNOWN: Self = Self(1 << 5);
    pub fn matches(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl OsType {
    pub const ANY: Self = Self(u32::MAX);
    pub const WINDOWS: Self = Self(1 << 0);
    pub const MACOS: Self = Self(1 << 1);
    pub const LINUX: Self = Self(1 << 2);
    pub fn matches(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl DriverType {
    pub const ANY: Self = Self(u32::MAX);
    pub const NVIDIA: Self = Self(1 << 0);
    pub const AMD: Self = Self(1 << 1);
    pub const INTEL: Self = Self(1 << 2);
    pub const MESA: Self = Self(1 << 3);
    pub fn matches(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl BackendType {
    pub const ANY: Self = Self(u32::MAX);
    pub const NONE: Self = Self(0);
    pub const OPENGL: Self = Self(1 << 0);
    pub const VULKAN: Self = Self(1 << 1);
    pub const METAL: Self = Self(1 << 2);
    pub fn matches(self, other: Self) -> bool { self.0 & other.0 != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportLevel { Supported, Limited, Unsupported }
impl SupportLevel {
    pub fn descriptor(self) -> &'static str {
        match self { Self::Supported => "SUPPORTED", Self::Limited => "LIMITED",
            Self::Unsupported => "UNSUPPORTED" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchitectureType { Imr, Tbr }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlatformDevice {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
}

#[derive(Debug)]
pub struct PlatformGlobal {
    pub initialized: bool,
    pub device: DeviceType,
    pub os: OsType,
    pub driver: DriverType,
    pub support_level: SupportLevel,
    pub vendor: Option<String>,
    pub renderer: Option<String>,
    pub version: Option<String>,
    pub support_key: Option<String>,
    pub gpu_name: Option<String>,
    pub backend: BackendType,
    pub architecture_type: ArchitectureType,
    pub devices: Vec<PlatformDevice>,
    pub device_uuid: [u8; 16],
    pub device_luid: [u8; 8],
    pub device_luid_node_mask: u32,
}
impl Default for PlatformGlobal {
    fn default() -> Self {
        Self { initialized: false, device: DeviceType::UNKNOWN, os: OsType(0),
            driver: DriverType(0), support_level: SupportLevel::Unsupported,
            vendor: None, renderer: None, version: None, support_key: None,
            gpu_name: None, backend: BackendType::NONE,
            architecture_type: ArchitectureType::Imr, devices: Vec::new(),
            device_uuid: [0; 16], device_luid: [0; 8], device_luid_node_mask: 0 }
    }
}
impl PlatformGlobal {
    pub fn clear(&mut self) {
        self.vendor = None;
        self.renderer = None;
        self.version = None;
        self.support_key = None;
        self.gpu_name = None;
        self.devices.clear();
        self.device_uuid = [0; 16];
        self.device_luid = [0; 8];
        self.device_luid_node_mask = 0;
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_matching_and_clear() {
        assert!(DeviceType::NVIDIA.matches(DeviceType::ANY));
        assert!(!DeviceType::NVIDIA.matches(DeviceType::AMD));
        let mut global = PlatformGlobal::default();
        global.initialized = true;
        global.vendor = Some("vendor".into());
        global.devices.push(PlatformDevice::default());
        global.clear();
        assert!(!global.initialized);
        assert!(global.vendor.is_none());
        assert!(global.devices.is_empty());
    }
}
