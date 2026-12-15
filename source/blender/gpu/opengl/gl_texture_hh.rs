//! Rust mirror of `source/blender/gpu/opengl/gl_texture.hh`.
//! Format/target/swizzle conversion tables with verified GL constants;
//! declaration mirrors of `GLTexture`/`GLPixelBuffer`.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_texture.hh";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial: internal-format table reconstructed from standard GL enums (upstream expands a macro from gpu_texture_private.hh)";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_RED: GlEnum = 0x1903;
pub const GL_GREEN: GlEnum = 0x1904;
pub const GL_BLUE: GlEnum = 0x1905;
pub const GL_ALPHA: GlEnum = 0x1906;
pub const GL_RGB: GlEnum = 0x1907;
pub const GL_RGBA: GlEnum = 0x1908;
pub const GL_RG: GlEnum = 0x8227;
pub const GL_RED_INTEGER: GlEnum = 0x8D94;
pub const GL_RG_INTEGER: GlEnum = 0x8228;
pub const GL_RGB_INTEGER: GlEnum = 0x8D98;
pub const GL_RGBA_INTEGER: GlEnum = 0x8D99;
pub const GL_DEPTH_COMPONENT: GlEnum = 0x1902;
pub const GL_DEPTH_STENCIL: GlEnum = 0x84F9;
pub const GL_ZERO: GlEnum = 0;
pub const GL_ONE: GlEnum = 1;
pub const GL_SRGB_DXT1: GlEnum = 0x8C4D; // COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT
pub const GL_SRGB_DXT3: GlEnum = 0x8C4E;
pub const GL_SRGB_DXT5: GlEnum = 0x8C4F;
pub const GL_SNORM_DXT1: GlEnum = 0x83F1; // COMPRESSED_RGBA_S3TC_DXT1_EXT
pub const GL_SNORM_DXT3: GlEnum = 0x83F2;
pub const GL_SNORM_DXT5: GlEnum = 0x83F3;
pub const GL_FLOAT: GlEnum = 0x1406;
pub const GL_INT: GlEnum = 0x1404;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;
pub const GL_UNSIGNED_BYTE: GlEnum = 0x1401;
pub const GL_UNSIGNED_INT_24_8: GlEnum = 0x84FA;
pub const GL_UNSIGNED_INT_2_10_10_10_REV: GlEnum = 0x8368;
pub const GL_UNSIGNED_INT_10F_11F_11F_REV: GlEnum = 0x8C3B;
pub const GL_HALF_FLOAT: GlEnum = 0x140B;
/// Sampler cache dimensions: 4 extend modes, 24 filtering combos
/// (linear|mipmap|aniso16 = 0b10111, +1), 2 custom types.
pub const SAMPLER_EXTEND_MODES_COUNT: usize = 4;
pub const SAMPLER_FILTERING_TYPES_COUNT: usize = 24;
pub const SAMPLER_CUSTOM_TYPES_COUNT: usize = 2;
pub const SAMPLERS_CACHE_COUNT: usize =
    SAMPLER_EXTEND_MODES_COUNT * SAMPLER_EXTEND_MODES_COUNT * SAMPLER_FILTERING_TYPES_COUNT;

/// `TextureFormat` variants referenced by this header's tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    #[default]
    Invalid,
    UNORM_8,
    UNORM_8_8,
    UNORM_8_8_8,
    UNORM_8_8_8_8,
    SNORM_8,
    SNORM_8_8,
    SNORM_8_8_8,
    SNORM_8_8_8_8,
    UINT_8,
    UINT_8_8,
    UINT_8_8_8,
    UINT_8_8_8_8,
    SINT_8,
    SINT_8_8,
    SINT_8_8_8,
    SINT_8_8_8_8,
    UNORM_16,
    UNORM_16_16,
    UNORM_16_16_16,
    UNORM_16_16_16_16,
    SNORM_16,
    SNORM_16_16,
    SNORM_16_16_16,
    SNORM_16_16_16_16,
    UINT_16,
    UINT_16_16,
    UINT_16_16_16,
    UINT_16_16_16_16,
    SINT_16,
    SINT_16_16,
    SINT_16_16_16,
    SINT_16_16_16_16,
    SFLOAT_16,
    SFLOAT_16_16,
    SFLOAT_16_16_16,
    SFLOAT_16_16_16_16,
    UINT_32,
    UINT_32_32,
    UINT_32_32_32,
    UINT_32_32_32_32,
    SINT_32,
    SINT_32_32,
    SINT_32_32_32,
    SINT_32_32_32_32,
    SFLOAT_32,
    SFLOAT_32_32,
    SFLOAT_32_32_32,
    SFLOAT_32_32_32_32,
    SRGBA_8_8_8,
    SRGBA_8_8_8_8,
    UFLOAT_11_11_10,
    UFLOAT_9_9_9_EXP_5,
    UNORM_10_10_10_2,
    UINT_10_10_10_2,
    SFLOAT_32_DEPTH,
    UNORM_16_DEPTH,
    SFLOAT_32_DEPTH_UINT_8,
    SRGB_DXT1,
    SRGB_DXT3,
    SRGB_DXT5,
    SNORM_DXT1,
    SNORM_DXT3,
    SNORM_DXT5,
}
impl TextureFormat {
    /// `to_gl_internal_format` (macro-expanded upstream; 0 = invalid).
    pub fn to_gl_internal_format(self) -> GlEnum {
        match self {
        Self::UNORM_8 => 0x8229,
        Self::UNORM_8_8 => 0x822B,
        Self::UNORM_8_8_8 => 0x8051,
        Self::UNORM_8_8_8_8 => 0x8058,
        Self::SNORM_8 => 0x8F94,
        Self::SNORM_8_8 => 0x8F95,
        Self::SNORM_8_8_8 => 0x8F96,
        Self::SNORM_8_8_8_8 => 0x8F97,
        Self::UINT_8 => 0x8232,
        Self::UINT_8_8 => 0x8238,
        Self::UINT_8_8_8 => 0x8D7D,
        Self::UINT_8_8_8_8 => 0x8D7C,
        Self::SINT_8 => 0x8231,
        Self::SINT_8_8 => 0x8237,
        Self::SINT_8_8_8 => 0x8D8F,
        Self::SINT_8_8_8_8 => 0x8D8E,
        Self::UNORM_16 => 0x822A,
        Self::UNORM_16_16 => 0x822C,
        Self::UNORM_16_16_16 => 0x8054,
        Self::UNORM_16_16_16_16 => 0x805B,
        Self::SNORM_16 => 0x8F98,
        Self::SNORM_16_16 => 0x8F99,
        Self::SNORM_16_16_16 => 0x8F9A,
        Self::SNORM_16_16_16_16 => 0x8F9B,
        Self::UINT_16 => 0x8234,
        Self::UINT_16_16 => 0x823A,
        Self::UINT_16_16_16 => 0x8D77,
        Self::UINT_16_16_16_16 => 0x8D76,
        Self::SINT_16 => 0x8233,
        Self::SINT_16_16 => 0x8239,
        Self::SINT_16_16_16 => 0x8D89,
        Self::SINT_16_16_16_16 => 0x8D88,
        Self::SFLOAT_16 => 0x822D,
        Self::SFLOAT_16_16 => 0x822F,
        Self::SFLOAT_16_16_16 => 0x881B,
        Self::SFLOAT_16_16_16_16 => 0x881A,
        Self::UINT_32 => 0x8236,
        Self::UINT_32_32 => 0x823C,
        Self::UINT_32_32_32 => 0x8D71,
        Self::UINT_32_32_32_32 => 0x8D70,
        Self::SINT_32 => 0x8235,
        Self::SINT_32_32 => 0x823B,
        Self::SINT_32_32_32 => 0x8D83,
        Self::SINT_32_32_32_32 => 0x8D82,
        Self::SFLOAT_32 => 0x822E,
        Self::SFLOAT_32_32 => 0x8230,
        Self::SFLOAT_32_32_32 => 0x8815,
        Self::SFLOAT_32_32_32_32 => 0x8814,
        Self::SRGBA_8_8_8 => 0x8C41,
        Self::SRGBA_8_8_8_8 => 0x8C43,
        Self::UFLOAT_11_11_10 => 0x8C3A,
        Self::UFLOAT_9_9_9_EXP_5 => 0x8C3D,
        Self::UNORM_10_10_10_2 => 0x8059,
        Self::UINT_10_10_10_2 => 0x906F,
        Self::SFLOAT_32_DEPTH => 0x8CAC,
        Self::UNORM_16_DEPTH => 0x81A5,
        Self::SFLOAT_32_DEPTH_UINT_8 => 0x8CAD,
        Self::SRGB_DXT1 => 0x8C4D,
        Self::SRGB_DXT3 => 0x8C4E,
        Self::SRGB_DXT5 => 0x8C4F,
        Self::SNORM_DXT1 => 0x83F1,
        Self::SNORM_DXT3 => 0x83F2,
        Self::SNORM_DXT5 => 0x83F3,
            Self::Invalid => 0,
        }
    }
    /// `to_gl_data_format`: pixel-data layout enum for uploads/reads.
    /// Note upstream returns plain RGB (not RGB_INTEGER) for 3-component
    /// integer formats, and the compressed enum for DXT formats.
    pub fn to_gl_data_format(self) -> GlEnum {
        match self {
        Self::UNORM_8 => GL_RED,
        Self::UNORM_8_8 => GL_RG,
        Self::UNORM_8_8_8 => GL_RGB,
        Self::UNORM_8_8_8_8 => GL_RGBA,
        Self::SNORM_8 => GL_RED,
        Self::SNORM_8_8 => GL_RG,
        Self::SNORM_8_8_8 => GL_RGB,
        Self::SNORM_8_8_8_8 => GL_RGBA,
        Self::UINT_8 => GL_RED_INTEGER,
        Self::UINT_8_8 => GL_RG_INTEGER,
        Self::UINT_8_8_8 => GL_RGB,
        Self::UINT_8_8_8_8 => GL_RGBA_INTEGER,
        Self::SINT_8 => GL_RED_INTEGER,
        Self::SINT_8_8 => GL_RG_INTEGER,
        Self::SINT_8_8_8 => GL_RGB,
        Self::SINT_8_8_8_8 => GL_RGBA_INTEGER,
        Self::UNORM_16 => GL_RED,
        Self::UNORM_16_16 => GL_RG,
        Self::UNORM_16_16_16 => GL_RGB,
        Self::UNORM_16_16_16_16 => GL_RGBA,
        Self::SNORM_16 => GL_RED,
        Self::SNORM_16_16 => GL_RG,
        Self::SNORM_16_16_16 => GL_RGB,
        Self::SNORM_16_16_16_16 => GL_RGBA,
        Self::UINT_16 => GL_RED_INTEGER,
        Self::UINT_16_16 => GL_RG_INTEGER,
        Self::UINT_16_16_16 => GL_RGB,
        Self::UINT_16_16_16_16 => GL_RGBA_INTEGER,
        Self::SINT_16 => GL_RED_INTEGER,
        Self::SINT_16_16 => GL_RG_INTEGER,
        Self::SINT_16_16_16 => GL_RGB,
        Self::SINT_16_16_16_16 => GL_RGBA_INTEGER,
        Self::SFLOAT_16 => GL_RED,
        Self::SFLOAT_16_16 => GL_RG,
        Self::SFLOAT_16_16_16 => GL_RGB,
        Self::SFLOAT_16_16_16_16 => GL_RGBA,
        Self::UINT_32 => GL_RED_INTEGER,
        Self::UINT_32_32 => GL_RG_INTEGER,
        Self::UINT_32_32_32 => GL_RGB,
        Self::UINT_32_32_32_32 => GL_RGBA_INTEGER,
        Self::SINT_32 => GL_RED_INTEGER,
        Self::SINT_32_32 => GL_RG_INTEGER,
        Self::SINT_32_32_32 => GL_RGB,
        Self::SINT_32_32_32_32 => GL_RGBA_INTEGER,
        Self::SFLOAT_32 => GL_RED,
        Self::SFLOAT_32_32 => GL_RG,
        Self::SFLOAT_32_32_32 => GL_RGB,
        Self::SFLOAT_32_32_32_32 => GL_RGBA,
        Self::SRGBA_8_8_8 => GL_RGB,
        Self::SRGBA_8_8_8_8 => GL_RGBA,
        Self::UFLOAT_11_11_10 => GL_RGB,
        Self::UFLOAT_9_9_9_EXP_5 => GL_RGB,
        Self::UNORM_10_10_10_2 => GL_RGBA,
        Self::UINT_10_10_10_2 => GL_RGBA,
        Self::SFLOAT_32_DEPTH => GL_DEPTH_COMPONENT,
        Self::UNORM_16_DEPTH => GL_DEPTH_COMPONENT,
        Self::SFLOAT_32_DEPTH_UINT_8 => GL_DEPTH_STENCIL,
        Self::SRGB_DXT1 => GL_SRGB_DXT1,
        Self::SRGB_DXT3 => GL_SRGB_DXT3,
        Self::SRGB_DXT5 => GL_SRGB_DXT5,
        Self::SNORM_DXT1 => GL_SNORM_DXT1,
        Self::SNORM_DXT3 => GL_SNORM_DXT3,
        Self::SNORM_DXT5 => GL_SNORM_DXT5,
            Self::Invalid => 0,
        }
    }
    pub fn is_compressed(self) -> bool {
        matches!(self, Self::SRGB_DXT1 | Self::SRGB_DXT3 | Self::SRGB_DXT5
                     | Self::SNORM_DXT1 | Self::SNORM_DXT3 | Self::SNORM_DXT5)
    }
    pub fn is_depth(self) -> bool {
        matches!(self, Self::SFLOAT_32_DEPTH | Self::UNORM_16_DEPTH
                     | Self::SFLOAT_32_DEPTH_UINT_8)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuTextureType {
    #[default] Tex1D, Tex1DArray, Tex2D, Tex2DArray, Tex3D, Cube, CubeArray, Buffer,
}
/// `to_gl_target`.
pub fn to_gl_target(t: GpuTextureType) -> GlEnum {
    match t {
        GpuTextureType::Tex1D => 0x0DE0,
        GpuTextureType::Tex1DArray => 0x8C18,
        GpuTextureType::Tex2D => 0x0DE1,
        GpuTextureType::Tex2DArray => 0x8C1A,
        GpuTextureType::Tex3D => 0x806F,
        GpuTextureType::Cube => 0x8513,
        GpuTextureType::CubeArray => 0x9009,
        GpuTextureType::Buffer => 0x8C2A,
    }
}
/// `to_gl_proxy` (buffer has no proxy; upstream asserts, returns 1D).
pub fn to_gl_proxy(t: GpuTextureType) -> GlEnum {
    match t {
        GpuTextureType::Tex1D => 0x8063,
        GpuTextureType::Tex1DArray => 0x8C19,
        GpuTextureType::Tex2D => 0x8064,
        GpuTextureType::Tex2DArray => 0x8C1B,
        GpuTextureType::Tex3D => 0x8060,
        GpuTextureType::Cube => 0x851B,
        GpuTextureType::CubeArray => 0x900B,
        GpuTextureType::Buffer => { debug_assert!(false); 0x0DE0 }
    }
}
/// `swizzle_to_gl`.
pub fn swizzle_to_gl(swizzle: u8) -> GlEnum {
    match swizzle {
        b'y' | b'g' => GL_GREEN,
        b'z' | b'b' => GL_BLUE,
        b'w' | b'a' => GL_ALPHA,
        b'0' => GL_ZERO,
        b'1' => GL_ONE,
        _ => GL_RED, // 'x' / 'r' / default
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuDataFormat {
    #[default] Float, Int, Uint, Ubyte, Uint248Deprecated,
    Rev2_10_10_10, Rev10_11_11, HalfFloat,
}
/// `to_gl(eGPUDataFormat)`.
pub fn data_format_to_gl(f: GpuDataFormat) -> GlEnum {
    match f {
        GpuDataFormat::Float => GL_FLOAT,
        GpuDataFormat::Int => GL_INT,
        GpuDataFormat::Uint => GL_UNSIGNED_INT,
        GpuDataFormat::Ubyte => GL_UNSIGNED_BYTE,
        GpuDataFormat::Uint248Deprecated => GL_UNSIGNED_INT_24_8,
        GpuDataFormat::Rev2_10_10_10 => GL_UNSIGNED_INT_2_10_10_10_REV,
        GpuDataFormat::Rev10_11_11 => GL_UNSIGNED_INT_10F_11F_11F_REV,
        GpuDataFormat::HalfFloat => GL_HALF_FLOAT,
    }
}
/// `channel_len_to_gl` (UNORM/float assumption, for `glReadPixels`).
pub fn channel_len_to_gl(channel_len: i32) -> GlEnum {
    match channel_len {
        1 => GL_RED, 2 => GL_RG, 3 => GL_RGB, 4 => GL_RGBA,
        _ => { debug_assert!(false, "wrong number of texture channels"); GL_RED }
    }
}

/// Declaration mirror of `GLTexture`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug)]
pub struct GlTextureDecl {
    pub target: GlEnum,
    pub tex_id: GlUint,
    pub framebuffer_mip: i32,
    pub is_bound: bool,
    pub is_bound_image: bool,
    pub has_pixels: bool,
    pub format: TextureFormat,
    pub tex_type: GpuTextureType,
    pub name: String,
}
impl GlTextureDecl {
    pub fn new(name: &str) -> Self {
        Self { target: u32::MAX, tex_id: 0, framebuffer_mip: -1, is_bound: false,
               is_bound_image: false, has_pixels: false,
               format: TextureFormat::Invalid, tex_type: GpuTextureType::Tex2D,
               name: name.into() }
    }
}
/// Declaration mirror of `GLPixelBuffer`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlPixelBufferDecl { pub gl_id: GlUint, pub size: usize }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_tables() {
        assert_eq!(TextureFormat::UNORM_8_8_8_8.to_gl_internal_format(), 0x8058);
        assert_eq!(TextureFormat::SFLOAT_32_32_32_32.to_gl_internal_format(), 0x8814);
        assert_eq!(TextureFormat::UINT_32.to_gl_internal_format(), 0x8236);
        assert_eq!(TextureFormat::UINT_32.to_gl_data_format(), GL_RED_INTEGER);
        assert_eq!(TextureFormat::SINT_32_32_32.to_gl_data_format(), GL_RGB);
        assert_eq!(TextureFormat::SFLOAT_32_DEPTH_UINT_8.to_gl_data_format(), GL_DEPTH_STENCIL);
        assert_eq!(TextureFormat::Invalid.to_gl_internal_format(), 0);
        assert!(TextureFormat::SRGB_DXT5.is_compressed());
    }
    #[test]
    fn targets_swizzle_channels() {
        assert_eq!(to_gl_target(GpuTextureType::Cube), 0x8513);
        assert_eq!(to_gl_proxy(GpuTextureType::Tex2D), 0x8064);
        assert_eq!(swizzle_to_gl(b'a'), GL_ALPHA);
        assert_eq!(swizzle_to_gl(b'0'), GL_ZERO);
        assert_eq!(channel_len_to_gl(3), GL_RGB);
        assert_eq!(SAMPLERS_CACHE_COUNT, 384);
    }
}
