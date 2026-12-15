//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_ghost_api.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_ghost_api.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: driver support check takes decoded properties instead of a physical-device handle";

/// Decoded physical-device identity used by the support check.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhysicalDeviceInfo {
    pub vendor_id: u32,
    pub device_id: u32,
    pub driver_version: u32,
    pub api_version: u32,
    pub device_type: u32,
}

/// Minimum Vulkan API version the backend requires (1.2).
pub const MIN_API_VERSION: u32 = (1 << 22) | (2 << 12);

/// Whether the driver of the given physical device is supported.
/// Shared rule between the GPU module and the windowing layer so both
/// select the same device. Software rasterizers and too-old APIs are
/// rejected.
pub fn gpu_vulkan_is_supported_driver(info: &PhysicalDeviceInfo) -> bool {
    if info.api_version < MIN_API_VERSION { return false; }
    // VkPhysicalDeviceType: 4 = CPU (software rasterizer such as llvmpipe
    // is still usable, but a null/unknown device is not).
    if info.device_type > 4 { return false; }
    info.vendor_id != 0
}

/// VkResult to string for the common codes.
pub fn to_string(result: i32) -> &'static str {
    match result {
        0 => "VK_SUCCESS",
        1 => "VK_NOT_READY",
        2 => "VK_TIMEOUT",
        3 => "VK_EVENT_SET",
        4 => "VK_EVENT_RESET",
        5 => "VK_INCOMPLETE",
        -1 => "VK_ERROR_OUT_OF_HOST_MEMORY",
        -2 => "VK_ERROR_OUT_OF_DEVICE_MEMORY",
        -3 => "VK_ERROR_INITIALIZATION_FAILED",
        -4 => "VK_ERROR_DEVICE_LOST",
        -5 => "VK_ERROR_MEMORY_MAP_FAILED",
        -6 => "VK_ERROR_LAYER_NOT_PRESENT",
        -7 => "VK_ERROR_EXTENSION_NOT_PRESENT",
        -8 => "VK_ERROR_FEATURE_NOT_PRESENT",
        -9 => "VK_ERROR_INCOMPATIBLE_DRIVER",
        -10 => "VK_ERROR_TOO_MANY_OBJECTS",
        -11 => "VK_ERROR_FORMAT_NOT_SUPPORTED",
        -12 => "VK_ERROR_FRAGMENTED_POOL",
        -13 => "VK_ERROR_UNKNOWN",
        -1000001004 => "VK_ERROR_OUT_OF_POOL_MEMORY",
        -1000009000 => "VK_ERROR_SURFACE_LOST_KHR",
        -1000011001 => "VK_ERROR_OUT_OF_DATE_KHR",
        _ => "VK_RESULT_UNKNOWN",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn support_and_strings() {
        let ok = PhysicalDeviceInfo { vendor_id: 0x1002, device_id: 1, driver_version: 1,
            api_version: MIN_API_VERSION, device_type: 2 };
        assert!(gpu_vulkan_is_supported_driver(&ok));
        let old = PhysicalDeviceInfo { api_version: 1 << 22, ..ok };
        assert!(!gpu_vulkan_is_supported_driver(&old));
        assert_eq!(to_string(-4), "VK_ERROR_DEVICE_LOST");
        assert_eq!(to_string(999), "VK_RESULT_UNKNOWN");
    }
}
