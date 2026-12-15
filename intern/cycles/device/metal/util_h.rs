//! Rust port of `intern/cycles/device/metal/util.h`: Apple GPU
//! architecture classification and the static Metal helper surface.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/util.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

/// Apple GPU generations. `Unknown` stays last so future parts get
/// the most recent defaults from comparison operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppleGpuArchitecture {
    M1,
    M2,
    M2Big,
    M3,
    Unknown,
}

impl AppleGpuArchitecture {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::M1 => "APPLE_M1",
            Self::M2 => "APPLE_M2",
            Self::M2Big => "APPLE_M2_BIG",
            Self::M3 => "APPLE_M3",
            Self::Unknown => "APPLE_UNKNOWN",
        }
    }
    /// Hardware raytracing defaults on for M3 and newer (including
    /// unknown future parts, by the ordering above).
    pub fn metalrt_by_default(&self) -> bool {
        *self >= Self::M3
    }
}

/// Static helper operations declared by the header.
pub const METAL_INFO_OPERATIONS: [&str; 5] = [
    "get_usable_devices",
    "get_apple_gpu_core_count",
    "get_apple_gpu_architecture",
    "optimal_sort_partition_elements",
    "get_device_name",
];

/// A Metal device as the helpers see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalDeviceInfo {
    pub name: String,
    pub gpu_core_count: i32,
    pub has_unified_memory: bool,
}

impl MetalDeviceInfo {
    pub fn new(name: &str, gpu_core_count: i32, has_unified_memory: bool) -> Self {
        Self { name: name.to_string(), gpu_core_count, has_unified_memory }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn architecture_ordering() {
        assert!(AppleGpuArchitecture::M1 < AppleGpuArchitecture::M2);
        assert!(AppleGpuArchitecture::M2Big < AppleGpuArchitecture::M3);
        assert!(AppleGpuArchitecture::Unknown > AppleGpuArchitecture::M3);
        assert!(!AppleGpuArchitecture::M2Big.metalrt_by_default());
        assert!(AppleGpuArchitecture::M3.metalrt_by_default());
        assert!(AppleGpuArchitecture::Unknown.metalrt_by_default());
        assert_eq!(AppleGpuArchitecture::M2Big.as_str(), "APPLE_M2_BIG");
        assert_eq!(METAL_INFO_OPERATIONS.len(), 5);
    }
}
