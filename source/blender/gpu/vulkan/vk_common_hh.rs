//! Shared Vulkan conversion declarations: formats, image/view types,
//! sub-image ranges, tracked handles and object-type mapping. Conversion
//! tables are implemented here over local enums so the file stands alone.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_common.hh";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written-partial: Volk/VMA headers replaced by local handle/enum stand-ins; conversion declarations implemented in-file";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VkFormat {
    R8Snorm,
    R8g8Snorm,
    R8g8b8Snorm,
    R8g8b8a8Snorm,
    R16Snorm,
    R16g16Snorm,
    R16g16b16Snorm,
    R16g16b16a16Snorm,
    R8Unorm,
    R8g8Unorm,
    R8g8b8Unorm,
    R8g8b8a8Unorm,
    R16Unorm,
    R16g16Unorm,
    R16g16b16Unorm,
    R16g16b16a16Unorm,
    R8Sint,
    R8g8Sint,
    R8g8b8Sint,
    R8g8b8a8Sint,
    R16Sint,
    R16g16Sint,
    R16g16b16Sint,
    R16g16b16a16Sint,
    R32Sint,
    R32g32Sint,
    R32g32b32Sint,
    R32g32b32a32Sint,
    R8Uint,
    R8g8Uint,
    R8g8b8Uint,
    R8g8b8a8Uint,
    R16Uint,
    R16g16Uint,
    R16g16b16Uint,
    R16g16b16a16Uint,
    R32Uint,
    R32g32Uint,
    R32g32b32Uint,
    R32g32b32a32Uint,
    R16Sfloat,
    R16g16Sfloat,
    R16g16b16Sfloat,
    R16g16b16a16Sfloat,
    R32Sfloat,
    R32g32Sfloat,
    R32g32b32Sfloat,
    R32g32b32a32Sfloat,
    A2b10g10r10UnormPack32,
    A2b10g10r10UintPack32,
    B10g11r11UfloatPack32,
    E5b9g9r9UfloatPack32,
    D16Unorm,
    D32Sfloat,
    D32SfloatS8Uint,
    R8g8b8Srgb,
    R8g8b8a8Srgb,
    Bc1RgbaUnormBlock,
    Bc2UnormBlock,
    Bc3UnormBlock,
    Bc1RgbaSrgbBlock,
    Bc2SrgbBlock,
    Bc3SrgbBlock,
    Undefined,
    B8g8r8a8Unorm,
    A2b10g10r10SnormPack32,
    A2b10g10r10SintPack32,
}
impl VkFormat {
    pub fn name(self) -> &'static str {
        match self {
            Self::R8Snorm => "VK_FORMAT_R8_SNORM",
            Self::R8g8Snorm => "VK_FORMAT_R8G8_SNORM",
            Self::R8g8b8Snorm => "VK_FORMAT_R8G8B8_SNORM",
            Self::R8g8b8a8Snorm => "VK_FORMAT_R8G8B8A8_SNORM",
            Self::R16Snorm => "VK_FORMAT_R16_SNORM",
            Self::R16g16Snorm => "VK_FORMAT_R16G16_SNORM",
            Self::R16g16b16Snorm => "VK_FORMAT_R16G16B16_SNORM",
            Self::R16g16b16a16Snorm => "VK_FORMAT_R16G16B16A16_SNORM",
            Self::R8Unorm => "VK_FORMAT_R8_UNORM",
            Self::R8g8Unorm => "VK_FORMAT_R8G8_UNORM",
            Self::R8g8b8Unorm => "VK_FORMAT_R8G8B8_UNORM",
            Self::R8g8b8a8Unorm => "VK_FORMAT_R8G8B8A8_UNORM",
            Self::R16Unorm => "VK_FORMAT_R16_UNORM",
            Self::R16g16Unorm => "VK_FORMAT_R16G16_UNORM",
            Self::R16g16b16Unorm => "VK_FORMAT_R16G16B16_UNORM",
            Self::R16g16b16a16Unorm => "VK_FORMAT_R16G16B16A16_UNORM",
            Self::R8Sint => "VK_FORMAT_R8_SINT",
            Self::R8g8Sint => "VK_FORMAT_R8G8_SINT",
            Self::R8g8b8Sint => "VK_FORMAT_R8G8B8_SINT",
            Self::R8g8b8a8Sint => "VK_FORMAT_R8G8B8A8_SINT",
            Self::R16Sint => "VK_FORMAT_R16_SINT",
            Self::R16g16Sint => "VK_FORMAT_R16G16_SINT",
            Self::R16g16b16Sint => "VK_FORMAT_R16G16B16_SINT",
            Self::R16g16b16a16Sint => "VK_FORMAT_R16G16B16A16_SINT",
            Self::R32Sint => "VK_FORMAT_R32_SINT",
            Self::R32g32Sint => "VK_FORMAT_R32G32_SINT",
            Self::R32g32b32Sint => "VK_FORMAT_R32G32B32_SINT",
            Self::R32g32b32a32Sint => "VK_FORMAT_R32G32B32A32_SINT",
            Self::R8Uint => "VK_FORMAT_R8_UINT",
            Self::R8g8Uint => "VK_FORMAT_R8G8_UINT",
            Self::R8g8b8Uint => "VK_FORMAT_R8G8B8_UINT",
            Self::R8g8b8a8Uint => "VK_FORMAT_R8G8B8A8_UINT",
            Self::R16Uint => "VK_FORMAT_R16_UINT",
            Self::R16g16Uint => "VK_FORMAT_R16G16_UINT",
            Self::R16g16b16Uint => "VK_FORMAT_R16G16B16_UINT",
            Self::R16g16b16a16Uint => "VK_FORMAT_R16G16B16A16_UINT",
            Self::R32Uint => "VK_FORMAT_R32_UINT",
            Self::R32g32Uint => "VK_FORMAT_R32G32_UINT",
            Self::R32g32b32Uint => "VK_FORMAT_R32G32B32_UINT",
            Self::R32g32b32a32Uint => "VK_FORMAT_R32G32B32A32_UINT",
            Self::R16Sfloat => "VK_FORMAT_R16_SFLOAT",
            Self::R16g16Sfloat => "VK_FORMAT_R16G16_SFLOAT",
            Self::R16g16b16Sfloat => "VK_FORMAT_R16G16B16_SFLOAT",
            Self::R16g16b16a16Sfloat => "VK_FORMAT_R16G16B16A16_SFLOAT",
            Self::R32Sfloat => "VK_FORMAT_R32_SFLOAT",
            Self::R32g32Sfloat => "VK_FORMAT_R32G32_SFLOAT",
            Self::R32g32b32Sfloat => "VK_FORMAT_R32G32B32_SFLOAT",
            Self::R32g32b32a32Sfloat => "VK_FORMAT_R32G32B32A32_SFLOAT",
            Self::A2b10g10r10UnormPack32 => "VK_FORMAT_A2B10G10R10_UNORM_PACK32",
            Self::A2b10g10r10UintPack32 => "VK_FORMAT_A2B10G10R10_UINT_PACK32",
            Self::B10g11r11UfloatPack32 => "VK_FORMAT_B10G11R11_UFLOAT_PACK32",
            Self::E5b9g9r9UfloatPack32 => "VK_FORMAT_E5B9G9R9_UFLOAT_PACK32",
            Self::D16Unorm => "VK_FORMAT_D16_UNORM",
            Self::D32Sfloat => "VK_FORMAT_D32_SFLOAT",
            Self::D32SfloatS8Uint => "VK_FORMAT_D32_SFLOAT_S8_UINT",
            Self::R8g8b8Srgb => "VK_FORMAT_R8G8B8_SRGB",
            Self::R8g8b8a8Srgb => "VK_FORMAT_R8G8B8A8_SRGB",
            Self::Bc1RgbaUnormBlock => "VK_FORMAT_BC1_RGBA_UNORM_BLOCK",
            Self::Bc2UnormBlock => "VK_FORMAT_BC2_UNORM_BLOCK",
            Self::Bc3UnormBlock => "VK_FORMAT_BC3_UNORM_BLOCK",
            Self::Bc1RgbaSrgbBlock => "VK_FORMAT_BC1_RGBA_SRGB_BLOCK",
            Self::Bc2SrgbBlock => "VK_FORMAT_BC2_SRGB_BLOCK",
            Self::Bc3SrgbBlock => "VK_FORMAT_BC3_SRGB_BLOCK",
            Self::Undefined => "VK_FORMAT_UNDEFINED",
            Self::B8g8r8a8Unorm => "VK_FORMAT_B8G8R8A8_UNORM",
            Self::A2b10g10r10SnormPack32 => "VK_FORMAT_A2B10G10R10_SNORM_PACK32",
            Self::A2b10g10r10SintPack32 => "VK_FORMAT_A2B10G10R10_SINT_PACK32",
        }
    }
}

/// Blender texture formats (invalid is the zero value upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    Invalid,
    Snorm_8,
    Snorm_8_8,
    Snorm_8_8_8,
    Snorm_8_8_8_8,
    Snorm_16,
    Snorm_16_16,
    Snorm_16_16_16,
    Snorm_16_16_16_16,
    Unorm_8,
    Unorm_8_8,
    Unorm_8_8_8,
    Unorm_8_8_8_8,
    Unorm_16,
    Unorm_16_16,
    Unorm_16_16_16,
    Unorm_16_16_16_16,
    Sint_8,
    Sint_8_8,
    Sint_8_8_8,
    Sint_8_8_8_8,
    Sint_16,
    Sint_16_16,
    Sint_16_16_16,
    Sint_16_16_16_16,
    Sint_32,
    Sint_32_32,
    Sint_32_32_32,
    Sint_32_32_32_32,
    Uint_8,
    Uint_8_8,
    Uint_8_8_8,
    Uint_8_8_8_8,
    Uint_16,
    Uint_16_16,
    Uint_16_16_16,
    Uint_16_16_16_16,
    Uint_32,
    Uint_32_32,
    Uint_32_32_32,
    Uint_32_32_32_32,
    Sfloat_16,
    Sfloat_16_16,
    Sfloat_16_16_16,
    Sfloat_16_16_16_16,
    Sfloat_32,
    Sfloat_32_32,
    Sfloat_32_32_32,
    Sfloat_32_32_32_32,
    Unorm_10_10_10_2,
    Uint_10_10_10_2,
    Ufloat_11_11_10,
    Ufloat_9_9_9Exp_5,
    Unorm_16Depth,
    Sfloat_32Depth,
    Sfloat_32DepthUint_8,
    Srgba_8_8_8,
    Srgba_8_8_8_8,
    Snorm_DXT1,
    Snorm_DXT3,
    Snorm_DXT5,
    Srgb_DXT1,
    Srgb_DXT3,
    Srgb_DXT5,
}
impl TextureFormat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid",
            Self::Snorm_8 => "SNORM_8",
            Self::Snorm_8_8 => "SNORM_8_8",
            Self::Snorm_8_8_8 => "SNORM_8_8_8",
            Self::Snorm_8_8_8_8 => "SNORM_8_8_8_8",
            Self::Snorm_16 => "SNORM_16",
            Self::Snorm_16_16 => "SNORM_16_16",
            Self::Snorm_16_16_16 => "SNORM_16_16_16",
            Self::Snorm_16_16_16_16 => "SNORM_16_16_16_16",
            Self::Unorm_8 => "UNORM_8",
            Self::Unorm_8_8 => "UNORM_8_8",
            Self::Unorm_8_8_8 => "UNORM_8_8_8",
            Self::Unorm_8_8_8_8 => "UNORM_8_8_8_8",
            Self::Unorm_16 => "UNORM_16",
            Self::Unorm_16_16 => "UNORM_16_16",
            Self::Unorm_16_16_16 => "UNORM_16_16_16",
            Self::Unorm_16_16_16_16 => "UNORM_16_16_16_16",
            Self::Sint_8 => "SINT_8",
            Self::Sint_8_8 => "SINT_8_8",
            Self::Sint_8_8_8 => "SINT_8_8_8",
            Self::Sint_8_8_8_8 => "SINT_8_8_8_8",
            Self::Sint_16 => "SINT_16",
            Self::Sint_16_16 => "SINT_16_16",
            Self::Sint_16_16_16 => "SINT_16_16_16",
            Self::Sint_16_16_16_16 => "SINT_16_16_16_16",
            Self::Sint_32 => "SINT_32",
            Self::Sint_32_32 => "SINT_32_32",
            Self::Sint_32_32_32 => "SINT_32_32_32",
            Self::Sint_32_32_32_32 => "SINT_32_32_32_32",
            Self::Uint_8 => "UINT_8",
            Self::Uint_8_8 => "UINT_8_8",
            Self::Uint_8_8_8 => "UINT_8_8_8",
            Self::Uint_8_8_8_8 => "UINT_8_8_8_8",
            Self::Uint_16 => "UINT_16",
            Self::Uint_16_16 => "UINT_16_16",
            Self::Uint_16_16_16 => "UINT_16_16_16",
            Self::Uint_16_16_16_16 => "UINT_16_16_16_16",
            Self::Uint_32 => "UINT_32",
            Self::Uint_32_32 => "UINT_32_32",
            Self::Uint_32_32_32 => "UINT_32_32_32",
            Self::Uint_32_32_32_32 => "UINT_32_32_32_32",
            Self::Sfloat_16 => "SFLOAT_16",
            Self::Sfloat_16_16 => "SFLOAT_16_16",
            Self::Sfloat_16_16_16 => "SFLOAT_16_16_16",
            Self::Sfloat_16_16_16_16 => "SFLOAT_16_16_16_16",
            Self::Sfloat_32 => "SFLOAT_32",
            Self::Sfloat_32_32 => "SFLOAT_32_32",
            Self::Sfloat_32_32_32 => "SFLOAT_32_32_32",
            Self::Sfloat_32_32_32_32 => "SFLOAT_32_32_32_32",
            Self::Unorm_10_10_10_2 => "UNORM_10_10_10_2",
            Self::Uint_10_10_10_2 => "UINT_10_10_10_2",
            Self::Ufloat_11_11_10 => "UFLOAT_11_11_10",
            Self::Ufloat_9_9_9Exp_5 => "UFLOAT_9_9_9_EXP_5",
            Self::Unorm_16Depth => "UNORM_16_DEPTH",
            Self::Sfloat_32Depth => "SFLOAT_32_DEPTH",
            Self::Sfloat_32DepthUint_8 => "SFLOAT_32_DEPTH_UINT_8",
            Self::Srgba_8_8_8 => "SRGBA_8_8_8",
            Self::Srgba_8_8_8_8 => "SRGBA_8_8_8_8",
            Self::Snorm_DXT1 => "SNORM_DXT1",
            Self::Snorm_DXT3 => "SNORM_DXT3",
            Self::Snorm_DXT5 => "SNORM_DXT5",
            Self::Srgb_DXT1 => "SRGB_DXT1",
            Self::Srgb_DXT3 => "SRGB_DXT3",
            Self::Srgb_DXT5 => "SRGB_DXT5",
        }
    }
}

/// Frame-buffer-attachable subset; values match TextureFormat upstream.
pub type TextureTargetFormat = TextureFormat;
pub fn to_texture_format(format: TextureTargetFormat) -> TextureFormat { format }

pub type VkImageAspectFlags = u32;
pub const VK_IMAGE_ASPECT_COLOR_BIT: u32 = 0x1;
pub const VK_IMAGE_ASPECT_DEPTH_BIT: u32 = 0x2;
pub const VK_IMAGE_ASPECT_STENCIL_BIT: u32 = 0x4;
pub const GPU_COLOR_BIT: u32 = 1 << 0;
pub const GPU_DEPTH_BIT: u32 = 1 << 1;
pub const GPU_STENCIL_BIT: u32 = 1 << 2;
pub type GpuFrameBufferBits = u32;

pub fn to_vk_image_aspect_flag_bits(format: TextureFormat) -> VkImageAspectFlags {
    match format {
        TextureFormat::Sfloat_32Depth | TextureFormat::Unorm_16Depth => VK_IMAGE_ASPECT_DEPTH_BIT,
        TextureFormat::Sfloat_32DepthUint_8 => VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT,
        TextureFormat::Invalid => {
            debug_assert!(false, "invalid texture format");
            0
        }
        _ => VK_IMAGE_ASPECT_COLOR_BIT,
    }
}

pub fn to_vk_image_aspect_flag_bits_for_buffers(buffers: GpuFrameBufferBits) -> VkImageAspectFlags {
    let mut result = 0;
    if buffers & GPU_COLOR_BIT != 0 { result |= VK_IMAGE_ASPECT_COLOR_BIT; }
    if buffers & GPU_DEPTH_BIT != 0 { result |= VK_IMAGE_ASPECT_DEPTH_BIT; }
    if buffers & GPU_STENCIL_BIT != 0 { result |= VK_IMAGE_ASPECT_STENCIL_BIT; }
    result
}

pub fn to_gpu_format(format: VkFormat) -> TextureFormat {
    match format {
        VkFormat::R8g8b8a8Unorm | VkFormat::B8g8r8a8Unorm => TextureFormat::Unorm_8_8_8_8,
        VkFormat::R16g16b16a16Sfloat => TextureFormat::Sfloat_16_16_16_16,
        _ => {
            debug_assert!(false, "no GPU format for {}", format.name());
            TextureFormat::Sfloat_32_32_32_32
        }
    }
}

/// Name of the attachable format for a Vulkan format, "UNDEFINED" for the
/// undefined format and "Invalid" for anything not attachable.
pub fn to_gpu_format_string(format: VkFormat) -> &'static str {
    if format == VkFormat::Undefined {
        return "UNDEFINED";
    }
    match format {
        VkFormat::R8Unorm => Some("UNORM_8"),
        VkFormat::R8g8Unorm => Some("UNORM_8_8"),
        VkFormat::R8g8b8a8Unorm => Some("UNORM_8_8_8_8"),
        VkFormat::R16Unorm => Some("UNORM_16"),
        VkFormat::R16g16Unorm => Some("UNORM_16_16"),
        VkFormat::R16g16b16a16Unorm => Some("UNORM_16_16_16_16"),
        VkFormat::R8Sint => Some("SINT_8"),
        VkFormat::R8g8Sint => Some("SINT_8_8"),
        VkFormat::R8g8b8a8Sint => Some("SINT_8_8_8_8"),
        VkFormat::R16Sint => Some("SINT_16"),
        VkFormat::R16g16Sint => Some("SINT_16_16"),
        VkFormat::R16g16b16a16Sint => Some("SINT_16_16_16_16"),
        VkFormat::R32Sint => Some("SINT_32"),
        VkFormat::R32g32Sint => Some("SINT_32_32"),
        VkFormat::R32g32b32a32Sint => Some("SINT_32_32_32_32"),
        VkFormat::R8Uint => Some("UINT_8"),
        VkFormat::R8g8Uint => Some("UINT_8_8"),
        VkFormat::R8g8b8a8Uint => Some("UINT_8_8_8_8"),
        VkFormat::R16Uint => Some("UINT_16"),
        VkFormat::R16g16Uint => Some("UINT_16_16"),
        VkFormat::R16g16b16a16Uint => Some("UINT_16_16_16_16"),
        VkFormat::R32Uint => Some("UINT_32"),
        VkFormat::R32g32Uint => Some("UINT_32_32"),
        VkFormat::R32g32b32a32Uint => Some("UINT_32_32_32_32"),
        VkFormat::R16Sfloat => Some("SFLOAT_16"),
        VkFormat::R16g16Sfloat => Some("SFLOAT_16_16"),
        VkFormat::R16g16b16a16Sfloat => Some("SFLOAT_16_16_16_16"),
        VkFormat::R32Sfloat => Some("SFLOAT_32"),
        VkFormat::R32g32Sfloat => Some("SFLOAT_32_32"),
        VkFormat::R32g32b32a32Sfloat => Some("SFLOAT_32_32_32_32"),
        VkFormat::A2b10g10r10UnormPack32 => Some("UNORM_10_10_10_2"),
        VkFormat::A2b10g10r10UintPack32 => Some("UINT_10_10_10_2"),
        VkFormat::B10g11r11UfloatPack32 => Some("UFLOAT_11_11_10"),
        VkFormat::D16Unorm => Some("UNORM_16_DEPTH"),
        VkFormat::D32Sfloat => Some("SFLOAT_32_DEPTH"),
        VkFormat::D32SfloatS8Uint => Some("SFLOAT_32_DEPTH_UINT_8"),
        VkFormat::R8g8b8a8Srgb => Some("SRGBA_8_8_8_8"),
        _ => "Invalid",
    }
}

pub fn to_vk_format(format: TextureFormat) -> VkFormat {
    match format {
        TextureFormat::Snorm_8 => VkFormat::R8Snorm,
        TextureFormat::Snorm_8_8 => VkFormat::R8g8Snorm,
        TextureFormat::Snorm_8_8_8 => VkFormat::R8g8b8Snorm,
        TextureFormat::Snorm_8_8_8_8 => VkFormat::R8g8b8a8Snorm,
        TextureFormat::Snorm_16 => VkFormat::R16Snorm,
        TextureFormat::Snorm_16_16 => VkFormat::R16g16Snorm,
        TextureFormat::Snorm_16_16_16 => VkFormat::R16g16b16Snorm,
        TextureFormat::Snorm_16_16_16_16 => VkFormat::R16g16b16a16Snorm,
        TextureFormat::Unorm_8 => VkFormat::R8Unorm,
        TextureFormat::Unorm_8_8 => VkFormat::R8g8Unorm,
        TextureFormat::Unorm_8_8_8 => VkFormat::R8g8b8Unorm,
        TextureFormat::Unorm_8_8_8_8 => VkFormat::R8g8b8a8Unorm,
        TextureFormat::Unorm_16 => VkFormat::R16Unorm,
        TextureFormat::Unorm_16_16 => VkFormat::R16g16Unorm,
        TextureFormat::Unorm_16_16_16 => VkFormat::R16g16b16Unorm,
        TextureFormat::Unorm_16_16_16_16 => VkFormat::R16g16b16a16Unorm,
        TextureFormat::Sint_8 => VkFormat::R8Sint,
        TextureFormat::Sint_8_8 => VkFormat::R8g8Sint,
        TextureFormat::Sint_8_8_8 => VkFormat::R8g8b8Sint,
        TextureFormat::Sint_8_8_8_8 => VkFormat::R8g8b8a8Sint,
        TextureFormat::Sint_16 => VkFormat::R16Sint,
        TextureFormat::Sint_16_16 => VkFormat::R16g16Sint,
        TextureFormat::Sint_16_16_16 => VkFormat::R16g16b16Sint,
        TextureFormat::Sint_16_16_16_16 => VkFormat::R16g16b16a16Sint,
        TextureFormat::Sint_32 => VkFormat::R32Sint,
        TextureFormat::Sint_32_32 => VkFormat::R32g32Sint,
        TextureFormat::Sint_32_32_32 => VkFormat::R32g32b32Sint,
        TextureFormat::Sint_32_32_32_32 => VkFormat::R32g32b32a32Sint,
        TextureFormat::Uint_8 => VkFormat::R8Uint,
        TextureFormat::Uint_8_8 => VkFormat::R8g8Uint,
        TextureFormat::Uint_8_8_8 => VkFormat::R8g8b8Uint,
        TextureFormat::Uint_8_8_8_8 => VkFormat::R8g8b8a8Uint,
        TextureFormat::Uint_16 => VkFormat::R16Uint,
        TextureFormat::Uint_16_16 => VkFormat::R16g16Uint,
        TextureFormat::Uint_16_16_16 => VkFormat::R16g16b16Uint,
        TextureFormat::Uint_16_16_16_16 => VkFormat::R16g16b16a16Uint,
        TextureFormat::Uint_32 => VkFormat::R32Uint,
        TextureFormat::Uint_32_32 => VkFormat::R32g32Uint,
        TextureFormat::Uint_32_32_32 => VkFormat::R32g32b32Uint,
        TextureFormat::Uint_32_32_32_32 => VkFormat::R32g32b32a32Uint,
        TextureFormat::Sfloat_16 => VkFormat::R16Sfloat,
        TextureFormat::Sfloat_16_16 => VkFormat::R16g16Sfloat,
        TextureFormat::Sfloat_16_16_16 => VkFormat::R16g16b16Sfloat,
        TextureFormat::Sfloat_16_16_16_16 => VkFormat::R16g16b16a16Sfloat,
        TextureFormat::Sfloat_32 => VkFormat::R32Sfloat,
        TextureFormat::Sfloat_32_32 => VkFormat::R32g32Sfloat,
        TextureFormat::Sfloat_32_32_32 => VkFormat::R32g32b32Sfloat,
        TextureFormat::Sfloat_32_32_32_32 => VkFormat::R32g32b32a32Sfloat,
        TextureFormat::Unorm_10_10_10_2 => VkFormat::A2b10g10r10UnormPack32,
        TextureFormat::Uint_10_10_10_2 => VkFormat::A2b10g10r10UintPack32,
        TextureFormat::Ufloat_11_11_10 => VkFormat::B10g11r11UfloatPack32,
        TextureFormat::Ufloat_9_9_9Exp_5 => VkFormat::E5b9g9r9UfloatPack32,
        TextureFormat::Unorm_16Depth => VkFormat::D16Unorm,
        TextureFormat::Sfloat_32Depth => VkFormat::D32Sfloat,
        TextureFormat::Sfloat_32DepthUint_8 => VkFormat::D32SfloatS8Uint,
        TextureFormat::Srgba_8_8_8 => VkFormat::R8g8b8Srgb,
        TextureFormat::Srgba_8_8_8_8 => VkFormat::R8g8b8a8Srgb,
        TextureFormat::Snorm_DXT1 => VkFormat::Bc1RgbaUnormBlock,
        TextureFormat::Snorm_DXT3 => VkFormat::Bc2UnormBlock,
        TextureFormat::Snorm_DXT5 => VkFormat::Bc3UnormBlock,
        TextureFormat::Srgb_DXT1 => VkFormat::Bc1RgbaSrgbBlock,
        TextureFormat::Srgb_DXT3 => VkFormat::Bc2SrgbBlock,
        TextureFormat::Srgb_DXT5 => VkFormat::Bc3SrgbBlock,
        TextureFormat::Invalid => VkFormat::Undefined,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuVertCompType { I8, U8, I16, U16, I32, U32, F32, I10 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuVertFetchMode { Float, Int, IntToFloatUnit }

fn to_vk_format_norm(comp: GpuVertCompType, size: u32) -> VkFormat {
    use GpuVertCompType::*;
    match (comp, size) {
        (I8, 1) => VkFormat::R8Snorm,
        (I8, 2) => VkFormat::R8g8Snorm,
        (I8, 3) => VkFormat::R8g8b8Snorm,
        (I8, 4) | (I8, 16) => VkFormat::R8g8b8a8Snorm,
        (U8, 1) => VkFormat::R8Unorm,
        (U8, 2) => VkFormat::R8g8Unorm,
        (U8, 3) => VkFormat::R8g8b8Unorm,
        (U8, 4) | (U8, 16) => VkFormat::R8g8b8a8Unorm,
        (I16, 2) => VkFormat::R16Snorm,
        (I16, 4) => VkFormat::R16g16Snorm,
        (I16, 6) => VkFormat::R16g16b16Snorm,
        (I16, 8) => VkFormat::R16g16b16a16Snorm,
        (U16, 2) => VkFormat::R16Unorm,
        (U16, 4) => VkFormat::R16g16Unorm,
        (U16, 6) => VkFormat::R16g16b16Unorm,
        (U16, 8) => VkFormat::R16g16b16a16Unorm,
        (I10, 4) => VkFormat::A2b10g10r10SnormPack32,
        (I8, _) => VkFormat::R8Snorm,
        (U8, _) => VkFormat::R8Unorm,
        (I16, _) => VkFormat::R16Snorm,
        (U16, _) => VkFormat::R16Unorm,
        _ => {
            debug_assert!(false, "norm format for {comp:?}/{size}");
            VkFormat::R32Sfloat
        }
    }
}

fn to_vk_format_float(comp: GpuVertCompType, size: u32) -> VkFormat {
    match (comp, size) {
        (GpuVertCompType::F32, 4) => VkFormat::R32Sfloat,
        (GpuVertCompType::F32, 8) => VkFormat::R32g32Sfloat,
        (GpuVertCompType::F32, 12) => VkFormat::R32g32b32Sfloat,
        (GpuVertCompType::F32, 16) | (GpuVertCompType::F32, 64) => VkFormat::R32g32b32a32Sfloat,
        _ => {
            debug_assert!(false, "float format for {comp:?}/{size}");
            VkFormat::R32Sfloat
        }
    }
}

fn to_vk_format_int(comp: GpuVertCompType, size: u32) -> VkFormat {
    use GpuVertCompType::*;
    match (comp, size) {
        (I8, 1) => VkFormat::R8Sint,
        (I8, 2) => VkFormat::R8g8Sint,
        (I8, 3) => VkFormat::R8g8b8Sint,
        (I8, 4) => VkFormat::R8g8b8a8Sint,
        (U8, 1) => VkFormat::R8Uint,
        (U8, 2) => VkFormat::R8g8Uint,
        (U8, 3) => VkFormat::R8g8b8Uint,
        (U8, 4) => VkFormat::R8g8b8a8Uint,
        (I16, 2) => VkFormat::R16Sint,
        (I16, 4) => VkFormat::R16g16Sint,
        (I16, 6) => VkFormat::R16g16b16Sint,
        (I16, 8) => VkFormat::R16g16b16a16Sint,
        (U16, 2) => VkFormat::R16Uint,
        (U16, 4) => VkFormat::R16g16Uint,
        (U16, 6) => VkFormat::R16g16b16Uint,
        (U16, 8) => VkFormat::R16g16b16a16Uint,
        (I32, 4) | (F32, 4) => VkFormat::R32Sint,
        (I32, 8) | (F32, 8) => VkFormat::R32g32Sint,
        (I32, 12) | (F32, 12) => VkFormat::R32g32b32Sint,
        (I32, 16) | (F32, 16) => VkFormat::R32g32b32a32Sint,
        (U32, 4) => VkFormat::R32Uint,
        (U32, 8) => VkFormat::R32g32Uint,
        (U32, 12) => VkFormat::R32g32b32Uint,
        (U32, 16) => VkFormat::R32g32b32a32Uint,
        (I10, 4) => VkFormat::A2b10g10r10SintPack32,
        (I8, _) => VkFormat::R8Sint,
        (U8, _) => VkFormat::R8Uint,
        (I16, _) => VkFormat::R16Sint,
        (U16, _) => VkFormat::R16Uint,
        (I32, _) | (F32, _) => VkFormat::R32Sint,
        (U32, _) => VkFormat::R32Uint,
        _ => {
            debug_assert!(false, "int format for {comp:?}/{size}");
            VkFormat::R32Sfloat
        }
    }
}

/// Vertex attribute format from component type, byte size and fetch mode.
pub fn to_vk_format_for_vertex(
    comp: GpuVertCompType,
    size: u32,
    fetch_mode: GpuVertFetchMode,
) -> VkFormat {
    match fetch_mode {
        GpuVertFetchMode::Float => to_vk_format_float(comp, size),
        GpuVertFetchMode::Int => to_vk_format_int(comp, size),
        GpuVertFetchMode::IntToFloatUnit => to_vk_format_norm(comp, size),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderType {
    Float, Float2, Float3, Float4,
    Uint, Uint2, Uint3, Uint4,
    Int, Int2, Int3, Int4,
    Float3x3, Float4x4, Bool, Float3_10_10_10_2,
    Uchar, Uchar2, Uchar3, Uchar4,
    Char, Char2, Char3, Char4,
    Short, Short2, Short3, Short4,
    Ushort, Ushort2, Ushort3, Ushort4,
}

pub fn to_vk_format_for_shader_type(shader_type: ShaderType) -> VkFormat {
    use ShaderType::*;
    match shader_type {
        Float => VkFormat::R32Sfloat,
        Float2 => VkFormat::R32g32Sfloat,
        Float3 => VkFormat::R32g32b32Sfloat,
        Float4 | Float4x4 => VkFormat::R32g32b32a32Sfloat,
        Uint => VkFormat::R32Uint,
        Uint2 => VkFormat::R32g32Uint,
        Uint3 => VkFormat::R32g32b32Uint,
        Uint4 => VkFormat::R32g32b32a32Uint,
        Int => VkFormat::R32Sint,
        Int2 => VkFormat::R32g32Sint,
        Int3 => VkFormat::R32g32b32Sint,
        Int4 => VkFormat::R32g32b32a32Sint,
        _ => {
            debug_assert!(false, "no vertex format for {shader_type:?}");
            VkFormat::R32g32b32a32Sfloat
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuQueryType { Occlusion }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkQueryType { Occlusion = 0, PipelineStatistics = 1, Timestamp = 2 }
pub fn to_vk_query_type(query_type: GpuQueryType) -> VkQueryType {
    match query_type {
        GpuQueryType::Occlusion => VkQueryType::Occlusion,
    }
}

/// Texture dimensionality flags (array bit combines with 1D/2D/cube).
pub mod gpu_texture_type {
    pub const TEXTURE_1D: u32 = 1 << 0;
    pub const TEXTURE_2D: u32 = 1 << 1;
    pub const TEXTURE_3D: u32 = 1 << 2;
    pub const TEXTURE_CUBE: u32 = 1 << 3;
    pub const TEXTURE_ARRAY: u32 = 1 << 4;
    pub const TEXTURE_BUFFER: u32 = 1 << 5;
    pub const TEXTURE_1D_ARRAY: u32 = TEXTURE_1D | TEXTURE_ARRAY;
    pub const TEXTURE_2D_ARRAY: u32 = TEXTURE_2D | TEXTURE_ARRAY;
    pub const TEXTURE_CUBE_ARRAY: u32 = TEXTURE_CUBE | TEXTURE_ARRAY;
}
pub type GpuTextureType = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageType { Type1d = 0, Type2d = 1, Type3d = 2 }
pub fn to_vk_image_type(texture_type: GpuTextureType) -> VkImageType {
    use gpu_texture_type::*;
    match texture_type {
        TEXTURE_1D | TEXTURE_BUFFER | TEXTURE_1D_ARRAY => VkImageType::Type1d,
        TEXTURE_2D | TEXTURE_2D_ARRAY | TEXTURE_CUBE | TEXTURE_CUBE_ARRAY => VkImageType::Type2d,
        TEXTURE_3D => VkImageType::Type3d,
        _ => {
            debug_assert!(false, "array bit alone has no image type");
            VkImageType::Type1d
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageViewUsage {
    /// Bindable shader resource.
    ShaderBinding,
    /// Frame-buffer attachment (cube becomes 2D array).
    Attachment,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VkImageViewArrayed { DontCare, NotArrayed, Arrayed }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageViewType {
    Type1d = 0,
    Type2d = 1,
    Type3d = 2,
    Cube = 3,
    Type1dArray = 4,
    Type2dArray = 5,
    CubeArray = 6,
}

pub fn to_vk_image_view_type(
    texture_type: GpuTextureType,
    view_usage: ImageViewUsage,
    arrayed: VkImageViewArrayed,
) -> VkImageViewType {
    use gpu_texture_type::*;
    let mut result = match texture_type {
        TEXTURE_1D | TEXTURE_BUFFER => VkImageViewType::Type1d,
        TEXTURE_2D => VkImageViewType::Type2d,
        TEXTURE_3D => VkImageViewType::Type3d,
        TEXTURE_CUBE => {
            if view_usage == ImageViewUsage::Attachment {
                VkImageViewType::Type2dArray
            } else {
                VkImageViewType::Cube
            }
        }
        TEXTURE_1D_ARRAY => VkImageViewType::Type1dArray,
        TEXTURE_2D_ARRAY => VkImageViewType::Type2dArray,
        TEXTURE_CUBE_ARRAY => {
            if view_usage == ImageViewUsage::Attachment {
                VkImageViewType::Type2dArray
            } else {
                VkImageViewType::CubeArray
            }
        }
        _ => VkImageViewType::Type1d,
    };
    match arrayed {
        VkImageViewArrayed::NotArrayed => {
            result = match result {
                VkImageViewType::Type1dArray => VkImageViewType::Type1d,
                VkImageViewType::Type2dArray => VkImageViewType::Type2d,
                VkImageViewType::CubeArray => VkImageViewType::Cube,
                other => other,
            };
        }
        VkImageViewArrayed::Arrayed => {
            result = match result {
                VkImageViewType::Type1d => VkImageViewType::Type1dArray,
                VkImageViewType::Type2d => VkImageViewType::Type2dArray,
                VkImageViewType::Cube => VkImageViewType::CubeArray,
                other => other,
            };
        }
        VkImageViewArrayed::DontCare => {}
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkComponentSwizzle {
    Identity = 0, Zero = 1, One = 2, R = 3, G = 4, B = 5, A = 6,
}
pub fn to_vk_component_swizzle(swizzle: char) -> VkComponentSwizzle {
    match swizzle {
        '0' => VkComponentSwizzle::Zero,
        '1' => VkComponentSwizzle::One,
        'r' => VkComponentSwizzle::R,
        'g' => VkComponentSwizzle::G,
        'b' => VkComponentSwizzle::B,
        'a' => VkComponentSwizzle::A,
        _ => {
            debug_assert!(false, "bad swizzle {swizzle}");
            VkComponentSwizzle::Identity
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuDataFormat {
    Float, HalfFloat, Ubyte, Int, Uint, Data10_11_11Rev, Data2_10_10_10Rev, Uint24_8Deprecated,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VkClearColorValue {
    Float32([f32; 4]),
    Int32([i32; 4]),
    Uint32([u32; 4]),
}
pub fn to_vk_clear_color_value(format: GpuDataFormat, data: [f64; 4]) -> VkClearColorValue {
    match format {
        // Float-like formats (everything except literal int/uint).
        GpuDataFormat::Float
        | GpuDataFormat::HalfFloat
        | GpuDataFormat::Ubyte
        | GpuDataFormat::Data10_11_11Rev
        | GpuDataFormat::Data2_10_10_10Rev => {
            VkClearColorValue::Float32([data[0] as f32, data[1] as f32, data[2] as f32, data[3] as f32])
        }
        GpuDataFormat::Int => {
            VkClearColorValue::Int32([data[0] as i32, data[1] as i32, data[2] as i32, data[3] as i32])
        }
        GpuDataFormat::Uint => {
            VkClearColorValue::Uint32([data[0] as u32, data[1] as u32, data[2] as u32, data[3] as u32])
        }
        GpuDataFormat::Uint24_8Deprecated => {
            debug_assert!(false, "deprecated clear format");
            VkClearColorValue::Float32([0.0; 4])
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuIndexBufType { U16, U32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkIndexType { Uint16 = 0, Uint32 = 1 }
pub fn to_vk_index_type(index_type: GpuIndexBufType) -> VkIndexType {
    match index_type {
        GpuIndexBufType::U16 => VkIndexType::Uint16,
        GpuIndexBufType::U32 => VkIndexType::Uint32,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType {
    None, Points, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkPrimitiveTopology {
    PointList = 0, LineList = 1, TriangleList = 3, LineStrip = 2,
    TriangleStrip = 4, TriangleFan = 5, LineListWithAdjacency = 6,
    TriangleListWithAdjacency = 8, LineStripWithAdjacency = 7,
}
pub fn to_vk_primitive_topology(prim_type: GpuPrimType) -> VkPrimitiveTopology {
    use GpuPrimType::*;
    match prim_type {
        Points => VkPrimitiveTopology::PointList,
        Lines => VkPrimitiveTopology::LineList,
        Tris => VkPrimitiveTopology::TriangleList,
        // Line loop has no Vulkan equivalent; strip is the fallback.
        LineStrip | LineLoop => VkPrimitiveTopology::LineStrip,
        TriStrip => VkPrimitiveTopology::TriangleStrip,
        TriFan => VkPrimitiveTopology::TriangleFan,
        LinesAdj => VkPrimitiveTopology::LineListWithAdjacency,
        TrisAdj => VkPrimitiveTopology::TriangleListWithAdjacency,
        LineStripAdj => VkPrimitiveTopology::LineStripWithAdjacency,
        None => {
            debug_assert!(false, "no primitive type");
            VkPrimitiveTopology::PointList
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuFaceCullTest { Front, Back, None }
pub const VK_CULL_MODE_NONE: u32 = 0;
pub const VK_CULL_MODE_FRONT_BIT: u32 = 0x1;
pub const VK_CULL_MODE_BACK_BIT: u32 = 0x2;
pub fn to_vk_cull_mode_flags(cull_test: GpuFaceCullTest) -> u32 {
    match cull_test {
        GpuFaceCullTest::Front => VK_CULL_MODE_FRONT_BIT,
        GpuFaceCullTest::Back => VK_CULL_MODE_BACK_BIT,
        GpuFaceCullTest::None => VK_CULL_MODE_NONE,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuSamplerExtendMode { Extend, Repeat, MirroredRepeat, ClampToBorder }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkSamplerAddressMode {
    Repeat = 0, MirroredRepeat = 1, ClampToEdge = 2, ClampToBorder = 3,
}
pub fn to_vk_sampler_address_mode(extend_mode: GpuSamplerExtendMode) -> VkSamplerAddressMode {
    match extend_mode {
        GpuSamplerExtendMode::Extend => VkSamplerAddressMode::ClampToEdge,
        GpuSamplerExtendMode::Repeat => VkSamplerAddressMode::Repeat,
        GpuSamplerExtendMode::MirroredRepeat => VkSamplerAddressMode::MirroredRepeat,
        GpuSamplerExtendMode::ClampToBorder => VkSamplerAddressMode::ClampToBorder,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderImageType {
    Undefined,
    Float1D, Float1DArray, Float2D, Float2DArray, Float3D, FloatCube, FloatCubeArray,
    Int1D, Int1DArray, Int2D, Int2DArray, Int3D, IntCube, IntCubeArray,
    AtomicInt2D, AtomicInt2DArray, AtomicInt3D,
    Uint1D, Uint1DArray, Uint2D, Uint2DArray, Uint3D, UintCube, UintCubeArray,
    AtomicUint2D, AtomicUint2DArray, AtomicUint3D,
    FloatBuffer, IntBuffer, UintBuffer,
    Shadow2D, Shadow2DArray, ShadowCube, ShadowCubeArray,
    Depth2D, Depth2DArray, DepthCube, DepthCubeArray,
}
impl ShaderImageType {
    fn is_buffer(self) -> bool {
        matches!(self, Self::FloatBuffer | Self::IntBuffer | Self::UintBuffer)
    }
    fn is_shadow_or_depth(self) -> bool {
        matches!(
            self,
            Self::Shadow2D | Self::Shadow2DArray | Self::ShadowCube | Self::ShadowCubeArray
                | Self::Depth2D | Self::Depth2DArray | Self::DepthCube | Self::DepthCubeArray
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkDescriptorType {
    Sampler = 0,
    CombinedImageSampler = 1,
    SampledImage = 2,
    StorageImage = 3,
    UniformTexelBuffer = 4,
    StorageTexelBuffer = 5,
    UniformBuffer = 6,
    StorageBuffer = 7,
    AccelerationStructureKhr = 1000150000,
}

fn to_vk_descriptor_type_image(image_type: ShaderImageType) -> VkDescriptorType {
    if image_type.is_buffer() {
        VkDescriptorType::StorageTexelBuffer
    } else if image_type.is_shadow_or_depth() || image_type == ShaderImageType::Undefined {
        debug_assert!(false, "image type not supported as storage image");
        VkDescriptorType::StorageImage
    } else {
        VkDescriptorType::StorageImage
    }
}

fn to_vk_descriptor_type_sampler(image_type: ShaderImageType) -> VkDescriptorType {
    if image_type.is_buffer() {
        VkDescriptorType::UniformTexelBuffer
    } else {
        VkDescriptorType::CombinedImageSampler
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderResourceBindType {
    Image(ShaderImageType),
    Sampler(ShaderImageType),
    StorageBuffer,
    UniformBuffer,
    AccelerationStructure,
}
pub fn to_vk_descriptor_type(resource: ShaderResourceBindType) -> VkDescriptorType {
    match resource {
        ShaderResourceBindType::Image(image_type) => to_vk_descriptor_type_image(image_type),
        ShaderResourceBindType::Sampler(image_type) => to_vk_descriptor_type_sampler(image_type),
        ShaderResourceBindType::StorageBuffer => VkDescriptorType::StorageBuffer,
        ShaderResourceBindType::UniformBuffer => VkDescriptorType::UniformBuffer,
        ShaderResourceBindType::AccelerationStructure => {
            VkDescriptorType::AccelerationStructureKhr
        }
    }
}

/// Texture usage flags.
pub mod gpu_texture_usage {
    pub const SHADER_READ: u32 = 1 << 0;
    pub const SHADER_WRITE: u32 = 1 << 1;
    pub const ATTACHMENT: u32 = 1 << 2;
    pub const HOST_READ: u32 = 1 << 3;
    pub const FORMAT_VIEW: u32 = 1 << 4;
}
/// Texture format classification flags.
pub mod gpu_format_flag {
    pub const SRGB: u32 = 1 << 0;
    pub const COMPRESSED: u32 = 1 << 1;
    pub const DEPTH: u32 = 1 << 2;
    pub const STENCIL: u32 = 1 << 3;
}

/// sRGB textures are not directly writable as storage images; they need
/// EXTENDED_USAGE to bind as another format. Compressed formats have no
/// storage-capable alias.
pub fn vk_need_extended_usage_for_storage_image(usage: u32, format_flag: u32) -> bool {
    usage & gpu_texture_usage::FORMAT_VIEW != 0
        && format_flag & gpu_format_flag::SRGB != 0
        && format_flag & gpu_format_flag::COMPRESSED == 0
}

pub fn vk_extended_usage_storage_image_format(format: VkFormat) -> VkFormat {
    match format {
        VkFormat::R8g8b8Srgb => VkFormat::R8g8b8Unorm,
        VkFormat::R8g8b8a8Srgb => VkFormat::R8g8b8a8Unorm,
        other => other,
    }
}

/// Format feature bits (VkFormatFeatureFlags2 values).
pub mod vk_format_feature {
    pub const SAMPLED_IMAGE: u64 = 0x1;
    pub const STORAGE_IMAGE: u64 = 0x2;
    pub const COLOR_ATTACHMENT: u64 = 0x80;
    pub const DEPTH_STENCIL_ATTACHMENT: u64 = 0x200;
    pub const TRANSFER_SRC: u64 = 0x4000;
    pub const TRANSFER_DST: u64 = 0x8000;
    pub const HOST_IMAGE_TRANSFER_EXT: u64 = 0x2_0000;
}
pub mod vk_image_usage {
    pub const TRANSFER_SRC: u32 = 0x1;
    pub const TRANSFER_DST: u32 = 0x2;
    pub const SAMPLED: u32 = 0x4;
    pub const STORAGE: u32 = 0x8;
    pub const COLOR_ATTACHMENT: u32 = 0x10;
    pub const DEPTH_STENCIL_ATTACHMENT: u32 = 0x20;
    pub const INPUT_ATTACHMENT: u32 = 0x80;
    pub const HOST_TRANSFER_EXT: u32 = 0x0040_0000;
}

/// Usage flags a view of this format may have, from its optimal-tiling
/// features. Upstream queries the physical device; the feature mask is an
/// input here.
pub fn vk_image_usage_supported_by_format(optimal_tiling_features: u64) -> u32 {
    use vk_format_feature as feature;
    use vk_image_usage as usage;
    let mut result = 0;
    if optimal_tiling_features & feature::TRANSFER_SRC != 0 { result |= usage::TRANSFER_SRC; }
    if optimal_tiling_features & feature::TRANSFER_DST != 0 { result |= usage::TRANSFER_DST; }
    if optimal_tiling_features & feature::SAMPLED_IMAGE != 0 { result |= usage::SAMPLED; }
    if optimal_tiling_features & feature::STORAGE_IMAGE != 0 { result |= usage::STORAGE; }
    if optimal_tiling_features & feature::COLOR_ATTACHMENT != 0 {
        result |= usage::COLOR_ATTACHMENT | usage::INPUT_ATTACHMENT;
    }
    if optimal_tiling_features & feature::DEPTH_STENCIL_ATTACHMENT != 0 {
        result |= usage::DEPTH_STENCIL_ATTACHMENT;
    }
    if optimal_tiling_features & feature::HOST_IMAGE_TRANSFER_EXT != 0 {
        result |= usage::HOST_TRANSFER_EXT;
    }
    result
}

pub const VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT: u32 = 0x8;
pub const VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT: u32 = 0x10;
pub const VK_IMAGE_CREATE_EXTENDED_USAGE_BIT: u32 = 0x100;

pub fn to_vk_image_create(texture_type: GpuTextureType, format_flag: u32, usage: u32) -> u32 {
    use gpu_texture_type::*;
    let mut result = 0;
    if texture_type == TEXTURE_CUBE || texture_type == TEXTURE_CUBE_ARRAY {
        result |= VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT;
    }
    // sRGB attachments are viewed as non-sRGB, so the format must be mutable.
    if usage & gpu_texture_usage::ATTACHMENT != 0 && format_flag & gpu_format_flag::SRGB != 0 {
        result |= VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT;
    }
    if usage & gpu_texture_usage::FORMAT_VIEW != 0 {
        result |= VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT;
    }
    if vk_need_extended_usage_for_storage_image(usage, format_flag) {
        result |= VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT | VK_IMAGE_CREATE_EXTENDED_USAGE_BIT;
    }
    result
}

/// Image usage from Blender usage/format flags. `dynamic_rendering_local_read`
/// is the device extension switch upstream reads from the backend.
pub fn to_vk_image_usage(
    usage: u32,
    format_flag: u32,
    use_image_host_copy: bool,
    dynamic_rendering_local_read: bool,
) -> u32 {
    use vk_image_usage as vk_usage;
    let mut result = vk_usage::TRANSFER_SRC | vk_usage::TRANSFER_DST;
    if usage & gpu_texture_usage::SHADER_READ != 0 {
        result |= vk_usage::STORAGE | vk_usage::SAMPLED;
    }
    if usage & gpu_texture_usage::SHADER_WRITE != 0 {
        result |= vk_usage::STORAGE;
    }
    if usage & gpu_texture_usage::ATTACHMENT != 0
        && format_flag & gpu_format_flag::COMPRESSED == 0
    {
        if format_flag & (gpu_format_flag::DEPTH | gpu_format_flag::STENCIL) != 0 {
            result |= vk_usage::DEPTH_STENCIL_ATTACHMENT;
        } else {
            result |= vk_usage::COLOR_ATTACHMENT | vk_usage::SAMPLED;
            if dynamic_rendering_local_read {
                result |= vk_usage::INPUT_ATTACHMENT;
            }
        }
    }
    if usage & gpu_texture_usage::HOST_READ != 0 {
        result |= vk_usage::TRANSFER_SRC;
    }
    if use_image_host_copy {
        result |= vk_usage::HOST_TRANSFER_EXT;
    }
    // Vendor restrictions: sRGB (without extended usage) and depth images
    // must not carry the storage bit.
    if format_flag & gpu_format_flag::SRGB != 0
        && !vk_need_extended_usage_for_storage_image(usage, format_flag)
    {
        result &= !vk_usage::STORAGE;
    }
    if format_flag & (gpu_format_flag::DEPTH | gpu_format_flag::STENCIL) != 0 {
        result &= !vk_usage::STORAGE;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_tables() {
        assert_eq!(to_vk_format(TextureFormat::Unorm_8_8_8_8), VkFormat::R8g8b8a8Unorm);
        assert_eq!(to_vk_format(TextureFormat::Invalid), VkFormat::Undefined);
        assert_eq!(to_vk_format(TextureFormat::Sfloat_32DepthUint_8).name(), "VK_FORMAT_D32_SFLOAT_S8_UINT");
        assert_eq!(to_gpu_format_string(VkFormat::R8g8b8a8Unorm), "UNORM_8_8_8_8");
        assert_eq!(to_gpu_format_string(VkFormat::Undefined), "UNDEFINED");
        assert_eq!(to_gpu_format(VkFormat::B8g8r8a8Unorm), TextureFormat::Unorm_8_8_8_8);
        assert_eq!(
            to_vk_image_aspect_flag_bits(TextureFormat::Sfloat_32DepthUint_8),
            VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT
        );
        assert_eq!(
            to_vk_image_aspect_flag_bits_for_buffers(GPU_COLOR_BIT | GPU_STENCIL_BIT),
            VK_IMAGE_ASPECT_COLOR_BIT | VK_IMAGE_ASPECT_STENCIL_BIT
        );
    }

    #[test]
    fn vertex_and_shader_formats() {
        assert_eq!(
            to_vk_format_for_vertex(GpuVertCompType::I10, 4, GpuVertFetchMode::IntToFloatUnit),
            VkFormat::A2b10g10r10SnormPack32
        );
        assert_eq!(
            to_vk_format_for_vertex(GpuVertCompType::F32, 64, GpuVertFetchMode::Float),
            VkFormat::R32g32b32a32Sfloat
        );
        assert_eq!(to_vk_format_for_shader_type(ShaderType::Float3), VkFormat::R32g32b32Sfloat);
    }

    #[test]
    fn view_types_and_usage() {
        assert_eq!(
            to_vk_image_view_type(gpu_texture_type::TEXTURE_CUBE, ImageViewUsage::Attachment, VkImageViewArrayed::DontCare),
            VkImageViewType::Type2dArray
        );
        assert_eq!(
            to_vk_image_view_type(gpu_texture_type::TEXTURE_2D, ImageViewUsage::ShaderBinding, VkImageViewArrayed::Arrayed),
            VkImageViewType::Type2dArray
        );
        let usage = to_vk_image_usage(
            gpu_texture_usage::SHADER_READ | gpu_texture_usage::ATTACHMENT,
            gpu_format_flag::SRGB,
            false,
            true,
        );
        assert!(usage & vk_image_usage::INPUT_ATTACHMENT != 0);
        assert_eq!(usage & vk_image_usage::STORAGE, 0);
        assert!(vk_need_extended_usage_for_storage_image(
            gpu_texture_usage::FORMAT_VIEW,
            gpu_format_flag::SRGB
        ));
        assert_eq!(
            vk_extended_usage_storage_image_format(VkFormat::R8g8b8a8Srgb),
            VkFormat::R8g8b8a8Unorm
        );
    }
}

pub type TimelineValue = u64;
pub type ResourceHandle = u64;
pub const VK_REMAINING_MIP_LEVELS: u32 = u32::MAX;
pub const VK_REMAINING_ARRAY_LAYERS: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkSubImageRange {
    pub mipmap_level: u32,
    pub mipmap_count: u32,
    pub layer_base: u32,
    pub layer_count: u32,
}
impl Default for VkSubImageRange {
    fn default() -> Self {
        Self { mipmap_level: 0, mipmap_count: VK_REMAINING_MIP_LEVELS, layer_base: 0, layer_count: VK_REMAINING_ARRAY_LAYERS }
    }
}

/// Tracked-resource handle paired with the driver handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkResourceWithHandle<T: Copy> {
    pub resource_handle: ResourceHandle,
    pub vk_handle: T,
}
impl<T: Copy> VkResourceWithHandle<T> {
    pub fn resource_handle(&self) -> ResourceHandle { self.resource_handle }
    pub fn vk_handle(&self) -> T { self.vk_handle }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkObjectType {
    Unknown = 0, Instance = 1, PhysicalDevice = 2, Device = 3, Queue = 4,
    Semaphore = 5, CommandBuffer = 6, Fence = 7, DeviceMemory = 8, Buffer = 9,
    Image = 10, Event = 11, QueryPool = 12, BufferView = 13, ImageView = 14,
    ShaderModule = 15, PipelineCache = 16, PipelineLayout = 17, RenderPass = 18,
    Pipeline = 19, DescriptorSetLayout = 20, Sampler = 21, DescriptorPool = 22,
    DescriptorSet = 23, Framebuffer = 24, CommandPool = 25,
    SamplerYcbcrConversion = 1000156000, DescriptorUpdateTemplate = 1000085000,
    SurfaceKhr = 1000000000, SwapchainKhr = 1000001000, DisplayKhr = 1000002000,
    DisplayModeKhr = 1000002001, DebugReportCallbackExt = 1000011000,
    DebugUtilsMessengerExt = 1000128000, AccelerationStructureKhr = 1000150000,
    ValidationCacheExt = 1000160000, AccelerationStructureNv = 1000165000,
    PerformanceConfigurationIntel = 1000210000, DeferredOperationKhr = 1000268000,
    IndirectCommandsLayoutNv = 1000277000, PrivateDataSlotExt = 1000295000,
    CuModuleNvx = 1000029000, CuFunctionNvx = 1000029001,
}

/// Marker trait standing in for the upstream typeid dispatch.
pub trait VkObject {
    const OBJECT_TYPE: VkObjectType;
}
macro_rules! vk_object {
    ($name:ident, $kind:expr) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub u64);
        impl VkObject for $name {
            const OBJECT_TYPE: VkObjectType = $kind;
        }
    };
}
vk_object!(VkInstance, VkObjectType::Instance);
vk_object!(VkPhysicalDevice, VkObjectType::PhysicalDevice);
vk_object!(VkDevice, VkObjectType::Device);
vk_object!(VkQueue, VkObjectType::Queue);
vk_object!(VkSemaphore, VkObjectType::Semaphore);
vk_object!(VkCommandBuffer, VkObjectType::CommandBuffer);
vk_object!(VkFence, VkObjectType::Fence);
vk_object!(VkDeviceMemory, VkObjectType::DeviceMemory);
vk_object!(VkBuffer, VkObjectType::Buffer);
vk_object!(VkImage, VkObjectType::Image);
vk_object!(VkEvent, VkObjectType::Event);
vk_object!(VkQueryPool, VkObjectType::QueryPool);
vk_object!(VkBufferView, VkObjectType::BufferView);
vk_object!(VkImageView, VkObjectType::ImageView);
vk_object!(VkShaderModule, VkObjectType::ShaderModule);
vk_object!(VkPipelineCache, VkObjectType::PipelineCache);
vk_object!(VkPipelineLayout, VkObjectType::PipelineLayout);
vk_object!(VkRenderPass, VkObjectType::RenderPass);
vk_object!(VkPipeline, VkObjectType::Pipeline);
vk_object!(VkDescriptorSetLayout, VkObjectType::DescriptorSetLayout);
vk_object!(VkSampler, VkObjectType::Sampler);
vk_object!(VkDescriptorPool, VkObjectType::DescriptorPool);
vk_object!(VkDescriptorSet, VkObjectType::DescriptorSet);
vk_object!(VkFramebuffer, VkObjectType::Framebuffer);
vk_object!(VkCommandPool, VkObjectType::CommandPool);
vk_object!(VkSamplerYcbcrConversion, VkObjectType::SamplerYcbcrConversion);
vk_object!(VkDescriptorUpdateTemplate, VkObjectType::DescriptorUpdateTemplate);
vk_object!(VkSurfaceKhr, VkObjectType::SurfaceKhr);
vk_object!(VkSwapchainKhr, VkObjectType::SwapchainKhr);
vk_object!(VkDisplayKhr, VkObjectType::DisplayKhr);
vk_object!(VkDisplayModeKhr, VkObjectType::DisplayModeKhr);
vk_object!(VkDebugReportCallbackExt, VkObjectType::DebugReportCallbackExt);
vk_object!(VkDebugUtilsMessengerExt, VkObjectType::DebugUtilsMessengerExt);
vk_object!(VkAccelerationStructureKhr, VkObjectType::AccelerationStructureKhr);
vk_object!(VkValidationCacheExt, VkObjectType::ValidationCacheExt);
vk_object!(VkAccelerationStructureNv, VkObjectType::AccelerationStructureNv);
vk_object!(VkPerformanceConfigurationIntel, VkObjectType::PerformanceConfigurationIntel);
vk_object!(VkDeferredOperationKhr, VkObjectType::DeferredOperationKhr);
vk_object!(VkIndirectCommandsLayoutNv, VkObjectType::IndirectCommandsLayoutNv);
vk_object!(VkPrivateDataSlotExt, VkObjectType::PrivateDataSlotExt);
vk_object!(VkCuModuleNvx, VkObjectType::CuModuleNvx);
vk_object!(VkCuFunctionNvx, VkObjectType::CuFunctionNvx);

pub fn to_vk_object_type<T: VkObject>(_object: T) -> VkObjectType {
    T::OBJECT_TYPE
}

/// Upstream `NOT_YET_IMPLEMENTED` printf macro, as a formatter.
pub fn not_yet_implemented(file: &str, line: u32, func: &str) -> String {
    format!("{file}:{line} `{func}` not implemented yet\n")
}
