// Platform identification: support-level key and GPU name construction,
// global platform state init/clear, type matching, device list and
// UUID/LUID access, and Intel architecture classification by device id.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_platform.cc";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub u32);
impl Flags {
    pub const ANY: Self = Self(u32::MAX);
    pub fn matches(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
pub mod device {
    use super::Flags;
    pub const NVIDIA: Flags = Flags(1 << 0);
    pub const AMD: Flags = Flags(1 << 1);
    pub const INTEL: Flags = Flags(1 << 2);
    pub const APPLE: Flags = Flags(1 << 3);
    pub const QUALCOMM: Flags = Flags(1 << 4);
    pub const UNKNOWN: Flags = Flags(1 << 5);
    /// Match-any mask (upstream `GPU_DEVICE_ANY = 0xff` in the combined
    /// platform bitfield; local modules rebase their bits to zero).
    pub const ANY: Flags = Flags::ANY;
}
pub mod os {
    use super::Flags;
    pub const WINDOWS: Flags = Flags(1 << 0);
    pub const MACOS: Flags = Flags(1 << 1);
    pub const LINUX: Flags = Flags(1 << 2);
}
pub mod driver {
    use super::Flags;
    pub const NVIDIA: Flags = Flags(1 << 0);
    pub const AMD: Flags = Flags(1 << 1);
    pub const INTEL: Flags = Flags(1 << 2);
    pub const MESA: Flags = Flags(1 << 3);
    /// Match-any mask (upstream `GPU_DRIVER_ANY = 0xff0000` in the combined
    /// platform bitfield; local modules rebase their bits to zero).
    pub const ANY: Flags = Flags::ANY;
}
pub mod backend {
    use super::Flags;
    pub const NONE: Flags = Flags(0);
    pub const OPENGL: Flags = Flags(1 << 0);
    pub const VULKAN: Flags = Flags(1 << 1);
    pub const METAL: Flags = Flags(1 << 2);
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntelGpuArch { Gen9AndOlder, Gen11, Xe, Xe2, Xe3AndNewer }

fn single_line(text: &str) -> String {
    text.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).collect()
}
pub fn create_key(support_level: SupportLevel, vendor: &str,
                  renderer: &str, version: &str) -> String {
    single_line(&format!("{{{vendor}/{renderer}/{version}}}={}",
                         support_level.descriptor()))
}
pub fn create_gpu_name(vendor: &str, renderer: &str, version: &str) -> String {
    single_line(&format!("{vendor} {renderer} {version}"))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlatformDevice {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
}

#[derive(Debug)]
pub struct PlatformGlobal {
    pub initialized: bool,
    pub device: Flags,
    pub os: Flags,
    pub driver: Flags,
    pub support_level: SupportLevel,
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub support_key: String,
    pub gpu_name: String,
    pub backend: Flags,
    pub architecture_type: ArchitectureType,
    pub devices: Vec<PlatformDevice>,
    pub device_uuid: [u8; 16],
    pub device_luid: [u8; 8],
    pub device_luid_node_mask: u32,
}
impl Default for PlatformGlobal {
    fn default() -> Self {
        Self { initialized: false, device: device::UNKNOWN, os: Flags(0),
            driver: Flags(0), support_level: SupportLevel::Unsupported,
            vendor: String::new(), renderer: String::new(), version: String::new(),
            support_key: String::new(), gpu_name: String::new(),
            backend: backend::NONE, architecture_type: ArchitectureType::Imr,
            devices: Vec::new(), device_uuid: [0; 16], device_luid: [0; 8],
            device_luid_node_mask: 0 }
    }
}
impl PlatformGlobal {
    pub fn init(&mut self, device: Flags, os: Flags, driver: Flags,
                support_level: SupportLevel, backend: Flags,
                vendor: Option<&str>, renderer: Option<&str>,
                version: Option<&str>, architecture: ArchitectureType) {
        self.clear();
        self.initialized = true;
        self.device = device;
        self.os = os;
        self.driver = driver;
        self.support_level = support_level;
        let vendor = vendor.unwrap_or("UNKNOWN");
        let renderer = renderer.unwrap_or("UNKNOWN");
        let version = version.unwrap_or("UNKNOWN");
        self.vendor = vendor.into();
        self.renderer = renderer.into();
        self.version = version.into();
        self.support_key = create_key(support_level, vendor, renderer, version);
        self.gpu_name = create_gpu_name(vendor, renderer, version);
        self.backend = backend;
        self.architecture_type = architecture;
    }
    pub fn clear(&mut self) {
        self.vendor.clear();
        self.renderer.clear();
        self.version.clear();
        self.support_key.clear();
        self.gpu_name.clear();
        self.devices.clear();
        self.device_uuid = [0; 16];
        self.device_luid = [0; 8];
        self.device_luid_node_mask = 0;
        self.initialized = false;
    }
    pub fn type_matches(&self, device: Flags, os: Flags, driver: Flags) -> bool {
        self.type_matches_ex(device, os, driver, Flags::ANY)
    }
    pub fn type_matches_ex(&self, device: Flags, os: Flags, driver: Flags,
                           backend: Flags) -> bool {
        self.device.matches(device) && self.os.matches(os)
            && self.driver.matches(driver) && self.backend.matches(backend)
    }
    pub fn devices_list(&self) -> &[PlatformDevice] { &self.devices }
    pub fn uuid(&self) -> &[u8; 16] { &self.device_uuid }
    pub fn luid(&self) -> &[u8; 8] { &self.device_luid }
    pub fn luid_node_mask(&self) -> u32 { self.device_luid_node_mask }
}

pub fn intel_arch(device_id: u32) -> IntelGpuArch {
    match device_id & 0xff00 {
        0x2900 | 0x2a00 | 0x2e00 | 0x0000 | 0x0100 | 0x0f00 | 0x0400 | 0x0c00
        | 0x0d00 | 0x0a00 | 0x2200 | 0x1600 | 0x5a00 | 0x1900 | 0x1a00 | 0x3100
        | 0x5900 | 0x8700 | 0x3e00 | 0x9b00 => IntelGpuArch::Gen9AndOlder,
        0x8a00 | 0x4500 | 0x4e00 => IntelGpuArch::Gen11,
        0x9a00 | 0x4c00 | 0x4900 | 0x4600 | 0x4f00 | 0x5600 | 0xa700 | 0x7d00
        | 0xb600 => IntelGpuArch::Xe,
        0x6400 | 0xe200 => IntelGpuArch::Xe2,
        _ => IntelGpuArch::Xe3AndNewer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_builds_key_and_name() {
        let mut global = PlatformGlobal::default();
        global.init(device::AMD, os::LINUX, driver::MESA,
                    SupportLevel::Supported, backend::VULKAN,
                    Some("AMD"), Some("Radeon\nVega"), Some("4.6"),
                    ArchitectureType::Imr);
        assert!(global.initialized);
        assert_eq!(global.gpu_name, "AMD Radeon Vega 4.6");
        assert!(global.support_key.ends_with("=SUPPORTED"));
        assert!(global.type_matches(device::ANY, os::LINUX, driver::ANY));
        assert!(!global.type_matches(device::NVIDIA, os::LINUX, driver::ANY));
        assert!(global.type_matches_ex(device::AMD, os::LINUX, driver::MESA,
                                       backend::VULKAN));
        global.clear();
        assert!(!global.initialized);
    }
    #[test]
    fn intel_classification() {
        assert_eq!(intel_arch(0x3e9b), IntelGpuArch::Gen9AndOlder);
        assert_eq!(intel_arch(0x8a52), IntelGpuArch::Gen11);
        assert_eq!(intel_arch(0x9a49), IntelGpuArch::Xe);
        assert_eq!(intel_arch(0xe20b), IntelGpuArch::Xe2);
        assert_eq!(intel_arch(0xb0a0), IntelGpuArch::Xe3AndNewer);
    }
    #[test]
    fn unknown_strings() {
        let mut global = PlatformGlobal::default();
        global.init(device::UNKNOWN, os::LINUX, driver::MESA,
                    SupportLevel::Unsupported, backend::NONE,
                    None, None, None, ArchitectureType::Imr);
        assert_eq!(global.vendor, "UNKNOWN");
        assert!(global.support_key.contains("UNSUPPORTED"));
    }
}
