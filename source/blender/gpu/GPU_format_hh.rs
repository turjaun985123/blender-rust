//! Rust port of upstream Blender file `source/blender/gpu/GPU_format.hh`.
//! Upstream commit: 7d892b4e. Data-format catalogue: every format with byte size, component count and per-backend names.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_format.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 265;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Every texel/attribute data format, in upstream catalogue order
/// (`Invalid` is 0, formats follow from 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DataFormat {
    #[default]
    Invalid = 0,
    SNORM_8 = 1,
    SNORM_8_8 = 2,
    SNORM_8_8_8 = 3,
    SNORM_8_8_8_8 = 4,
    SNORM_16 = 5,
    SNORM_16_16 = 6,
    SNORM_16_16_16 = 7,
    SNORM_16_16_16_16 = 8,
    UNORM_8 = 9,
    UNORM_8_8 = 10,
    UNORM_8_8_8 = 11,
    UNORM_8_8_8_8 = 12,
    UNORM_16 = 13,
    UNORM_16_16 = 14,
    UNORM_16_16_16 = 15,
    UNORM_16_16_16_16 = 16,
    SINT_8 = 17,
    SINT_8_8 = 18,
    SINT_8_8_8 = 19,
    SINT_8_8_8_8 = 20,
    SINT_16 = 21,
    SINT_16_16 = 22,
    SINT_16_16_16 = 23,
    SINT_16_16_16_16 = 24,
    SINT_32 = 25,
    SINT_32_32 = 26,
    SINT_32_32_32 = 27,
    SINT_32_32_32_32 = 28,
    UINT_8 = 29,
    UINT_8_8 = 30,
    UINT_8_8_8 = 31,
    UINT_8_8_8_8 = 32,
    UINT_16 = 33,
    UINT_16_16 = 34,
    UINT_16_16_16 = 35,
    UINT_16_16_16_16 = 36,
    UINT_32 = 37,
    UINT_32_32 = 38,
    UINT_32_32_32 = 39,
    UINT_32_32_32_32 = 40,
    SFLOAT_16 = 41,
    SFLOAT_16_16 = 42,
    SFLOAT_16_16_16 = 43,
    SFLOAT_16_16_16_16 = 44,
    SFLOAT_32 = 45,
    SFLOAT_32_32 = 46,
    SFLOAT_32_32_32 = 47,
    SFLOAT_32_32_32_32 = 48,
    SNORM_10_10_10_2 = 49,
    UNORM_10_10_10_2 = 50,
    UINT_10_10_10_2 = 51,
    UFLOAT_11_11_10 = 52,
    UFLOAT_9_9_9_EXP_5 = 53,
    UNORM_16_DEPTH = 54,
    UNORM_24_DEPTH = 55,
    UNORM_24_DEPTH_UINT_8 = 56,
    SFLOAT_32_DEPTH = 57,
    SFLOAT_32_DEPTH_UINT_8 = 58,
    SRGBA_8_8_8 = 59,
    SRGBA_8_8_8_8 = 60,
    SNORM_DXT1 = 61,
    SNORM_DXT3 = 62,
    SNORM_DXT5 = 63,
    SRGB_DXT1 = 64,
    SRGB_DXT3 = 65,
    SRGB_DXT5 = 66,
}

/// Static description of one format. Backend name fields are empty
/// where a backend has no direct equivalent. Compressed formats report
/// a rounded-up byte size, as upstream does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatInfo {
    pub format: DataFormat,
    pub bytes: i32,
    pub components: i32,
    pub vulkan: &'static str,
    pub metal: &'static str,
    pub gl: &'static str,
    pub glsl_image: &'static str,
}

pub const FORMAT_TABLE: &[FormatInfo] = &[
    FormatInfo { format: DataFormat::SNORM_8, bytes: 1, components: 1, vulkan: "R8_SNORM", metal: "R8Snorm", gl: "R8_SNORM", glsl_image: "r8_snorm" },
    FormatInfo { format: DataFormat::SNORM_8_8, bytes: 2, components: 2, vulkan: "R8G8_SNORM", metal: "RG8Snorm", gl: "RG8_SNORM", glsl_image: "rg8_snorm" },
    FormatInfo { format: DataFormat::SNORM_8_8_8, bytes: 3, components: 3, vulkan: "R8G8B8_SNORM", metal: "RGBA8Snorm", gl: "RGB8_SNORM", glsl_image: "rgb8_snorm" },
    FormatInfo { format: DataFormat::SNORM_8_8_8_8, bytes: 4, components: 4, vulkan: "R8G8B8A8_SNORM", metal: "RGBA8Snorm", gl: "RGBA8_SNORM", glsl_image: "rgba8_snorm" },
    FormatInfo { format: DataFormat::SNORM_16, bytes: 2, components: 1, vulkan: "R16_SNORM", metal: "R16Snorm", gl: "R16_SNORM", glsl_image: "r16_snorm" },
    FormatInfo { format: DataFormat::SNORM_16_16, bytes: 4, components: 2, vulkan: "R16G16_SNORM", metal: "RG16Snorm", gl: "RG16_SNORM", glsl_image: "rg16_snorm" },
    FormatInfo { format: DataFormat::SNORM_16_16_16, bytes: 6, components: 3, vulkan: "R16G16B16_SNORM", metal: "RGBA16Snorm", gl: "RGB16_SNORM", glsl_image: "rgb16_snorm" },
    FormatInfo { format: DataFormat::SNORM_16_16_16_16, bytes: 8, components: 4, vulkan: "R16G16B16A16_SNORM", metal: "RGBA16Snorm", gl: "RGBA16_SNORM", glsl_image: "rgba16_snorm" },
    FormatInfo { format: DataFormat::UNORM_8, bytes: 1, components: 1, vulkan: "R8_UNORM", metal: "R8Unorm", gl: "R8", glsl_image: "r8_unorm" },
    FormatInfo { format: DataFormat::UNORM_8_8, bytes: 2, components: 2, vulkan: "R8G8_UNORM", metal: "RG8Unorm", gl: "RG8", glsl_image: "rg8_unorm" },
    FormatInfo { format: DataFormat::UNORM_8_8_8, bytes: 3, components: 3, vulkan: "R8G8B8_UNORM", metal: "RGBA8Unorm", gl: "RGB8", glsl_image: "rgb8_unorm" },
    FormatInfo { format: DataFormat::UNORM_8_8_8_8, bytes: 4, components: 4, vulkan: "R8G8B8A8_UNORM", metal: "RGBA8Unorm", gl: "RGBA8", glsl_image: "rgba8_unorm" },
    FormatInfo { format: DataFormat::UNORM_16, bytes: 2, components: 1, vulkan: "R16_UNORM", metal: "R16Unorm", gl: "R16", glsl_image: "r16_unorm" },
    FormatInfo { format: DataFormat::UNORM_16_16, bytes: 4, components: 2, vulkan: "R16G16_UNORM", metal: "RG16Unorm", gl: "RG16", glsl_image: "rg16_unorm" },
    FormatInfo { format: DataFormat::UNORM_16_16_16, bytes: 6, components: 3, vulkan: "R16G16B16_UNORM", metal: "RGBA16Unorm", gl: "RGB16", glsl_image: "rgb16_unorm" },
    FormatInfo { format: DataFormat::UNORM_16_16_16_16, bytes: 8, components: 4, vulkan: "R16G16B16A16_UNORM", metal: "RGBA16Unorm", gl: "RGBA16", glsl_image: "rgba16_unorm" },
    FormatInfo { format: DataFormat::SINT_8, bytes: 1, components: 1, vulkan: "R8_SINT", metal: "R8Sint", gl: "R8I", glsl_image: "r8_sint" },
    FormatInfo { format: DataFormat::SINT_8_8, bytes: 2, components: 2, vulkan: "R8G8_SINT", metal: "RG8Sint", gl: "RG8I", glsl_image: "rg8_sint" },
    FormatInfo { format: DataFormat::SINT_8_8_8, bytes: 3, components: 3, vulkan: "R8G8B8_SINT", metal: "RGBA8Sint", gl: "RGB8I", glsl_image: "rgb8_sint" },
    FormatInfo { format: DataFormat::SINT_8_8_8_8, bytes: 4, components: 4, vulkan: "R8G8B8A8_SINT", metal: "RGBA8Sint", gl: "RGBA8I", glsl_image: "rgba8_sint" },
    FormatInfo { format: DataFormat::SINT_16, bytes: 2, components: 1, vulkan: "R16_SINT", metal: "R16Sint", gl: "R16I", glsl_image: "r16_sint" },
    FormatInfo { format: DataFormat::SINT_16_16, bytes: 4, components: 2, vulkan: "R16G16_SINT", metal: "RG16Sint", gl: "RG16I", glsl_image: "rg16_sint" },
    FormatInfo { format: DataFormat::SINT_16_16_16, bytes: 6, components: 3, vulkan: "R16G16B16_SINT", metal: "RGBA16Sint", gl: "RGB16I", glsl_image: "rgb16_sint" },
    FormatInfo { format: DataFormat::SINT_16_16_16_16, bytes: 8, components: 4, vulkan: "R16G16B16A16_SINT", metal: "RGBA16Sint", gl: "RGBA16I", glsl_image: "rgba16_sint" },
    FormatInfo { format: DataFormat::SINT_32, bytes: 4, components: 1, vulkan: "R32_SINT", metal: "R32Sint", gl: "R32I", glsl_image: "r32_sint" },
    FormatInfo { format: DataFormat::SINT_32_32, bytes: 8, components: 2, vulkan: "R32G32_SINT", metal: "RG32Sint", gl: "RG32I", glsl_image: "rg32_sint" },
    FormatInfo { format: DataFormat::SINT_32_32_32, bytes: 12, components: 3, vulkan: "R32G32B32_SINT", metal: "RGBA32Sint", gl: "RGB32I", glsl_image: "rgb32_sint" },
    FormatInfo { format: DataFormat::SINT_32_32_32_32, bytes: 16, components: 4, vulkan: "R32G32B32A32_SINT", metal: "RGBA32Sint", gl: "RGBA32I", glsl_image: "rgba32_sint" },
    FormatInfo { format: DataFormat::UINT_8, bytes: 1, components: 1, vulkan: "R8_UINT", metal: "R8Uint", gl: "R8UI", glsl_image: "r8_uint" },
    FormatInfo { format: DataFormat::UINT_8_8, bytes: 2, components: 2, vulkan: "R8G8_UINT", metal: "RG8Uint", gl: "RG8UI", glsl_image: "rg8_uint" },
    FormatInfo { format: DataFormat::UINT_8_8_8, bytes: 3, components: 3, vulkan: "R8G8B8_UINT", metal: "RGBA8Uint", gl: "RGB8UI", glsl_image: "rgb8_uint" },
    FormatInfo { format: DataFormat::UINT_8_8_8_8, bytes: 4, components: 4, vulkan: "R8G8B8A8_UINT", metal: "RGBA8Uint", gl: "RGBA8UI", glsl_image: "rgba8_uint" },
    FormatInfo { format: DataFormat::UINT_16, bytes: 2, components: 1, vulkan: "R16_UINT", metal: "R16Uint", gl: "R16UI", glsl_image: "r16_uint" },
    FormatInfo { format: DataFormat::UINT_16_16, bytes: 4, components: 2, vulkan: "R16G16_UINT", metal: "RG16Uint", gl: "RG16UI", glsl_image: "rg16_uint" },
    FormatInfo { format: DataFormat::UINT_16_16_16, bytes: 6, components: 3, vulkan: "R16G16B16_UINT", metal: "RGBA16Uint", gl: "RGB16UI", glsl_image: "rgb16_uint" },
    FormatInfo { format: DataFormat::UINT_16_16_16_16, bytes: 8, components: 4, vulkan: "R16G16B16A16_UINT", metal: "RGBA16Uint", gl: "RGBA16UI", glsl_image: "rgba16_uint" },
    FormatInfo { format: DataFormat::UINT_32, bytes: 4, components: 1, vulkan: "R32_UINT", metal: "R32Uint", gl: "R32UI", glsl_image: "r32_uint" },
    FormatInfo { format: DataFormat::UINT_32_32, bytes: 8, components: 2, vulkan: "R32G32_UINT", metal: "RG32Uint", gl: "RG32UI", glsl_image: "rg32_uint" },
    FormatInfo { format: DataFormat::UINT_32_32_32, bytes: 12, components: 3, vulkan: "R32G32B32_UINT", metal: "RGBA32Uint", gl: "RGB32UI", glsl_image: "rgb32_uint" },
    FormatInfo { format: DataFormat::UINT_32_32_32_32, bytes: 16, components: 4, vulkan: "R32G32B32A32_UINT", metal: "RGBA32Uint", gl: "RGBA32UI", glsl_image: "rgba32_uint" },
    FormatInfo { format: DataFormat::SFLOAT_16, bytes: 2, components: 1, vulkan: "R16_SFLOAT", metal: "R16Float", gl: "R16F", glsl_image: "r16_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_16_16, bytes: 4, components: 2, vulkan: "R16G16_SFLOAT", metal: "RG16Float", gl: "RG16F", glsl_image: "rg16_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_16_16_16, bytes: 6, components: 3, vulkan: "R16G16B16_SFLOAT", metal: "RGBA16Float", gl: "RGB16F", glsl_image: "rgb16_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_16_16_16_16, bytes: 8, components: 4, vulkan: "R16G16B16A16_SFLOAT", metal: "RGBA16Float", gl: "RGBA16F", glsl_image: "rgba16_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_32, bytes: 4, components: 1, vulkan: "R32_SFLOAT", metal: "R32Float", gl: "R32F", glsl_image: "r32_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_32_32, bytes: 8, components: 2, vulkan: "R32G32_SFLOAT", metal: "RG32Float", gl: "RG32F", glsl_image: "rg32_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_32_32_32, bytes: 12, components: 3, vulkan: "R32G32B32_SFLOAT", metal: "RGBA32Float", gl: "RGB32F", glsl_image: "rgb32_sfloat" },
    FormatInfo { format: DataFormat::SFLOAT_32_32_32_32, bytes: 16, components: 4, vulkan: "R32G32B32A32_SFLOAT", metal: "RGBA32Float", gl: "RGBA32F", glsl_image: "rgba32_sfloat" },
    FormatInfo { format: DataFormat::SNORM_10_10_10_2, bytes: 4, components: 4, vulkan: "A2B10G10R10_SNORM_PACK32", metal: "/* n/a */", gl: "/* n/a */", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::UNORM_10_10_10_2, bytes: 4, components: 4, vulkan: "A2B10G10R10_UNORM_PACK32", metal: "RGB10A2Unorm", gl: "RGB10_A2", glsl_image: "rgb10_a2_unorm" },
    FormatInfo { format: DataFormat::UINT_10_10_10_2, bytes: 4, components: 4, vulkan: "A2B10G10R10_UINT_PACK32", metal: "RGB10A2Uint", gl: "RGB10_A2UI", glsl_image: "rgb10_a2_uint" },
    FormatInfo { format: DataFormat::UFLOAT_11_11_10, bytes: 4, components: 3, vulkan: "B10G11R11_UFLOAT_PACK32", metal: "RG11B10Float", gl: "R11F_G11F_B10F", glsl_image: "r11_g11_b10_ufloat" },
    FormatInfo { format: DataFormat::UFLOAT_9_9_9_EXP_5, bytes: 4, components: 3, vulkan: "E5B9G9R9_UFLOAT_PACK32", metal: "RGB9E5Float", gl: "RGB9_E5", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::UNORM_16_DEPTH, bytes: 4, components: 1, vulkan: "D16_UNORM", metal: "Depth16Unorm", gl: "DEPTH_COMPONENT16", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::UNORM_24_DEPTH, bytes: 4, components: 1, vulkan: "X8_D24_UNORM_PACK32", metal: "Depth24Unorm_Stencil8", gl: "DEPTH_COMPONENT24", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::UNORM_24_DEPTH_UINT_8, bytes: 8, components: 1, vulkan: "D24_UNORM_S8_UINT", metal: "Depth24Unorm_Stencil8", gl: "DEPTH24_STENCIL8", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SFLOAT_32_DEPTH, bytes: 4, components: 1, vulkan: "D32_SFLOAT", metal: "Depth32Float", gl: "DEPTH_COMPONENT32F", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SFLOAT_32_DEPTH_UINT_8, bytes: 8, components: 1, vulkan: "D32_SFLOAT_S8_UINT", metal: "Depth32Float_Stencil8", gl: "DEPTH32F_STENCIL8", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SRGBA_8_8_8, bytes: 3, components: 3, vulkan: "R8G8B8_SRGB", metal: "RGBA8Unorm_sRGB", gl: "SRGB8", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SRGBA_8_8_8_8, bytes: 4, components: 4, vulkan: "R8G8B8A8_SRGB", metal: "RGBA8Unorm_sRGB", gl: "SRGB8_ALPHA8", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SNORM_DXT1, bytes: 1, components: 1, vulkan: "BC1_RGBA_UNORM_BLOCK", metal: "BC1_RGBA", gl: "COMPRESSED_RGBA_S3TC_DXT1_EXT", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SNORM_DXT3, bytes: 1, components: 1, vulkan: "BC2_UNORM_BLOCK", metal: "BC2_RGBA", gl: "COMPRESSED_RGBA_S3TC_DXT3_EXT", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SNORM_DXT5, bytes: 1, components: 1, vulkan: "BC3_UNORM_BLOCK", metal: "BC3_RGBA", gl: "COMPRESSED_RGBA_S3TC_DXT5_EXT", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SRGB_DXT1, bytes: 1, components: 1, vulkan: "BC1_RGBA_SRGB_BLOCK", metal: "BC1_RGBA_sRGB", gl: "COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SRGB_DXT3, bytes: 1, components: 1, vulkan: "BC2_SRGB_BLOCK", metal: "BC2_RGBA_sRGB", gl: "COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT", glsl_image: "/* n/a */" },
    FormatInfo { format: DataFormat::SRGB_DXT5, bytes: 1, components: 1, vulkan: "BC3_SRGB_BLOCK", metal: "BC3_RGBA_sRGB", gl: "COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT", glsl_image: "/* n/a */" },
];

impl DataFormat {
    pub fn info(self) -> Option<&'static FormatInfo> {
        FORMAT_TABLE.iter().find(|i| i.format == self)
    }
    /// Bytes per texel/element; -1 for `Invalid` (upstream asserts).
    pub fn byte_size(self) -> i32 { self.info().map(|i| i.bytes).unwrap_or(-1) }
    /// Components per texel/element; -1 for `Invalid`.
    pub fn component_len(self) -> i32 {
        self.info().map(|i| i.components).unwrap_or(-1)
    }
    pub fn is_valid(self) -> bool { self != Self::Invalid }
    pub fn from_index(index: u8) -> Option<Self> {
        if index == 0 { return Some(Self::Invalid); }
        FORMAT_TABLE.get(usize::from(index) - 1).map(|i| i.format)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid",
            _ => self.info().map(|i| i.vulkan).unwrap_or(""),
        }
    }
    pub fn is_depth(self) -> bool {
        matches!(self, Self::UNORM_16_DEPTH | Self::UNORM_24_DEPTH
            | Self::UNORM_24_DEPTH_UINT_8 | Self::SFLOAT_32_DEPTH
            | Self::SFLOAT_32_DEPTH_UINT_8)
    }
    pub fn has_stencil(self) -> bool {
        matches!(self, Self::UNORM_24_DEPTH_UINT_8 | Self::SFLOAT_32_DEPTH_UINT_8)
    }
    pub fn is_compressed(self) -> bool {
        matches!(self, Self::SNORM_DXT1 | Self::SNORM_DXT3 | Self::SNORM_DXT5
            | Self::SRGB_DXT1 | Self::SRGB_DXT3 | Self::SRGB_DXT5)
    }
    pub fn is_srgb(self) -> bool {
        matches!(self, Self::SRGBA_8_8_8 | Self::SRGBA_8_8_8_8
            | Self::SRGB_DXT1 | Self::SRGB_DXT3 | Self::SRGB_DXT5)
    }
    pub fn is_float(self) -> bool {
        self.info().map(|i| i.vulkan.contains("SFLOAT") || i.vulkan.contains("UFLOAT"))
            .unwrap_or(false)
    }
    pub fn is_integer(self) -> bool {
        self.info().map(|i| i.vulkan.contains("SINT") || i.vulkan.contains("UINT"))
            .unwrap_or(false) && !self.has_stencil()
    }
    pub fn is_normalized(self) -> bool {
        self.info().map(|i| i.vulkan.contains("SNORM") || i.vulkan.contains("UNORM"))
            .unwrap_or(false) && !self.is_depth()
    }
    /// Bytes for `count` elements, checked.
    pub fn bytes_for(self, count: usize) -> Option<usize> {
        usize::try_from(self.byte_size()).ok()?.checked_mul(count)
    }
}

/// Free-function mirrors of the upstream queries.
pub fn to_byte_size(format: DataFormat) -> i32 { format.byte_size() }
pub fn format_component_len(format: DataFormat) -> i32 { format.component_len() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_queries() {
        assert_eq!(DataFormat::Invalid.byte_size(), -1);
        assert_eq!(DataFormat::UNORM_8_8_8_8.byte_size(), 4);
        assert_eq!(DataFormat::SFLOAT_32_32_32.component_len(), 3);
        assert!(DataFormat::SFLOAT_32_DEPTH_UINT_8.has_stencil());
        assert!(DataFormat::SRGB_DXT5.is_compressed());
        assert_eq!(DataFormat::from_index(1), Some(DataFormat::SNORM_8));
        for info in FORMAT_TABLE {
            assert!(info.bytes > 0 && info.components > 0);
        }
    }
}
