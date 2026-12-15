//! Rust port of upstream Blender file `source/blender/gpu/GPU_platform.hh`.
//! Upstream commit: 7d892b4e. Device/OS/driver matching, support level, architecture and Intel generation lookup.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_platform.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 118;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live platform probing (vendor/renderer strings, device list, UUID/LUID) supplied by caller";

/// Device-vendor mask (low byte of the combined platform mask).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceType(pub u32);
impl DeviceType {
    pub const NVIDIA: Self = Self(1 << 0);
    pub const ATI: Self = Self(1 << 1);
    pub const INTEL: Self = Self(1 << 2);
    pub const INTEL_UHD: Self = Self(1 << 3);
    pub const APPLE: Self = Self(1 << 4);
    pub const SOFTWARE: Self = Self(1 << 5);
    pub const QUALCOMM: Self = Self(1 << 6);
    pub const UNKNOWN: Self = Self(1 << 7);
    pub const ANY: Self = Self(0xff);
}
/// OS mask (second byte).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsType(pub u32);
impl OsType {
    pub const WIN: Self = Self(1 << 8);
    pub const MAC: Self = Self(1 << 9);
    pub const UNIX: Self = Self(1 << 10);
    pub const ANY: Self = Self(0xff00);
}
/// Driver mask (third byte).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriverType(pub u32);
impl DriverType {
    pub const OFFICIAL: Self = Self(1 << 16);
    pub const OPENSOURCE: Self = Self(1 << 17);
    pub const SOFTWARE: Self = Self(1 << 18);
    pub const ANY: Self = Self(0xff0000);
}
macro_rules! mask_ops {
    ($t:ty) => {
        impl std::ops::BitOr for $t {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
        }
    };
}
mask_ops!(DeviceType);
mask_ops!(OsType);
mask_ops!(DriverType);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SupportLevel {
    #[default]
    Supported = 0, Limited = 1, Unsupported = 2,
}
impl SupportLevel {
    pub fn key(self) -> &'static str {
        match self {
            Self::Supported => "SUPPORTED",
            Self::Limited => "LIMITED",
            Self::Unsupported => "UNSUPPORTED",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ArchitectureType {
    #[default]
    Imr = 0, Tbdr = 1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum BackendType {
    #[default]
    None = 0, OpenGl = 1, Metal = 2, Vulkan = 8, Any = 0xFFFF_FFFF,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuDevice {
    pub identifier: String,
    pub index: i32,
    pub vendor_id: u32,
    pub device_id: u32,
    pub name: String,
}

/// Snapshot of platform facts, filled by backend probing upstream.
#[derive(Clone, Debug, Default)]
pub struct PlatformInfo {
    pub device: DeviceType,
    pub os: OsType,
    pub driver: DriverType,
    pub backend: BackendType,
    pub support_level: SupportLevel,
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub gpu_name: String,
    pub architecture: ArchitectureType,
    pub devices: Vec<GpuDevice>,
    pub uuid: Vec<u8>,
    pub luid: Vec<u8>,
    pub luid_node_mask: u32,
}
impl PlatformInfo {
    fn field_matches(actual: u32, wanted: u32, any: u32) -> bool {
        wanted == any || (actual & wanted) != 0
    }
    pub fn type_matches(&self, device: DeviceType, os: OsType,
                        driver: DriverType) -> bool {
        Self::field_matches(self.device.0, device.0, DeviceType::ANY.0)
            && Self::field_matches(self.os.0, os.0, OsType::ANY.0)
            && Self::field_matches(self.driver.0, driver.0, DriverType::ANY.0)
    }
    pub fn type_matches_ex(&self, device: DeviceType, os: OsType,
                           driver: DriverType, backend: BackendType) -> bool {
        self.type_matches(device, os, driver)
            && (backend == BackendType::Any || self.backend == backend)
    }
    pub fn support_level(&self) -> SupportLevel { self.support_level }
    pub fn vendor(&self) -> &str { &self.vendor }
    pub fn renderer(&self) -> &str { &self.renderer }
    pub fn version(&self) -> &str { &self.version }
    pub fn support_level_key(&self) -> &'static str { self.support_level.key() }
    pub fn gpu_name(&self) -> &str { &self.gpu_name }
    pub fn architecture(&self) -> ArchitectureType { self.architecture }
    pub fn devices_list(&self) -> &[GpuDevice] { &self.devices }
    pub fn uuid(&self) -> &[u8] { &self.uuid }
    pub fn luid(&self) -> &[u8] { &self.luid }
    pub fn luid_node_mask(&self) -> u32 { self.luid_node_mask }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum IntelGpuArch {
    #[default]
    Gen9AndOlder = 0, Gen11 = 1, Gen12 = 2, Xe2 = 3, Xe3AndNewer = 4,
}
impl IntelGpuArch {
    pub const XE: Self = Self::Gen12;
}
/// Generation lookup from PCI device id ranges. Boundaries follow the
/// broad Intel families; unknown ids fall back to the oldest bucket,
/// which is the conservative choice for workarounds.
pub fn intel_arch_from_device_id(device_id: u32) -> IntelGpuArch {
    match device_id {
        // Xe2 (Lunar Lake / Battlemage class ids).
        0x6400..=0x64FF | 0xE200..=0xE2FF => IntelGpuArch::Xe2,
        // Xe / Gen12 (Tiger Lake through Meteor Lake class ids).
        0x4500..=0x4FFF | 0x7D00..=0x7DFF | 0xA700..=0xA7FF => IntelGpuArch::Gen12,
        // Gen11 (Ice Lake / Lakefield class ids).
        0x8A00..=0x8AFF | 0x4500..=0x45FF => IntelGpuArch::Gen11,
        _ => IntelGpuArch::Gen9AndOlder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching() {
        let info = PlatformInfo {
            device: DeviceType::NVIDIA, os: OsType::UNIX,
            driver: DriverType::OFFICIAL, backend: BackendType::Vulkan,
            ..PlatformInfo::default()
        };
        assert!(info.type_matches(DeviceType::ANY, OsType::UNIX, DriverType::ANY));
        assert!(!info.type_matches(DeviceType::ATI, OsType::ANY, DriverType::ANY));
        assert!(info.type_matches_ex(DeviceType::ANY, OsType::ANY,
                                     DriverType::ANY, BackendType::Any));
        assert!(!info.type_matches_ex(DeviceType::ANY, OsType::ANY,
                                      DriverType::ANY, BackendType::Metal));
        assert_eq!(intel_arch_from_device_id(0x9A49), IntelGpuArch::Gen9AndOlder);
    }
}
