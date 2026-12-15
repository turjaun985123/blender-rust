//! Rust mirror of `source/blender/gpu/opengl/gl_texture.cc`.
//! Upload conversion (unpack / half-float / int16), sampler cache,
//! proxy check, feedback-loop check and pixel buffers over stand-ins;
//! GL calls recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_texture.cc";
pub const ORIGINAL_LINES: u32 = 932;
pub const STATUS: &str =
    "written-partial: real GL texture storage/upload/readback and framebuffer-clear path replaced by recorded actions and supplied data";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_TEXTURE: GlEnum = 0x1702;
pub const GL_SAMPLER: GlEnum = 0x82E6;
pub const GL_TEXTURE_MIN_FILTER: GlEnum = 0x2801;
pub const GL_TEXTURE_MAG_FILTER: GlEnum = 0x2800;
pub const GL_TEXTURE_WRAP_S: GlEnum = 0x2802;
pub const GL_TEXTURE_WRAP_T: GlEnum = 0x2803;
pub const GL_TEXTURE_WRAP_R: GlEnum = 0x8072;
pub const GL_TEXTURE_SWIZZLE_RGBA: GlEnum = 0x8E46;
pub const GL_TEXTURE_BASE_LEVEL: GlEnum = 0x813C;
pub const GL_TEXTURE_MAX_LEVEL: GlEnum = 0x813D;
pub const GL_TEXTURE_WIDTH: GlEnum = 0x1000;
pub const GL_DEPTH_STENCIL_TEXTURE_MODE: GlEnum = 0x90EA;
pub const GL_STENCIL_INDEX: GlEnum = 0x1901;
pub const GL_DEPTH_COMPONENT: GlEnum = 0x1902;
pub const GL_NEAREST: GlEnum = 0x2600;
pub const GL_LINEAR: GlEnum = 0x2601;
pub const GL_NEAREST_MIPMAP_LINEAR: GlEnum = 0x2702;
pub const GL_LINEAR_MIPMAP_NEAREST: GlEnum = 0x2701;
pub const GL_LINEAR_MIPMAP_LINEAR: GlEnum = 0x2703;
pub const GL_CLAMP_TO_EDGE: GlEnum = 0x812F;
pub const GL_CLAMP_TO_BORDER: GlEnum = 0x812D;
pub const GL_REPEAT: GlEnum = 0x2901;
pub const GL_MIRRORED_REPEAT: GlEnum = 0x8370;
pub const GL_TEXTURE_COMPARE_MODE: GlEnum = 0x884C;
pub const GL_TEXTURE_COMPARE_FUNC: GlEnum = 0x884D;
pub const GL_COMPARE_REF_TO_TEXTURE: GlEnum = 0x884E;
pub const GL_LEQUAL: GlEnum = 0x0203;
pub const GL_TEXTURE_MAX_ANISOTROPY: GlEnum = 0x84FE;
pub const GL_PIXEL_UNPACK_BUFFER: GlEnum = 0x88EC;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_WRITE_ONLY: GlEnum = 0x88B9;
pub const GL_FLOAT: GlEnum = 0x1406;
pub const GL_HALF_FLOAT: GlEnum = 0x140B;
pub const GL_SHORT: GlEnum = 0x1402;
pub const GL_TEXTURE_CUBE_MAP_POSITIVE_X: GlEnum = 0x8515;
pub const SAMPLER_EXTEND_MODES: usize = 4;
pub const SAMPLER_FILTERING_TYPES: usize = 24;
pub const SAMPLER_CUSTOM_TYPES: usize = 2;
pub const FILTER_LINEAR: u32 = 1 << 0;
pub const FILTER_MIPMAP: u32 = 1 << 1;
pub const FILTER_ANISOTROPIC_MASK: u32 = 0b1111 << 2;
/// Parallel conversion chunk (elements) upstream.
pub const CONVERSION_CHUNK: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureType { #[default] Tex1D, Tex1DArray, Tex2D, Tex2DArray, Tex3D, Cube, CubeArray, Buffer }
impl TextureType {
    pub fn dimensions(self) -> u32 {
        match self {
            Self::Tex1D | Self::Tex1DArray | Self::Buffer => 1,
            Self::Tex2D | Self::Tex2DArray | Self::Cube | Self::CubeArray => 2,
            Self::Tex3D => 3,
        }
    }
    pub fn is_array(self) -> bool {
        matches!(self, Self::Tex1DArray | Self::Tex2DArray | Self::CubeArray)
    }
    pub fn target(self) -> GlEnum {
        match self {
            Self::Tex1D => 0x0DE0, Self::Tex1DArray => 0x8C18, Self::Tex2D => 0x0DE1,
            Self::Tex2DArray => 0x8C1A, Self::Tex3D => 0x806F, Self::Cube => 0x8513,
            Self::CubeArray => 0x9009, Self::Buffer => 0x8C2A,
        }
    }
    pub fn proxy(self) -> GlEnum {
        match self {
            Self::Tex1D => 0x8063, Self::Tex1DArray => 0x8C19, Self::Tex2D => 0x8064,
            Self::Tex2DArray => 0x8C1B, Self::Tex3D => 0x8060, Self::Cube => 0x851B,
            Self::CubeArray => 0x900B, Self::Buffer => 0x0DE0,
        }
    }
}

/// Format traits the .cc branches on (stand-in for TextureFormat+flags).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormatInfo {
    pub internal_format: GlEnum,
    pub data_format: GlEnum,
    pub component_len: u32,
    pub byte_size: u32,
    pub block_size: u32,
    pub compressed: bool,
    pub depth: bool,
    pub half_float: bool,
    pub half_integer: bool,
    pub depth_stencil: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataFormat { #[default] Float, Int, Uint, Ubyte, HalfFloat }
impl DataFormat {
    pub fn to_gl(self) -> GlEnum {
        match self { Self::Float => GL_FLOAT, Self::Int => 0x1404, Self::Uint => 0x1405,
                     Self::Ubyte => 0x1401, Self::HalfFloat => GL_HALF_FLOAT }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GlAction {
    GenTextures { tex: GlUint },
    TextureFree { tex: GlUint },
    FramebufferFree,
    TextureUnbind,
    ImageUnbind,
    TextureBindTemp { target: GlEnum, tex: GlUint },
    TexStorage { dims: u32, target: GlEnum, mips: i32, internal: GlEnum, extent: [i32; 3] },
    TextureBuffer { tex: GlUint, internal: GlEnum, vbo: GlUint, dsa: bool },
    TextureView { tex: GlUint, target: GlEnum, src: GlUint, internal: GlEnum,
                  mip_min: i32, mips: i32, layer_start: i32, layer_count: i32 },
    TexParameterI { tex: GlUint, target: GlEnum, pname: GlEnum, value: i32, dsa: bool },
    TexParameterIv { tex: GlUint, target: GlEnum, pname: GlEnum, values: [i32; 4], dsa: bool },
    ObjectLabel { kind: GlEnum, id: GlUint, name: String },
    SubImage { dims: u32, target: GlEnum, tex: GlUint, mip: i32, offset: [i32; 3],
               extent: [i32; 3], format: GlEnum, ty: GlEnum, byte_len: usize, dsa: bool },
    CompressedSubImage { dims: u32, target: GlEnum, tex: GlUint, mip: i32,
                         offset: [i32; 3], extent: [i32; 3], format: GlEnum,
                         size: usize, dsa: bool },
    RaiseGlError { message: String },
    BindBuffer { target: GlEnum, id: GlUint },
    GenerateMipmap { tex: GlUint, target: GlEnum, dsa: bool },
    FramebufferClearAttachment { mip: i32 },
    FramebufferBind { prev: bool },
    CopyImageSubData { src: GlUint, src_target: GlEnum, src_mip: i32, src_pos: [i32; 3],
                       dst: GlUint, dst_target: GlEnum, dst_mip: i32, dst_pos: [i32; 3],
                       extent: [i32; 3] },
    GetTextureSubImage { tex: GlUint, mip: i32, pos: [i32; 3], extent: [i32; 3],
                         format: GlEnum, ty: GlEnum, size: usize },
    GenSamplers { count: usize, first: GlUint },
    DeleteSamplers { count: usize },
    SamplerParameterI { sampler: GlUint, pname: GlEnum, value: i32 },
    SamplerParameterF { sampler: GlUint, pname: GlEnum, value: f32 },
    ProxyTexImage { dims: u32, proxy: GlEnum, mip: i32, internal: GlEnum,
                    extent: [i32; 3], format: GlEnum, ty: GlEnum, compressed_size: Option<usize> },
    GenBuffers { id: GlUint },
    DeleteBuffers { id: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    MapBuffer { target: GlEnum, access: GlEnum },
    UnmapBuffer { target: GlEnum },
}

/// Context capabilities the .cc branches on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Caps {
    pub direct_state_access: bool,
    pub anisotropic_support: bool,
    pub max_anisotropy: f32,
    pub stencil_texturing: bool,
}

/// Float -> half, finite-clamped (upstream avoids Inf/NaN for parity).
pub fn float_to_half_finite(v: f32) -> u16 {
    let v = if v.is_nan() { 0.0 } else { v.clamp(-65504.0, 65504.0) };
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32 - 112;
    let frac = bits & 0x7F_FFFF;
    if exp >= 31 { return sign | 0x7BFF; } // clamped finite max-ish
    if exp <= 0 {
        if exp < -10 { return sign; }
        let m = frac | 0x80_0000;
        let shift = (14 - exp) as u32;
        let mut half = (m >> shift) as u16;
        if m >> (shift - 1) & 1 != 0 { half += 1; }
        return sign | half;
    }
    let mut half = sign | ((exp as u16) << 10) | (frac >> 13) as u16;
    if frac & 0x1000 != 0 { half += 1; } // round to nearest-ish
    half
}

/// `GLTexture`.
#[derive(Clone, Debug)]
pub struct GlTexture {
    pub name: String,
    target: GlEnum,
    tex_id: GlUint,
    pub tex_type: TextureType,
    pub format: FormatInfo,
    pub extent: [i32; 3],
    pub mipmaps: i32,
    pub mip_min: i32,
    pub mip_max: i32,
    pub view_layer_start: i32,
    pub layer_count: i32,
    framebuffer_mip: i32,
    has_framebuffer: bool,
    pub is_bound: bool,
    pub is_bound_image: bool,
    has_pixels: bool,
    pub actions: Vec<GlAction>,
}
impl GlTexture {
    pub fn new(name: &str, tex_type: TextureType, format: FormatInfo,
               extent: [i32; 3], mipmaps: i32, next_id: &mut dyn FnMut() -> GlUint) -> Self {
        let tex_id = next_id();
        Self { name: name.into(), target: 0, tex_id, tex_type, format, extent,
               mipmaps, mip_min: 0, mip_max: 0, view_layer_start: 0, layer_count: 1,
               framebuffer_mip: -1, has_framebuffer: false, is_bound: false,
               is_bound_image: false, has_pixels: false,
               actions: vec![GlAction::GenTextures { tex: tex_id }] }
    }
    pub fn tex_id(&self) -> GlUint { self.tex_id }
    pub fn target(&self) -> GlEnum { self.target }
    pub fn has_pixels(&self) -> bool { self.has_pixels }
    pub fn dimensions(&self) -> u32 { self.tex_type.dimensions() }
    pub fn mip_size(&self, mip: i32) -> [i32; 3] {
        self.extent.map(|e| (e >> mip).max(if e > 0 { 1 } else { 0 }))
    }
    /// Destructor: helper framebuffer, unbind, deferred free.
    pub fn destroy(&mut self, has_context: bool) {
        if self.has_framebuffer {
            self.actions.push(GlAction::FramebufferFree);
            self.has_framebuffer = false;
        }
        if has_context && (self.is_bound || self.is_bound_image) {
            self.actions.push(GlAction::TextureUnbind);
            self.actions.push(GlAction::ImageUnbind);
        }
        self.actions.push(GlAction::TextureFree { tex: self.tex_id });
    }
    fn bind_temp(&mut self) {
        self.actions.push(GlAction::TextureBindTemp { target: self.target, tex: self.tex_id });
    }
    fn label(&mut self) {
        self.actions.push(GlAction::ObjectLabel {
            kind: GL_TEXTURE, id: self.tex_id, name: self.name.clone() });
    }

    /// `init_internal()`: proxy check, immutable storage, nearest filter.
    pub fn init_internal(&mut self, caps: Caps, limits: ProxyLimits,
                         proxy_width: i32) -> bool {
        self.target = self.tex_type.target();
        self.bind_temp();
        if !self.proxy_check(0, limits, proxy_width) { return false; }
        let dims = if self.tex_type == TextureType::Cube { 2 } else { self.dimensions() };
        self.actions.push(GlAction::TexStorage { dims, target: self.target,
            mips: self.mipmaps, internal: self.format.internal_format, extent: self.extent });
        self.mip_range_set(0, self.mipmaps - 1, caps);
        self.actions.push(GlAction::TexParameterI { tex: self.tex_id, target: self.target,
            pname: GL_TEXTURE_MIN_FILTER, value: GL_NEAREST as i32,
            dsa: caps.direct_state_access });
        self.label();
        true
    }
    /// `init_internal(VertBuf*)`: buffer texture.
    pub fn init_from_vertbuf(&mut self, vbo_id: GlUint, caps: Caps) -> bool {
        self.target = self.tex_type.target();
        self.bind_temp();
        self.actions.push(GlAction::TextureBuffer { tex: self.tex_id,
            internal: self.format.internal_format, vbo: vbo_id,
            dsa: caps.direct_state_access });
        self.label();
        true
    }
    /// `init_internal(Texture*, use_stencil)`: texture view.
    pub fn init_view(&mut self, src_tex: GlUint, use_stencil: bool, caps: Caps) -> bool {
        self.target = self.tex_type.target();
        self.actions.push(GlAction::TextureView { tex: self.tex_id, target: self.target,
            src: src_tex, internal: self.format.internal_format, mip_min: self.mip_min,
            mips: self.mipmaps, layer_start: self.view_layer_start,
            layer_count: self.layer_count });
        self.label();
        if self.format.depth_stencil {
            self.stencil_texture_mode_set(use_stencil, caps);
        }
        true
    }

    fn compressed_size(&self, extent: [i32; 3]) -> usize {
        ((extent[0] + 3) / 4) as usize * ((extent[1] + 3) / 4) as usize
            * self.format.block_size as usize
    }
    fn sub_image(&mut self, mip: i32, offset: [i32; 3], extent: [i32; 3],
                 gl_format: GlEnum, gl_type: GlEnum, byte_len: usize, dsa: bool) {
        if self.format.compressed {
            let size = self.compressed_size(extent);
            self.actions.push(GlAction::CompressedSubImage { dims: self.dimensions(),
                target: self.target, tex: self.tex_id, mip, offset, extent,
                format: gl_format, size, dsa });
        } else {
            self.actions.push(GlAction::SubImage { dims: self.dimensions(),
                target: self.target, tex: self.tex_id, mip, offset, extent,
                format: gl_format, ty: gl_type, byte_len, dsa });
        }
        self.has_pixels = true;
    }

    /// `update_sub` with CPU data. Applies, in order: row unpack gather,
    /// float->half conversion, int32->int16 conversion; then DSA upload
    /// (except cubemaps, which go face by face). Returns the converted
    /// byte payload actually uploaded.
    #[allow(clippy::too_many_arguments)]
    pub fn update_sub(&mut self, mip: i32, offset: [i32; 3], extent: [i32; 3],
                      data_format: DataFormat, data: &[u8], unpack_row_length: u32,
                      caps: Caps) -> Vec<u8> {
        if mip >= self.mipmaps {
            self.actions.push(GlAction::RaiseGlError { message:
                "Updating a miplvl on a texture too small to have this many levels.".into() });
            return Vec::new();
        }
        let bytes_per_pixel = |fmt: DataFormat| -> usize {
            // to_bytesize(format, type) stand-in via component size.
            let comp = match fmt { DataFormat::Float | DataFormat::Int | DataFormat::Uint => 4,
                                   DataFormat::HalfFloat => 2, DataFormat::Ubyte => 1 };
            comp * self.format.component_len.max(1) as usize
        };
        let mut payload: Vec<u8> = data.to_vec();
        let do_unpack = unpack_row_length != 0 && unpack_row_length as i32 != extent[0];
        if do_unpack {
            debug_assert!(!self.format.compressed);
            debug_assert!(extent[2] <= 1);
            let bpp = bytes_per_pixel(data_format);
            let src_stride = unpack_row_length as usize * bpp;
            let dst_stride = extent[0].max(1) as usize * bpp;
            let rows = extent[1].max(1) as usize;
            let mut gathered = vec![0u8; dst_stride * rows * extent[2].max(1) as usize];
            for y in 0..rows {
                let src = &payload[y * src_stride..y * src_stride + dst_stride];
                gathered[y * dst_stride..(y + 1) * dst_stride].copy_from_slice(src);
            }
            payload = gathered;
        }
        let mut gl_type = data_format.to_gl();
        let pixel_count = extent.iter().map(|e| (*e).max(1) as usize).product::<usize>();
        let total = self.format.component_len.max(1) as usize * pixel_count;
        if data_format == DataFormat::Float && self.format.half_float {
            let mut out = Vec::with_capacity(total * 2);
            for chunk in payload.chunks(CONVERSION_CHUNK * 4) {
                for f in chunk.chunks_exact(4) {
                    let v = f32::from_le_bytes(f.try_into().unwrap());
                    out.extend_from_slice(&float_to_half_finite(v).to_le_bytes());
                }
            }
            payload = out;
            gl_type = GL_HALF_FLOAT;
        }
        if data_format == DataFormat::Int && self.format.half_integer {
            let mut out = Vec::with_capacity(total * 2);
            for chunk in payload.chunks(CONVERSION_CHUNK * 4) {
                for i in chunk.chunks_exact(4) {
                    let v = i32::from_le_bytes(i.try_into().unwrap()) as i16;
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            payload = out;
            gl_type = GL_SHORT;
        }
        let gl_format = self.format.data_format;
        if caps.direct_state_access && self.tex_type != TextureType::Cube {
            self.sub_image(mip, offset, extent, gl_format, gl_type, payload.len(), true);
            return payload;
        }
        self.bind_temp();
        if self.tex_type == TextureType::Cube {
            for i in 0..extent[2] {
                let face = GL_TEXTURE_CUBE_MAP_POSITIVE_X + (offset[2] + i) as u32;
                self.actions.push(GlAction::SubImage { dims: 2, target: face,
                    tex: self.tex_id, mip, offset, extent, format: gl_format,
                    ty: gl_type, byte_len: payload.len(), dsa: false });
            }
            self.has_pixels = true;
        } else {
            self.sub_image(mip, offset, extent, gl_format, gl_type, payload.len(), false);
        }
        payload
    }

    /// `update_sub` from a pixel buffer (mip 0, null data pointer).
    pub fn update_sub_pixbuf(&mut self, offset: [i32; 3], extent: [i32; 3],
                             data_format: DataFormat, pixbuf_handle: GlUint) {
        self.bind_temp();
        self.actions.push(GlAction::BindBuffer {
            target: GL_PIXEL_UNPACK_BUFFER, id: pixbuf_handle });
        self.actions.push(GlAction::SubImage { dims: self.dimensions(),
            target: self.target, tex: self.tex_id, mip: 0, offset, extent,
            format: self.format.data_format, ty: data_format.to_gl(),
            byte_len: 0, dsa: false });
        self.actions.push(GlAction::BindBuffer { target: GL_PIXEL_UNPACK_BUFFER, id: 0 });
    }

    /// `generate_mipmap`: skipped for compressed and depth textures.
    pub fn generate_mipmap(&mut self, caps: Caps) {
        if self.format.compressed || self.format.depth { return; }
        if !caps.direct_state_access { self.bind_temp(); }
        self.actions.push(GlAction::GenerateMipmap {
            tex: self.tex_id, target: self.target, dsa: caps.direct_state_access });
    }

    /// `clear`: per-mip framebuffer clear in reverse mip order (never
    /// `glClearTexImage`; see upstream driver note), restoring previous.
    pub fn clear(&mut self) {
        for mip in (0..self.mipmaps).rev() {
            self.framebuffer_get(mip);
            self.actions.push(GlAction::FramebufferBind { prev: false });
            self.actions.push(GlAction::FramebufferClearAttachment { mip });
        }
        self.actions.push(GlAction::FramebufferBind { prev: true });
    }

    /// `copy_to`: parent textures used for views; sRGB<->UNORM allowed.
    pub fn copy_to(&mut self, dst: &GlTexture, mip_levels: std::ops::Range<i32>,
                   src_parent: Option<(GlUint, GlEnum)>,
                   dst_parent: Option<(GlUint, GlEnum)>) {
        debug_assert_eq!(self.extent[0], dst.extent[0]);
        debug_assert_eq!(self.extent[1].max(1), dst.extent[1].max(1));
        debug_assert_eq!(self.extent[2].max(1), dst.extent[2].max(1));
        let (src_id, src_target) = src_parent.unwrap_or((self.tex_id, self.target));
        let (dst_id, dst_target) = dst_parent.unwrap_or((dst.tex_id, dst.target));
        for mip in mip_levels {
            let mut extent = [1, 1, 1];
            let size = self.mip_size(mip);
            for i in 0..3 { if size[i] != 0 { extent[i] = size[i]; } }
            let src_is_1d = self.tex_type == TextureType::Tex1D
                || self.tex_type == TextureType::Tex1DArray;
            let dst_is_1d = dst.tex_type == TextureType::Tex1D
                || dst.tex_type == TextureType::Tex1DArray;
            self.actions.push(GlAction::CopyImageSubData {
                src: src_id, src_target, src_mip: mip + self.mip_min,
                src_pos: [0, if src_is_1d { self.view_layer_start } else { 0 },
                          if src_is_1d { 0 } else { self.view_layer_start }],
                dst: dst_id, dst_target, dst_mip: mip + dst.mip_min,
                dst_pos: [0, if dst_is_1d { dst.view_layer_start } else { 0 },
                          if dst_is_1d { 0 } else { dst.view_layer_start }],
                extent });
        }
        self.has_pixels = true;
    }

    /// `read`: view reads go through the source texture when formats match.
    pub fn read(&mut self, mip: i32, data_format: DataFormat, read_size: usize,
                view_source: Option<GlUint>) {
        debug_assert!(!self.format.compressed);
        debug_assert!(mip <= self.mipmaps || mip == 0);
        let extent = self.mip_size(mip);
        let is_1d = matches!(self.tex_type, TextureType::Tex1D | TextureType::Tex1DArray);
        if let Some(src) = view_source {
            self.actions.push(GlAction::GetTextureSubImage { tex: src,
                mip: mip + self.mip_min,
                pos: [0, if is_1d { self.view_layer_start } else { 0 },
                      if is_1d { 0 } else { self.view_layer_start }],
                extent, format: self.format.data_format, ty: data_format.to_gl(),
                size: read_size });
        } else {
            self.actions.push(GlAction::GetTextureSubImage { tex: self.tex_id, mip,
                pos: [0, 0, 0], extent, format: self.format.data_format,
                ty: data_format.to_gl(), size: read_size });
        }
    }

    pub fn swizzle_set(&mut self, swizzle: [u8; 4], caps: Caps) {
        let values = swizzle.map(|c| match c {
            b'y' | b'g' => 0x1904, b'z' | b'b' => 0x1905, b'w' | b'a' => 0x1906,
            b'0' => 0, b'1' => 1, _ => 0x1903,
        });
        if !caps.direct_state_access { self.bind_temp(); }
        self.actions.push(GlAction::TexParameterIv { tex: self.tex_id,
            target: self.target, pname: GL_TEXTURE_SWIZZLE_RGBA, values,
            dsa: caps.direct_state_access });
    }
    pub fn stencil_texture_mode_set(&mut self, use_stencil: bool, caps: Caps) {
        debug_assert!(caps.stencil_texturing);
        if !caps.direct_state_access { self.bind_temp(); }
        self.actions.push(GlAction::TexParameterI { tex: self.tex_id,
            target: self.target, pname: GL_DEPTH_STENCIL_TEXTURE_MODE,
            value: if use_stencil { GL_STENCIL_INDEX } else { GL_DEPTH_COMPONENT } as i32,
            dsa: caps.direct_state_access });
    }
    pub fn mip_range_set(&mut self, min: i32, max: i32, caps: Caps) {
        debug_assert!(min <= max && min >= 0 && max <= self.mipmaps);
        self.mip_min = min;
        self.mip_max = max;
        if !caps.direct_state_access { self.bind_temp(); }
        for (pname, value) in [(GL_TEXTURE_BASE_LEVEL, min), (GL_TEXTURE_MAX_LEVEL, max)] {
            self.actions.push(GlAction::TexParameterI { tex: self.tex_id,
                target: self.target, pname, value, dsa: caps.direct_state_access });
        }
    }
    /// `framebuffer_get`: helper FBO, recreated on context change.
    pub fn framebuffer_get(&mut self, mip: i32) {
        debug_assert!(!matches!(self.tex_type, TextureType::Tex1D | TextureType::Tex1DArray));
        if self.has_framebuffer && self.framebuffer_mip != mip {
            self.framebuffer_mip = mip;
        }
        if !self.has_framebuffer {
            self.has_framebuffer = true;
            self.framebuffer_mip = mip;
            self.has_pixels = true;
        }
    }

    /// `proxy_check`: manual limit validation first; AMD/Nvidia-macOS
    /// faulty proxy drivers skip the GL proxy query.
    pub fn proxy_check(&mut self, mip: i32, limits: ProxyLimits, proxy_width: i32) -> bool {
        let size = self.mip_size(mip);
        if self.tex_type.is_array() && self.layer_count > limits.max_layers {
            return false;
        }
        let base = match self.tex_type {
            TextureType::Tex1DArray => TextureType::Tex1D,
            TextureType::Tex2DArray => TextureType::Tex2D,
            TextureType::CubeArray => TextureType::Cube,
            t => t,
        };
        match base {
            TextureType::Tex3D => {
                if size.iter().any(|s| *s > limits.max_3d_size) { return false; }
            }
            TextureType::Tex2D => {
                if size[0] > limits.max_size || size[1] > limits.max_size { return false; }
            }
            TextureType::Tex1D => if size[0] > limits.max_size { return false; },
            TextureType::Cube => if size[0] > limits.max_cube_size { return false; },
            _ => {}
        }
        if limits.faulty_proxy_driver { return true; }
        let dims = if self.tex_type == TextureType::Cube { 2 } else { self.dimensions() };
        self.actions.push(GlAction::ProxyTexImage { dims, proxy: self.tex_type.proxy(),
            mip, internal: self.format.internal_format, extent: size,
            format: self.format.data_format,
            ty: DataFormat::Ubyte.to_gl(),
            compressed_size: if self.format.compressed {
                Some(self.compressed_size(size))
            } else { None } });
        proxy_width > 0
    }

    /// `check_feedback_loop`: error when the bound mip is attached to
    /// the active framebuffer (and not texture-barrier detached).
    pub fn check_feedback_loop(&mut self, is_compute_shader: bool,
                               attached: Option<(i32, bool, String, String)>) {
        if is_compute_shader { return; }
        if let Some((mip, detached_read, tex_name, fb_name)) = attached {
            if mip <= self.mip_max && mip >= self.mip_min && !detached_read {
                self.actions.push(GlAction::RaiseGlError { message: format!(
                    "Feedback loop: Trying to bind a texture ({tex_name}) with mip range {}-{} but mip {mip} is attached to the active framebuffer ({fb_name})",
                    self.mip_min, self.mip_max) });
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ProxyLimits {
    pub max_size: i32, pub max_3d_size: i32, pub max_cube_size: i32,
    pub max_layers: i32, pub faulty_proxy_driver: bool,
}
impl Default for ProxyLimits {
    fn default() -> Self { Self { max_size: 16384, max_3d_size: 2048,
        max_cube_size: 16384, max_layers: 2048, faulty_proxy_driver: false } }
}

/// Extend mode -> GL wrap enum.
pub fn extend_to_gl(mode: u32) -> GlEnum {
    match mode { 0 => GL_CLAMP_TO_EDGE, 1 => GL_REPEAT, 2 => GL_MIRRORED_REPEAT,
                 3 => GL_CLAMP_TO_BORDER, _ => GL_CLAMP_TO_EDGE }
}
pub fn anisotropic_samples(filtering: u32) -> f32 {
    match filtering & FILTER_ANISOTROPIC_MASK {
        x if x == 2 << 2 => 2.0,
        x if x == 3 << 2 => 4.0,
        x if x == 4 << 2 => 8.0,
        x if x == 5 << 2 => 16.0,
        _ => 1.0,
    }
}

/// Sampler object cache: `[extend_yz][extend_x][filtering]` + custom.
#[derive(Clone, Debug)]
pub struct SamplerCache {
    pub cache: [[[GlUint; SAMPLER_FILTERING_TYPES]; SAMPLER_EXTEND_MODES]; SAMPLER_EXTEND_MODES],
    pub custom: [GlUint; SAMPLER_CUSTOM_TYPES],
    pub actions: Vec<GlAction>,
}
impl Default for SamplerCache {
    fn default() -> Self {
        Self { cache: [[[0; SAMPLER_FILTERING_TYPES]; SAMPLER_EXTEND_MODES]; SAMPLER_EXTEND_MODES],
               custom: [0; SAMPLER_CUSTOM_TYPES], actions: Vec::new() }
    }
}
impl SamplerCache {
    /// `samplers_init`: pre-generate every combination + compare/icon.
    pub fn init(&mut self, caps: Caps, next_id: &mut dyn FnMut() -> GlUint) {
        let count = SAMPLER_EXTEND_MODES * SAMPLER_EXTEND_MODES * SAMPLER_FILTERING_TYPES;
        self.actions.push(GlAction::GenSamplers { count, first: next_id() });
        for yz in 0..SAMPLER_EXTEND_MODES {
            for x in 0..SAMPLER_EXTEND_MODES {
                for filtering in 0..SAMPLER_FILTERING_TYPES {
                    let sampler = next_id();
                    self.cache[yz][x][filtering] = sampler;
                    let f = filtering as u32;
                    let mag = if f & FILTER_LINEAR != 0 { GL_LINEAR } else { GL_NEAREST };
                    let min = if f & FILTER_LINEAR != 0 {
                        if f & FILTER_MIPMAP != 0 { GL_LINEAR_MIPMAP_LINEAR } else { GL_LINEAR }
                    } else if f & FILTER_MIPMAP != 0 {
                        GL_NEAREST_MIPMAP_LINEAR
                    } else { GL_NEAREST };
                    for (pname, value) in [
                        (GL_TEXTURE_WRAP_S, extend_to_gl(x as u32)),
                        (GL_TEXTURE_WRAP_T, extend_to_gl(yz as u32)),
                        (GL_TEXTURE_WRAP_R, extend_to_gl(yz as u32)),
                        (GL_TEXTURE_MIN_FILTER, min),
                        (GL_TEXTURE_MAG_FILTER, mag),
                    ] {
                        self.actions.push(GlAction::SamplerParameterI {
                            sampler, pname, value: value as i32 });
                    }
                    if caps.anisotropic_support && f & FILTER_MIPMAP != 0
                        && f & FILTER_ANISOTROPIC_MASK != 0 {
                        self.actions.push(GlAction::SamplerParameterF { sampler,
                            pname: GL_TEXTURE_MAX_ANISOTROPY,
                            value: anisotropic_samples(f).min(caps.max_anisotropy) });
                    }
                    self.actions.push(GlAction::ObjectLabel { kind: GL_SAMPLER,
                        id: sampler, name: format!("sampler_{yz}_{x}_{filtering}") });
                }
            }
        }
        self.actions.push(GlAction::GenSamplers { count: SAMPLER_CUSTOM_TYPES, first: next_id() });
        // Compare sampler for depth textures.
        let compare = next_id();
        self.custom[0] = compare;
        for (pname, value) in [
            (GL_TEXTURE_MIN_FILTER, GL_LINEAR), (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE), (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
            (GL_TEXTURE_WRAP_R, GL_CLAMP_TO_EDGE),
            (GL_TEXTURE_COMPARE_MODE, GL_COMPARE_REF_TO_TEXTURE),
            (GL_TEXTURE_COMPARE_FUNC, GL_LEQUAL),
        ] {
            self.actions.push(GlAction::SamplerParameterI {
                sampler: compare, pname, value: value as i32 });
        }
        self.actions.push(GlAction::ObjectLabel {
            kind: GL_SAMPLER, id: compare, name: "compare".into() });
        // Icon sampler (sampled with -0.5 LOD bias in shader).
        let icon = next_id();
        self.custom[1] = icon;
        for (pname, value) in [(GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_NEAREST),
                               (GL_TEXTURE_MAG_FILTER, GL_LINEAR)] {
            self.actions.push(GlAction::SamplerParameterI {
                sampler: icon, pname, value: value as i32 });
        }
        self.actions.push(GlAction::ObjectLabel {
            kind: GL_SAMPLER, id: icon, name: "icons".into() });
    }
    pub fn free(&mut self) {
        self.actions.push(GlAction::DeleteSamplers {
            count: SAMPLER_EXTEND_MODES * SAMPLER_EXTEND_MODES * SAMPLER_FILTERING_TYPES });
        self.actions.push(GlAction::DeleteSamplers { count: SAMPLER_CUSTOM_TYPES });
    }
    /// `get_sampler`: custom type, or cache lookup.
    pub fn get_sampler(&self, custom: Option<usize>, extend_x: usize,
                       extend_yz: usize, filtering: usize) -> GlUint {
        if let Some(c) = custom { return self.custom[c]; }
        self.cache[extend_yz][extend_x][filtering]
    }
}

/// `GLPixelBuffer`.
#[derive(Clone, Debug)]
pub struct GlPixelBuffer {
    gl_id: GlUint,
    size: usize,
    mapped: Vec<u8>,
    pub actions: Vec<GlAction>,
}
impl GlPixelBuffer {
    pub fn new(size: usize, next_id: &mut dyn FnMut() -> GlUint) -> Self {
        let gl_id = next_id();
        let mut actions = vec![GlAction::GenBuffers { id: gl_id }];
        if gl_id != 0 {
            let alloc = size.max(32); // non-zero backing storage
            actions.push(GlAction::BindBuffer { target: GL_PIXEL_UNPACK_BUFFER, id: gl_id });
            actions.push(GlAction::BufferData { target: GL_PIXEL_UNPACK_BUFFER,
                size: alloc, usage: GL_DYNAMIC_DRAW });
            actions.push(GlAction::BindBuffer { target: GL_PIXEL_UNPACK_BUFFER, id: 0 });
        }
        Self { gl_id, size, mapped: vec![0; size.max(32)], actions }
    }
    pub fn destroy(&mut self) {
        if self.gl_id != 0 {
            self.actions.push(GlAction::DeleteBuffers { id: self.gl_id });
        }
    }
    pub fn map(&mut self) -> Option<&mut [u8]> {
        if self.gl_id == 0 { return None; }
        self.actions.push(GlAction::BindBuffer { target: GL_PIXEL_UNPACK_BUFFER, id: self.gl_id });
        self.actions.push(GlAction::MapBuffer {
            target: GL_PIXEL_UNPACK_BUFFER, access: GL_WRITE_ONLY });
        Some(&mut self.mapped)
    }
    pub fn unmap(&mut self) {
        self.actions.push(GlAction::UnmapBuffer { target: GL_PIXEL_UNPACK_BUFFER });
        self.actions.push(GlAction::BindBuffer { target: GL_PIXEL_UNPACK_BUFFER, id: 0 });
    }
    pub fn native_handle(&self) -> (i64, usize) { (self.gl_id as i64, self.size) }
    pub fn get_size(&self) -> usize { self.size }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tex(format: FormatInfo) -> GlTexture {
        GlTexture::new("t", TextureType::Tex2D, format, [4, 4, 1], 3, &mut || 42)
    }
    #[test]
    fn half_conversion_clamps_finite() {
        assert_eq!(float_to_half_finite(1.0), 0x3C00);
        assert_eq!(float_to_half_finite(0.5), 0x3800);
        assert_eq!(float_to_half_finite(f32::INFINITY), float_to_half_finite(65504.0));
        assert_eq!(float_to_half_finite(f32::NAN), 0);
    }
    #[test]
    fn update_sub_conversions_and_unpack() {
        let caps = Caps { direct_state_access: true, ..Default::default() };
        let mut t = tex(FormatInfo { component_len: 1, half_float: true, ..Default::default() });
        let data: Vec<u8> = [1.0f32, 2.0].iter().flat_map(|f| f.to_le_bytes()).collect();
        let out = t.update_sub(0, [0, 0, 0], [2, 1, 1], DataFormat::Float, &data, 0, caps);
        assert_eq!(out.len(), 4);
        assert_eq!(u16::from_le_bytes(out[0..2].try_into().unwrap()), 0x3C00);
        // Row unpack: stride 4, width 2, two rows of ubyte.
        let mut t2 = tex(FormatInfo { component_len: 1, ..Default::default() });
        let out = t2.update_sub(0, [0, 0, 0], [2, 2, 1], DataFormat::Ubyte,
                                &[1, 2, 9, 9, 3, 4, 9, 9], 4, caps);
        assert_eq!(out, vec![1, 2, 3, 4]);
        // Mip out of range raises and uploads nothing.
        assert!(t2.update_sub(9, [0, 0, 0], [1, 1, 1], DataFormat::Ubyte, &[0], 0, caps).is_empty());
    }
    #[test]
    fn proxy_limits_and_mipmap_skips() {
        let mut t = tex(FormatInfo { compressed: true, ..Default::default() });
        t.generate_mipmap(Caps::default());
        assert!(!t.actions.iter().any(|a| matches!(a, GlAction::GenerateMipmap { .. })));
        let limits = ProxyLimits { max_size: 2, ..Default::default() };
        assert!(!t.proxy_check(0, limits, 4));
        let faulty = ProxyLimits { faulty_proxy_driver: true, ..Default::default() };
        assert!(t.proxy_check(0, faulty, 0));
    }
    #[test]
    fn sampler_cache_shape() {
        let mut cache = SamplerCache::default();
        let mut id = 0;
        cache.init(Caps { anisotropic_support: true, max_anisotropy: 8.0,
                          ..Default::default() }, &mut || { id += 1; id });
        assert_ne!(cache.get_sampler(None, 1, 2, 3), 0);
        assert_ne!(cache.get_sampler(Some(0), 0, 0, 0),
                   cache.get_sampler(Some(1), 0, 0, 0));
        // Anisotropy clamped to the driver max.
        assert!(cache.actions.iter().any(|a| matches!(a,
            GlAction::SamplerParameterF { value, .. } if *value == 8.0)));
    }
    #[test]
    fn pixel_buffer_min_size() {
        let mut pb = GlPixelBuffer::new(4, &mut || 7);
        assert_eq!(pb.get_size(), 4);
        assert!(pb.actions.contains(&GlAction::BufferData {
            target: GL_PIXEL_UNPACK_BUFFER, size: 32, usage: GL_DYNAMIC_DRAW }));
        assert_eq!(pb.native_handle(), (7, 4));
    }
}
