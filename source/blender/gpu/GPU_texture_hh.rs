//! Rust port of upstream Blender file `source/blender/gpu/GPU_texture.hh`.
//! Upstream commit: 7d892b4e. Texture formats, sampler state, usage flags and texture descriptor lifecycle.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_texture.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1416;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend texture objects, upload/readback execution, mipmap generation and pixel-buffer mapping omitted";

/// Formats usable for read-only textures. Discriminants match the
/// data-format catalogue numbering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TextureFormat {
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
    UNORM_10_10_10_2 = 50,
    UINT_10_10_10_2 = 51,
    UFLOAT_11_11_10 = 52,
    UFLOAT_9_9_9_EXP_5 = 53,
    UNORM_16_DEPTH = 54,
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
/// Formats usable as render targets (subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TextureTargetFormat {
    #[default]
    Invalid = 0,
    UNORM_8 = 9,
    UNORM_8_8 = 10,
    UNORM_8_8_8_8 = 12,
    UNORM_16 = 13,
    UNORM_16_16 = 14,
    UNORM_16_16_16_16 = 16,
    SINT_8 = 17,
    SINT_8_8 = 18,
    SINT_8_8_8_8 = 20,
    SINT_16 = 21,
    SINT_16_16 = 22,
    SINT_16_16_16_16 = 24,
    SINT_32 = 25,
    SINT_32_32 = 26,
    SINT_32_32_32_32 = 28,
    UINT_8 = 29,
    UINT_8_8 = 30,
    UINT_8_8_8_8 = 32,
    UINT_16 = 33,
    UINT_16_16 = 34,
    UINT_16_16_16_16 = 36,
    UINT_32 = 37,
    UINT_32_32 = 38,
    UINT_32_32_32_32 = 40,
    SFLOAT_16 = 41,
    SFLOAT_16_16 = 42,
    SFLOAT_16_16_16_16 = 44,
    SFLOAT_32 = 45,
    SFLOAT_32_32 = 46,
    SFLOAT_32_32_32_32 = 48,
    UNORM_10_10_10_2 = 50,
    UINT_10_10_10_2 = 51,
    UFLOAT_11_11_10 = 52,
    UNORM_16_DEPTH = 54,
    SFLOAT_32_DEPTH = 57,
    SFLOAT_32_DEPTH_UINT_8 = 58,
    SRGBA_8_8_8_8 = 60,
}
/// Formats usable for shader load/store (subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TextureWriteFormat {
    #[default]
    Invalid = 0,
    UNORM_8 = 9,
    UNORM_8_8 = 10,
    UNORM_8_8_8_8 = 12,
    UNORM_16 = 13,
    UNORM_16_16 = 14,
    UNORM_16_16_16_16 = 16,
    SINT_8 = 17,
    SINT_8_8 = 18,
    SINT_8_8_8_8 = 20,
    SINT_16 = 21,
    SINT_16_16 = 22,
    SINT_16_16_16_16 = 24,
    SINT_32 = 25,
    SINT_32_32 = 26,
    SINT_32_32_32_32 = 28,
    UINT_8 = 29,
    UINT_8_8 = 30,
    UINT_8_8_8_8 = 32,
    UINT_16 = 33,
    UINT_16_16 = 34,
    UINT_16_16_16_16 = 36,
    UINT_32 = 37,
    UINT_32_32 = 38,
    UINT_32_32_32_32 = 40,
    SFLOAT_16 = 41,
    SFLOAT_16_16 = 42,
    SFLOAT_16_16_16_16 = 44,
    SFLOAT_32 = 45,
    SFLOAT_32_32 = 46,
    SFLOAT_32_32_32_32 = 48,
    UNORM_10_10_10_2 = 50,
    UINT_10_10_10_2 = 51,
    UFLOAT_11_11_10 = 52,
}

/// (discriminant, name, bytes per texel, components) for texture formats.
pub const TEXTURE_FORMAT_TABLE: &[(u8, &str, i32, i32)] = &[
    (1, "SNORM_8", 1, 1),
    (2, "SNORM_8_8", 2, 2),
    (3, "SNORM_8_8_8", 3, 3),
    (4, "SNORM_8_8_8_8", 4, 4),
    (5, "SNORM_16", 2, 1),
    (6, "SNORM_16_16", 4, 2),
    (7, "SNORM_16_16_16", 6, 3),
    (8, "SNORM_16_16_16_16", 8, 4),
    (9, "UNORM_8", 1, 1),
    (10, "UNORM_8_8", 2, 2),
    (11, "UNORM_8_8_8", 3, 3),
    (12, "UNORM_8_8_8_8", 4, 4),
    (13, "UNORM_16", 2, 1),
    (14, "UNORM_16_16", 4, 2),
    (15, "UNORM_16_16_16", 6, 3),
    (16, "UNORM_16_16_16_16", 8, 4),
    (17, "SINT_8", 1, 1),
    (18, "SINT_8_8", 2, 2),
    (19, "SINT_8_8_8", 3, 3),
    (20, "SINT_8_8_8_8", 4, 4),
    (21, "SINT_16", 2, 1),
    (22, "SINT_16_16", 4, 2),
    (23, "SINT_16_16_16", 6, 3),
    (24, "SINT_16_16_16_16", 8, 4),
    (25, "SINT_32", 4, 1),
    (26, "SINT_32_32", 8, 2),
    (27, "SINT_32_32_32", 12, 3),
    (28, "SINT_32_32_32_32", 16, 4),
    (29, "UINT_8", 1, 1),
    (30, "UINT_8_8", 2, 2),
    (31, "UINT_8_8_8", 3, 3),
    (32, "UINT_8_8_8_8", 4, 4),
    (33, "UINT_16", 2, 1),
    (34, "UINT_16_16", 4, 2),
    (35, "UINT_16_16_16", 6, 3),
    (36, "UINT_16_16_16_16", 8, 4),
    (37, "UINT_32", 4, 1),
    (38, "UINT_32_32", 8, 2),
    (39, "UINT_32_32_32", 12, 3),
    (40, "UINT_32_32_32_32", 16, 4),
    (41, "SFLOAT_16", 2, 1),
    (42, "SFLOAT_16_16", 4, 2),
    (43, "SFLOAT_16_16_16", 6, 3),
    (44, "SFLOAT_16_16_16_16", 8, 4),
    (45, "SFLOAT_32", 4, 1),
    (46, "SFLOAT_32_32", 8, 2),
    (47, "SFLOAT_32_32_32", 12, 3),
    (48, "SFLOAT_32_32_32_32", 16, 4),
    (50, "UNORM_10_10_10_2", 4, 4),
    (51, "UINT_10_10_10_2", 4, 4),
    (52, "UFLOAT_11_11_10", 4, 3),
    (53, "UFLOAT_9_9_9_EXP_5", 4, 3),
    (54, "UNORM_16_DEPTH", 4, 1),
    (57, "SFLOAT_32_DEPTH", 4, 1),
    (58, "SFLOAT_32_DEPTH_UINT_8", 8, 1),
    (59, "SRGBA_8_8_8", 3, 3),
    (60, "SRGBA_8_8_8_8", 4, 4),
    (61, "SNORM_DXT1", 1, 1),
    (62, "SNORM_DXT3", 1, 1),
    (63, "SNORM_DXT5", 1, 1),
    (64, "SRGB_DXT1", 1, 1),
    (65, "SRGB_DXT3", 1, 1),
    (66, "SRGB_DXT5", 1, 1),
];
impl TextureFormat {
    pub fn info(self) -> Option<&'static (u8, &'static str, i32, i32)> {
        TEXTURE_FORMAT_TABLE.iter().find(|e| e.0 == self as u8)
    }
    pub fn name(self) -> &'static str {
        self.info().map(|e| e.1).unwrap_or("Invalid")
    }
    pub fn byte_size(self) -> i32 { self.info().map(|e| e.2).unwrap_or(-1) }
    pub fn component_len(self) -> usize {
        self.info().map(|e| e.3 as usize).unwrap_or(0)
    }
    /// Data-format discriminant this maps to (identity numbering).
    pub fn to_data_format_index(self) -> u8 { self as u8 }
    pub fn is_depth(self) -> bool { self.name().contains("DEPTH") }
    pub fn has_stencil(self) -> bool { self.name().contains("UINT_8") && self.is_depth() }
    pub fn is_compressed(self) -> bool { self.name().contains("DXT") }
    pub fn is_srgb(self) -> bool { self.name().starts_with("SRGB") }
    pub fn is_float(self) -> bool {
        self.name().contains("SFLOAT") || self.name().contains("UFLOAT")
    }
    pub fn is_integer(self) -> bool {
        (self.name().contains("SINT") || self.name().contains("UINT"))
            && !self.has_stencil()
    }
    pub fn is_normalized(self) -> bool {
        (self.name().contains("SNORM") || self.name().contains("UNORM"))
            && !self.is_depth()
    }
    pub fn is_signed(self) -> bool {
        self.name().starts_with("SNORM") || self.name().starts_with("SINT")
            || self.name().starts_with("SFLOAT")
    }
    pub fn from_target(format: TextureTargetFormat) -> Self {
        Self::from_index(format as u8).unwrap_or(Self::Invalid)
    }
    pub fn from_write(format: TextureWriteFormat) -> Self {
        Self::from_index(format as u8).unwrap_or(Self::Invalid)
    }
    pub fn from_index(index: u8) -> Option<Self> {
        if index == 0 { return Some(Self::Invalid); }
        ALL_TEXTURE_FORMATS.iter().copied().find(|f| *f as u8 == index)
    }
}
pub const ALL_TEXTURE_FORMATS: &[TextureFormat] = &[
    TextureFormat::SNORM_8,
    TextureFormat::SNORM_8_8,
    TextureFormat::SNORM_8_8_8,
    TextureFormat::SNORM_8_8_8_8,
    TextureFormat::SNORM_16,
    TextureFormat::SNORM_16_16,
    TextureFormat::SNORM_16_16_16,
    TextureFormat::SNORM_16_16_16_16,
    TextureFormat::UNORM_8,
    TextureFormat::UNORM_8_8,
    TextureFormat::UNORM_8_8_8,
    TextureFormat::UNORM_8_8_8_8,
    TextureFormat::UNORM_16,
    TextureFormat::UNORM_16_16,
    TextureFormat::UNORM_16_16_16,
    TextureFormat::UNORM_16_16_16_16,
    TextureFormat::SINT_8,
    TextureFormat::SINT_8_8,
    TextureFormat::SINT_8_8_8,
    TextureFormat::SINT_8_8_8_8,
    TextureFormat::SINT_16,
    TextureFormat::SINT_16_16,
    TextureFormat::SINT_16_16_16,
    TextureFormat::SINT_16_16_16_16,
    TextureFormat::SINT_32,
    TextureFormat::SINT_32_32,
    TextureFormat::SINT_32_32_32,
    TextureFormat::SINT_32_32_32_32,
    TextureFormat::UINT_8,
    TextureFormat::UINT_8_8,
    TextureFormat::UINT_8_8_8,
    TextureFormat::UINT_8_8_8_8,
    TextureFormat::UINT_16,
    TextureFormat::UINT_16_16,
    TextureFormat::UINT_16_16_16,
    TextureFormat::UINT_16_16_16_16,
    TextureFormat::UINT_32,
    TextureFormat::UINT_32_32,
    TextureFormat::UINT_32_32_32,
    TextureFormat::UINT_32_32_32_32,
    TextureFormat::SFLOAT_16,
    TextureFormat::SFLOAT_16_16,
    TextureFormat::SFLOAT_16_16_16,
    TextureFormat::SFLOAT_16_16_16_16,
    TextureFormat::SFLOAT_32,
    TextureFormat::SFLOAT_32_32,
    TextureFormat::SFLOAT_32_32_32,
    TextureFormat::SFLOAT_32_32_32_32,
    TextureFormat::UNORM_10_10_10_2,
    TextureFormat::UINT_10_10_10_2,
    TextureFormat::UFLOAT_11_11_10,
    TextureFormat::UFLOAT_9_9_9_EXP_5,
    TextureFormat::UNORM_16_DEPTH,
    TextureFormat::SFLOAT_32_DEPTH,
    TextureFormat::SFLOAT_32_DEPTH_UINT_8,
    TextureFormat::SRGBA_8_8_8,
    TextureFormat::SRGBA_8_8_8_8,
    TextureFormat::SNORM_DXT1,
    TextureFormat::SNORM_DXT3,
    TextureFormat::SNORM_DXT5,
    TextureFormat::SRGB_DXT1,
    TextureFormat::SRGB_DXT3,
    TextureFormat::SRGB_DXT5,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SamplerFiltering(pub u32);
impl SamplerFiltering {
    pub const DEFAULT: Self = Self(0);
    pub const LINEAR: Self = Self(1 << 0);
    pub const MIPMAP: Self = Self(1 << 1);
    pub const ANISOTROPIC_2: Self = Self(2 << 2);
    pub const ANISOTROPIC_4: Self = Self(3 << 2);
    pub const ANISOTROPIC_8: Self = Self(4 << 2);
    pub const ANISOTROPIC_16: Self = Self(5 << 2);
    pub const ANISOTROPIC_MASK: Self = Self(
        Self::ANISOTROPIC_2.0 | Self::ANISOTROPIC_4.0
        | Self::ANISOTROPIC_8.0 | Self::ANISOTROPIC_16.0);
    pub const ANISOTROPIC_ENABLE: Self = Self::ANISOTROPIC_MASK;
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn anisotropic_samples(self) -> i32 {
        match Self(self.0 & Self::ANISOTROPIC_MASK.0) {
            Self::ANISOTROPIC_2 => 2,
            Self::ANISOTROPIC_4 => 4,
            Self::ANISOTROPIC_8 => 8,
            Self::ANISOTROPIC_16 => 16,
            _ => 1,
        }
    }
}
impl std::ops::BitOr for SamplerFiltering {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for SamplerFiltering {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
pub const SAMPLER_FILTERING_TYPES_COUNT: u32 =
    (SamplerFiltering::LINEAR.0 | SamplerFiltering::MIPMAP.0
     | SamplerFiltering::ANISOTROPIC_16.0) + 1;
/// Filtering flags for a requested anisotropic sample count.
pub fn anisotropic_filtering_flags(samples: i32) -> SamplerFiltering {
    match samples {
        0 | 1 => SamplerFiltering::DEFAULT,
        2 => SamplerFiltering::ANISOTROPIC_2,
        3 | 4 => SamplerFiltering::ANISOTROPIC_4,
        5..=8 => SamplerFiltering::ANISOTROPIC_8,
        _ => SamplerFiltering::ANISOTROPIC_16,
    }
}
pub fn anisotropic_samples_get(filtering: SamplerFiltering) -> i32 {
    filtering.anisotropic_samples()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SamplerExtendMode {
    #[default]
    Extend = 0, Repeat, MirroredRepeat, ClampToBorder,
}
pub const SAMPLER_EXTEND_MODES_COUNT: usize = 4;
impl SamplerExtendMode {
    pub fn wrap(self, coord: f32) -> f32 {
        match self {
            Self::Extend => coord.clamp(0.0, 1.0),
            Self::Repeat => coord.rem_euclid(1.0),
            Self::MirroredRepeat => {
                let m = coord.rem_euclid(2.0);
                if m > 1.0 { 2.0 - m } else { m }
            }
            Self::ClampToBorder => coord,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SamplerCustomType { #[default] Compare = 0, Icon = 1 }
pub const SAMPLER_CUSTOM_TYPES_COUNT: usize = 2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SamplerStateType {
    #[default]
    Parameters = 0, Custom, Internal,
}

/// Packed sampler state (filtering + extend modes + kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplerState {
    pub filtering: SamplerFiltering,
    pub extend_x: SamplerExtendMode,
    pub extend_yz: SamplerExtendMode,
    pub custom_type: SamplerCustomType,
    pub kind: SamplerStateType,
}
impl Default for SamplerState {
    fn default() -> Self { Self::default_sampler() }
}
impl SamplerState {
    pub fn default_sampler() -> Self {
        Self { filtering: SamplerFiltering::DEFAULT,
               extend_x: SamplerExtendMode::Extend,
               extend_yz: SamplerExtendMode::Extend,
               custom_type: SamplerCustomType::Compare,
               kind: SamplerStateType::Parameters }
    }
    pub fn internal_sampler() -> Self {
        Self { kind: SamplerStateType::Internal, ..Self::default_sampler() }
    }
    pub fn icon_sampler() -> Self {
        Self { custom_type: SamplerCustomType::Icon,
               kind: SamplerStateType::Custom, ..Self::default_sampler() }
    }
    pub fn compare_sampler() -> Self {
        Self { kind: SamplerStateType::Custom, ..Self::default_sampler() }
    }
    pub fn enable_filtering_flag(&mut self, flags: SamplerFiltering) {
        self.filtering = self.filtering | flags;
    }
    pub fn disable_filtering_flag(&mut self, flags: SamplerFiltering) {
        self.filtering = SamplerFiltering(self.filtering.0 & !flags.0);
    }
    pub fn set_filtering_flag_from_test(&mut self, flags: SamplerFiltering,
                                        test: bool) {
        if test { self.enable_filtering_flag(flags); }
        else { self.disable_filtering_flag(flags); }
    }
    pub fn uses_linear(&self) -> bool {
        self.filtering.contains(SamplerFiltering::LINEAR)
    }
    pub fn uses_mipmap(&self) -> bool {
        self.filtering.contains(SamplerFiltering::MIPMAP)
    }
    /// Cache key packing the fields the way the bitfields lay out.
    pub fn packed_key(&self) -> u32 {
        (self.filtering.0 & 0xFF)
            | ((self.extend_x as u32) << 8)
            | ((self.extend_yz as u32) << 12)
            | ((self.custom_type as u32) << 16)
            | ((self.kind as u32) << 24)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DataFormatKind {
    #[default]
    Float = 0, HalfFloat, Int, Uint, Ubyte, Uint24_8Deprecated,
    Rev10_11_11, Rev2_10_10_10,
}
impl DataFormatKind {
    pub fn component_bytes(self) -> usize {
        match self {
            Self::Float | Self::Int | Self::Uint => 4,
            Self::HalfFloat => 2,
            Self::Ubyte => 1,
            Self::Uint24_8Deprecated | Self::Rev10_11_11
            | Self::Rev2_10_10_10 => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextureUsage(pub u32);
impl TextureUsage {
    pub const NONE: Self = Self(0);
    pub const SHADER_READ: Self = Self(1 << 0);
    pub const SHADER_WRITE: Self = Self(1 << 1);
    pub const ATTACHMENT: Self = Self(1 << 2);
    pub const FORMAT_VIEW: Self = Self(1 << 3);
    pub const HOST_READ: Self = Self(1 << 4);
    pub const MEMORYLESS: Self = Self(1 << 5);
    pub const ATOMIC: Self = Self(1 << 6);
    pub const MEMORY_EXPORT: Self = Self(1 << 7);
    pub const GENERAL: Self = Self(0xFF & !(Self::MEMORYLESS.0
        | Self::ATOMIC.0 | Self::MEMORY_EXPORT.0));
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for TextureUsage {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
pub const MIPMAP_UPDATE_CHUNK_SIZE: i32 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextureKind {
    #[default]
    Tex1d = 1, Tex2d = 2, Tex3d = 3, Cube = 4,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextureAction {
    Create { kind: TextureKind, array: bool },
    CreateView { mip_start: i32, mip_len: i32, layer_start: i32,
                  layer_len: i32, cube_as_array: bool, use_stencil: bool },
    Ref { refcount: u32 },
    Free,
    Update,
    UpdateSub { offset: [i32; 3], extent: [i32; 3], unpack_row_length: u32 },
    UpdateMipmap { mip_level: i32 },
    Clear,
    CopyFrom(u32),
    UpdateMipmapChain,
    UpdateMipmapChainPartial { layer: i32, chunk_count: usize },
    Read { mip_level: i32 },
    Bind { unit: i32, sampler: Option<SamplerState> },
    Unbind,
    UnbindAll,
    ImageBind { unit: i32 },
    ImageUnbind,
    ImageUnbindAll,
    UpdateSubFromPixelBuffer { offset: [i32; 3], extent: [i32; 3] },
}

/// Texture descriptor with CPU bookkeeping.
#[derive(Clone, Debug)]
pub struct Texture {
    pub id: u32,
    pub name: String,
    pub kind: TextureKind,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub layer_len: i32,
    pub mip_len: i32,
    pub format: TextureFormat,
    pub usage: TextureUsage,
    pub is_array: bool,
    pub is_cube: bool,
    pub is_view: bool,
    pub refcount: u32,
    pub original_size: [i32; 2],
    pub sampler_state: SamplerState,
    pub compare_mode: bool,
    pub swizzle: [u8; 4],
    pub py_reference: Option<u64>,
    pub actions: Vec<TextureAction>,
}
impl Texture {
    #[allow(clippy::too_many_arguments)]
    fn create(id: u32, name: &str, kind: TextureKind, width: i32, height: i32,
              depth: i32, layer_len: i32, mip_len: i32, format: TextureFormat,
              usage: TextureUsage, is_array: bool, is_cube: bool) -> Self {
        Self {
            id, name: name.to_string(), kind, width, height, depth,
            layer_len, mip_len: mip_len.max(1), format, usage, is_array,
            is_cube, is_view: false, refcount: 1,
            original_size: [width, height],
            sampler_state: SamplerState::default_sampler(),
            compare_mode: false, swizzle: *b"rgba", py_reference: None,
            actions: vec![TextureAction::Create { kind, array: is_array }],
        }
    }
    pub fn create_1d(id: u32, name: &str, width: i32, mip_len: i32,
                     format: TextureFormat, usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Tex1d, width, 1, 1, 1, mip_len,
                     format, usage, false, false)
    }
    pub fn create_1d_array(id: u32, name: &str, width: i32, layer_len: i32,
                           mip_len: i32, format: TextureFormat,
                           usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Tex1d, width, 1, 1, layer_len,
                     mip_len, format, usage, true, false)
    }
    pub fn create_2d(id: u32, name: &str, width: i32, height: i32, mip_len: i32,
                     format: TextureFormat, usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Tex2d, width, height, 1, 1,
                     mip_len, format, usage, false, false)
    }
    pub fn create_2d_array(id: u32, name: &str, width: i32, height: i32,
                           layer_len: i32, mip_len: i32,
                           format: TextureFormat, usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Tex2d, width, height, 1,
                     layer_len, mip_len, format, usage, true, false)
    }
    pub fn create_3d(id: u32, name: &str, width: i32, height: i32, depth: i32,
                     mip_len: i32, format: TextureFormat,
                     usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Tex3d, width, height, depth, 1,
                     mip_len, format, usage, false, false)
    }
    pub fn create_cube(id: u32, name: &str, width: i32, mip_len: i32,
                       format: TextureFormat, usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Cube, width, width, 1, 6,
                     mip_len, format, usage, false, true)
    }
    pub fn create_cube_array(id: u32, name: &str, width: i32, layer_len: i32,
                             mip_len: i32, format: TextureFormat,
                             usage: TextureUsage) -> Self {
        Self::create(id, name, TextureKind::Cube, width, width, 1,
                     layer_len * 6, mip_len, format, usage, true, true)
    }
    pub fn create_compressed_2d(id: u32, name: &str, width: i32, height: i32,
                                mip_len: i32, format: TextureFormat,
                                usage: TextureUsage) -> Self {
        Self::create_2d(id, name, width, height, mip_len, format, usage)
    }
    pub fn create_from_vertbuf(id: u32, name: &str, vertex_len: i32) -> Self {
        Self::create_1d(id, name, vertex_len, 1,
                        TextureFormat::SFLOAT_32_32_32_32,
                        TextureUsage::SHADER_READ)
    }
    pub fn create_error(id: u32, dimension: i32, array: bool) -> Self {
        let kind = match dimension {
            1 => TextureKind::Tex1d,
            3 => TextureKind::Tex3d,
            _ => TextureKind::Tex2d,
        };
        Self::create(id, "error", kind, 1, 1, 1, if array { 1 } else { 1 },
                     1, TextureFormat::UNORM_8_8_8_8,
                     TextureUsage::SHADER_READ, array, false)
    }
    pub fn create_view(&self, id: u32, name: &str, view_format: TextureFormat,
                       mip_start: i32, mip_len: i32, layer_start: i32,
                       layer_len: i32, cube_as_array: bool,
                       use_stencil: bool) -> Self {
        let mut view = self.clone();
        view.id = id;
        view.name = name.to_string();
        view.format = view_format;
        view.mip_len = mip_len.max(1);
        view.layer_len = layer_len;
        view.is_view = true;
        view.is_cube = self.is_cube && !cube_as_array;
        view.refcount = 1;
        view.actions = vec![TextureAction::CreateView {
            mip_start, mip_len, layer_start, layer_len, cube_as_array,
            use_stencil }];
        view
    }
    /// Reference counting: returns true when the last reference drops.
    pub fn reference_add(&mut self) {
        self.refcount += 1;
        self.actions.push(TextureAction::Ref { refcount: self.refcount });
    }
    pub fn free(&mut self) -> bool {
        self.refcount = self.refcount.saturating_sub(1);
        self.actions.push(TextureAction::Free);
        self.refcount == 0
    }
    pub fn free_safe(slot: &mut Option<Texture>) {
        if let Some(mut tex) = slot.take() { tex.free(); }
    }
    pub fn update(&mut self, _kind: DataFormatKind, _data: &[u8]) {
        self.actions.push(TextureAction::Update);
    }
    pub fn update_sub(&mut self, _kind: DataFormatKind, _data: &[u8],
                      offset: [i32; 3], extent: [i32; 3],
                      unpack_row_length: u32) {
        self.actions.push(TextureAction::UpdateSub {
            offset, extent, unpack_row_length });
    }
    pub fn update_mipmap(&mut self, mip_level: i32, _kind: DataFormatKind,
                         _data: &[u8], _unpack_row_length: u32) {
        self.actions.push(TextureAction::UpdateMipmap { mip_level });
    }
    pub fn clear(&mut self, _kind: DataFormatKind, _data: &[u8]) {
        self.actions.push(TextureAction::Clear);
    }
    pub fn copy_from(&mut self, src: &Texture) {
        self.actions.push(TextureAction::CopyFrom(src.id));
    }
    pub fn update_mipmap_chain(&mut self) {
        self.actions.push(TextureAction::UpdateMipmapChain);
    }
    pub fn update_mipmap_chain_partial(&mut self, layer: i32, modified_chunks: &[bool]) {
        self.actions.push(TextureAction::UpdateMipmapChainPartial {
            layer, chunk_count: modified_chunks.len() });
    }
    pub fn mip_size(&self, mip_level: i32) -> [i32; 3] {
        let shift = mip_level.max(0) as u32;
        [
            (self.width >> shift).max(1),
            (self.height >> shift).max(1),
            (self.depth >> shift).max(1),
        ]
    }
    pub fn read_size(&self, kind: DataFormatKind, mip_level: i32) -> usize {
        let size = self.mip_size(mip_level);
        let texels = (size[0] as usize) * (size[1] as usize)
            * (size[2] as usize) * (self.layer_len.max(1) as usize);
        texels * self.format.component_len() * kind.component_bytes()
    }
    pub fn read(&mut self, kind: DataFormatKind, mip_level: i32) -> Vec<u8> {
        self.actions.push(TextureAction::Read { mip_level });
        vec![0u8; self.read_size(kind, mip_level)]
    }
    pub fn bind(&mut self, unit: i32) {
        self.actions.push(TextureAction::Bind { unit, sampler: None });
    }
    pub fn bind_ex(&mut self, state: SamplerState, unit: i32) {
        self.sampler_state = state;
        self.actions.push(TextureAction::Bind { unit, sampler: Some(state) });
    }
    pub fn unbind(&mut self) { self.actions.push(TextureAction::Unbind); }
    pub fn image_bind(&mut self, unit: i32) {
        self.actions.push(TextureAction::ImageBind { unit });
    }
    pub fn image_unbind(&mut self) {
        self.actions.push(TextureAction::ImageUnbind);
    }
    pub fn compare_mode_set(&mut self, use_compare: bool) {
        self.compare_mode = use_compare;
    }
    pub fn filter_mode(&mut self, use_filter: bool) {
        self.sampler_state.set_filtering_flag_from_test(
            SamplerFiltering::LINEAR, use_filter);
    }
    pub fn mipmap_mode(&mut self, use_mipmap: bool, use_filter: bool) {
        self.sampler_state.set_filtering_flag_from_test(
            SamplerFiltering::MIPMAP, use_mipmap);
        self.filter_mode(use_filter);
    }
    pub fn anisotropic_filter(&mut self, use_aniso: bool) {
        if use_aniso {
            self.sampler_state.enable_filtering_flag(
                SamplerFiltering::ANISOTROPIC_16);
        } else {
            self.sampler_state.disable_filtering_flag(
                SamplerFiltering::ANISOTROPIC_MASK);
        }
    }
    pub fn extend_mode_x(&mut self, mode: SamplerExtendMode) {
        self.sampler_state.extend_x = mode;
    }
    pub fn extend_mode_y(&mut self, mode: SamplerExtendMode) {
        self.sampler_state.extend_yz = mode;
    }
    pub fn extend_mode(&mut self, mode: SamplerExtendMode) {
        self.extend_mode_x(mode);
        self.extend_mode_y(mode);
    }
    pub fn swizzle_set(&mut self, swizzle: [u8; 4]) { self.swizzle = swizzle; }
    pub fn dimensions(&self) -> i32 {
        match self.kind {
            TextureKind::Tex1d => 1,
            TextureKind::Tex2d | TextureKind::Cube => 2,
            TextureKind::Tex3d => 3,
        }
    }
    pub fn width(&self) -> i32 { self.width }
    pub fn height(&self) -> i32 { self.height }
    pub fn depth(&self) -> i32 { self.depth }
    pub fn layer_count(&self) -> i32 { self.layer_len }
    pub fn mip_count(&self) -> i32 { self.mip_len }
    pub fn format(&self) -> TextureFormat { self.format }
    pub fn usage(&self) -> TextureUsage { self.usage }
    pub fn is_array(&self) -> bool { self.is_array }
    pub fn is_cube(&self) -> bool { self.is_cube }
    pub fn is_view(&self) -> bool { self.is_view }
    pub fn has_depth_format(&self) -> bool { self.format.is_depth() }
    pub fn has_stencil_format(&self) -> bool { self.format.has_stencil() }
    pub fn has_integer_format(&self) -> bool { self.format.is_integer() }
    pub fn has_float_format(&self) -> bool { self.format.is_float() }
    pub fn has_normalized_format(&self) -> bool { self.format.is_normalized() }
    pub fn has_signed_format(&self) -> bool { self.format.is_signed() }
    pub fn has_compressed_format(&self) -> bool { self.format.is_compressed() }
    pub fn original_width(&self) -> i32 { self.original_size[0] }
    pub fn original_height(&self) -> i32 { self.original_size[1] }
    pub fn original_size_set(&mut self, width: i32, height: i32) {
        self.original_size = [width, height];
    }
    pub fn py_reference_set(&mut self, reference: Option<u64>) {
        self.py_reference = reference;
    }
    pub fn py_reference_get(&self) -> Option<u64> { self.py_reference }
    /// Approximate resident bytes across mips and layers.
    pub fn memory_usage(&self) -> usize {
        let texel_bytes = self.format.byte_size().max(0) as usize;
        (0..self.mip_len).map(|mip| {
            let size = self.mip_size(mip);
            (size[0] as usize) * (size[1] as usize) * (size[2] as usize)
                * (self.layer_len.max(1) as usize) * texel_bytes
        }).sum()
    }
    pub fn update_sub_from_pixel_buffer(&mut self, _kind: DataFormatKind,
                                        _pixel_buf: &PixelBuffer,
                                        offset: [i32; 3], extent: [i32; 3]) {
        self.actions.push(TextureAction::UpdateSubFromPixelBuffer {
            offset, extent });
    }
}

/// Usage a format needs for mipmap generation.
pub fn mipmap_usage(format: TextureFormat) -> TextureUsage {
    if format.is_compressed() || format.is_depth() {
        TextureUsage::SHADER_READ
    } else {
        TextureUsage::SHADER_READ | TextureUsage::SHADER_WRITE
    }
}
pub fn component_len(format: TextureFormat) -> usize { format.component_len() }
pub fn dataformat_size(kind: DataFormatKind) -> usize { kind.component_bytes() }
pub fn format_name(format: TextureFormat) -> &'static str { format.name() }
pub fn unbind_all(actions: &mut Vec<TextureAction>) {
    actions.push(TextureAction::UnbindAll);
}
pub fn image_unbind_all(actions: &mut Vec<TextureAction>) {
    actions.push(TextureAction::ImageUnbindAll);
}
pub fn total_memory_usage(textures: &[Texture]) -> u32 {
    textures.iter().map(|t| t.memory_usage()).sum::<usize>() as u32
}

/// Pixel buffer (host-visible staging) mirror.
#[derive(Clone, Debug)]
pub struct PixelBuffer {
    pub data: Vec<u8>,
    pub mapped: bool,
    pub native_handle: i64,
}
impl PixelBuffer {
    pub fn create(byte_size: usize) -> Self {
        Self { data: vec![0u8; byte_size], mapped: false, native_handle: 0 }
    }
    pub fn map(&mut self) -> &mut [u8] {
        self.mapped = true;
        &mut self.data
    }
    pub fn unmap(&mut self) { self.mapped = false; }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn native_handle(&self) -> PixelBufferNativeHandle {
        PixelBufferNativeHandle { handle: self.native_handle, size: self.size() }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelBufferNativeHandle {
    pub handle: i64,
    pub size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_bookkeeping() {
        let mut tex = Texture::create_2d(
            1, "color", 64, 32, 3, TextureFormat::UNORM_8_8_8_8,
            TextureUsage::GENERAL);
        assert_eq!(tex.dimensions(), 2);
        assert_eq!(tex.mip_size(1), [32, 16, 1]);
        assert_eq!(tex.read_size(DataFormatKind::Ubyte, 0), 64 * 32 * 4);
        assert!(tex.memory_usage() > 64 * 32 * 4);
        tex.reference_add();
        assert!(!tex.free());
        assert!(tex.free());
        let depth = Texture::create_2d(
            2, "depth", 64, 64, 1, TextureFormat::SFLOAT_32_DEPTH_UINT_8,
            TextureUsage::ATTACHMENT);
        assert!(depth.has_depth_format() && depth.has_stencil_format());
        assert_eq!(anisotropic_filtering_flags(8),
                   SamplerFiltering::ANISOTROPIC_8);
        assert_eq!(SamplerExtendMode::MirroredRepeat.wrap(1.25), 0.75);
        assert_eq!(TextureFormat::from_target(
            TextureTargetFormat::UNORM_8_8_8_8),
            TextureFormat::UNORM_8_8_8_8);
    }
}
