//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/common.h`.
//!
//! Shared declarations for the KTX bridge: the `API` export macro
//! (an `extern "C"` function, `__declspec(dllexport)` + `__cdecl`
//! under MSVC) and the four `VkFormat` values the bridge uses,
//! defined locally so the Vulkan headers are not a dependency.
//! The bridge exists so the glTF-Blender-IO Python script can load
//! it with ctypes to read/write KHR_texture_basisu KTX2 images.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/common.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// How a bridge function is exported, per the `API` macro: always
/// `extern "C"`; under MSVC additionally `__declspec(dllexport)`
/// with the `__cdecl` calling convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiExport {
    /// Non-MSVC: plain `extern "C"`.
    ExternC,
    /// MSVC: `extern "C" __declspec(dllexport) __cdecl`.
    ExternCDllExportCdecl,
}

/// The export form for a compiler: MSVC gets the dllexport/cdecl
/// form, everything else plain `extern "C"`.
pub fn api_export(msvc: bool) -> ApiExport {
    if msvc {
        ApiExport::ExternCDllExportCdecl
    } else {
        ApiExport::ExternC
    }
}

/// `VK_FORMAT_R8G8B8_UNORM`: 3-channel 8-bit, linear. Used for
/// data textures (normal maps, roughness, ...) that must not be
/// gamma-encoded.
pub const VK_FORMAT_R8G8B8_UNORM: u32 = 23;

/// `VK_FORMAT_R8G8B8_SRGB`: 3-channel 8-bit, sRGB color.
pub const VK_FORMAT_R8G8B8_SRGB: u32 = 29;

/// `VK_FORMAT_R8G8B8A8_UNORM`: 4-channel 8-bit, linear. One of the
/// two formats a transcoded Basis texture may have on decode.
pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;

/// `VK_FORMAT_R8G8B8A8_SRGB`: 4-channel 8-bit, sRGB color.
pub const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

/// The four `VkFormat` values above as an enum, for code that
/// prefers matching over raw codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum VkFormat {
    R8G8B8Unorm = VK_FORMAT_R8G8B8_UNORM,
    R8G8B8Srgb = VK_FORMAT_R8G8B8_SRGB,
    R8G8B8A8Unorm = VK_FORMAT_R8G8B8A8_UNORM,
    R8G8B8A8Srgb = VK_FORMAT_R8G8B8A8_SRGB,
}

impl VkFormat {
    /// The Vulkan format code.
    pub fn code(self) -> u32 {
        self as u32
    }

    /// The format for a Vulkan code, if it is one of the four the
    /// bridge uses.
    pub fn from_code(code: u32) -> Option<VkFormat> {
        match code {
            VK_FORMAT_R8G8B8_UNORM => Some(VkFormat::R8G8B8Unorm),
            VK_FORMAT_R8G8B8_SRGB => Some(VkFormat::R8G8B8Srgb),
            VK_FORMAT_R8G8B8A8_UNORM => Some(VkFormat::R8G8B8A8Unorm),
            VK_FORMAT_R8G8B8A8_SRGB => Some(VkFormat::R8G8B8A8Srgb),
            _ => None,
        }
    }

    /// Channel count: 3 for the RGB formats, 4 for RGBA.
    pub fn channels(self) -> u32 {
        match self {
            VkFormat::R8G8B8Unorm | VkFormat::R8G8B8Srgb => 3,
            VkFormat::R8G8B8A8Unorm | VkFormat::R8G8B8A8Srgb => 4,
        }
    }

    /// Whether this is an sRGB (color) format rather than linear
    /// data.
    pub fn is_srgb(self) -> bool {
        matches!(self, VkFormat::R8G8B8Srgb | VkFormat::R8G8B8A8Srgb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_format_values() {
        assert_eq!(VK_FORMAT_R8G8B8_UNORM, 23);
        assert_eq!(VK_FORMAT_R8G8B8_SRGB, 29);
        assert_eq!(VK_FORMAT_R8G8B8A8_UNORM, 37);
        assert_eq!(VK_FORMAT_R8G8B8A8_SRGB, 43);
        assert_eq!(VkFormat::from_code(37), Some(VkFormat::R8G8B8A8Unorm));
        assert_eq!(VkFormat::from_code(44), None);
        assert_eq!(VkFormat::R8G8B8Srgb.channels(), 3);
        assert_eq!(VkFormat::R8G8B8A8Unorm.channels(), 4);
        assert!(VkFormat::R8G8B8A8Srgb.is_srgb());
        assert!(!VkFormat::R8G8B8A8Unorm.is_srgb());
    }

    #[test]
    fn api_export_per_compiler() {
        assert_eq!(api_export(true), ApiExport::ExternCDllExportCdecl);
        assert_eq!(api_export(false), ApiExport::ExternC);
    }
}
