//! `GPUTexture` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_texture.cc";
pub const ORIGINAL_LINES: u32 = 1200;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (texture allocation, upload/readback, sampler state)";

pub const TYPE_NAME: &str = "GPUTexture";
pub const METHODS: &[&str] = &["clear", "update", "read", "free"];
pub const GETSET: &[&str] = &[
    "width", "height", "size", "format", "data", "use_mipmap",
    "extend_mode_x", "extend_mode_y", "extend_mode", "filter_mode",
    "mipmap_mode", "anisotropic_filter",
];
pub const MODULE_METHODS: &[&str] = &["from_image"];
/// `pygpu_textureformat_items` names, in table order. DEPTH24_STENCIL8 and
/// DEPTH_COMPONENT24 are deprecated aliases converted to 32F variants.
pub const TEXTURE_FORMAT_ITEMS: &[&str] = &[
    "RGBA8UI", "RGBA8I", "RGBA8", "RGBA32UI", "RGBA32I", "RGBA32F",
    "RGBA16UI", "RGBA16I", "RGBA16F", "RGBA16", "RG8UI", "RG8I", "RG8",
    "RG32UI", "RG32I", "RG32F", "RG16UI", "RG16I", "RG16F", "RG16",
    "R8UI", "R8I", "R8", "R32UI", "R32I", "R32F", "R16UI", "R16I",
    "R16F", "R16", "R11F_G11F_B10F", "DEPTH32F_STENCIL8", "DEPTH24_STENCIL8",
    "SRGB8_A8", "RGB16F", "SRGB8_A8_DXT1", "SRGB8_A8_DXT3", "SRGB8_A8_DXT5",
    "RGBA8_DXT1", "RGBA8_DXT3", "RGBA8_DXT5", "DEPTH_COMPONENT32F",
    "DEPTH_COMPONENT24", "DEPTH_COMPONENT16",
];
pub const EXTEND_MODE_ITEMS: &[&str] = &[
    "EXTEND", "REPEAT", "MIRRORED_REPEAT", "CLAMP_TO_BORDER",
];
pub const MAX_DIMENSIONS: usize = 4;

/// Deprecated format aliases resolve to their 32F replacement.
pub fn resolve_format(name: &str) -> Option<&'static str> {
    let found = TEXTURE_FORMAT_ITEMS.iter().copied().find(|f| *f == name)?;
    Some(match found {
        "DEPTH24_STENCIL8" => "DEPTH32F_STENCIL8",
        "DEPTH_COMPONENT24" => "DEPTH_COMPONENT32F",
        other => other,
    })
}
/// Components per texel implied by the format name prefix.
pub fn format_components(format: &str) -> usize {
    if format.starts_with("RGBA") || format.starts_with("SRGB8") { 4 }
    else if format.starts_with("RGB") { 3 }
    else if format.starts_with("RG") { 2 }
    else { 1 }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TextureError {
    Freed, NoContext, BadSizeArg, TooManyDimensions, UnknownFormat(String),
    BufferFormatNotFloat, BufferTooSmall, UpdateNoContext,
    UpdateFormatNotUbyte, UpdateFormatMismatch, UpdateNotRgba8,
    UpdateNot2d, UpdateSizeMismatch, UnknownExtendMode(String),
}
impl TextureError {
    pub fn message(&self) -> String {
        match self {
            Self::Freed => "GPU texture was freed, no further access is valid".into(),
            Self::NoContext => "gpu.texture.new(...) failed with 'No active GPU context found'".into(),
            Self::BadSizeArg => "GPUTexture.__new__: Expected an int or tuple as first arg".into(),
            Self::TooManyDimensions => "too many dimensions, max is 4".into(),
            Self::UnknownFormat(f) => format!("unknown texture format: {f}"),
            Self::BufferFormatNotFloat =>
                "GPUTexture.__new__: Only Buffer of format `FLOAT` is currently supported".into(),
            Self::BufferTooSmall => "GPUTexture.__new__: Buffer size smaller than requested".into(),
            Self::UpdateNoContext => "GPUTexture.update: No active GPU context found".into(),
            Self::UpdateFormatNotUbyte =>
                "GPUTexture.update: Only pixel data format `UBYTE` is currently supported".into(),
            Self::UpdateFormatMismatch =>
                "GPUTexture.update: Buffer format must match `format`".into(),
            Self::UpdateNotRgba8 =>
                "GPUTexture.update: Only RGBA8 textures are currently supported".into(),
            Self::UpdateNot2d =>
                "GPUTexture.update: Only 2D non-array textures are currently supported".into(),
            Self::UpdateSizeMismatch =>
                "GPUTexture.update: Buffer size does not match texture size".into(),
            Self::UnknownExtendMode(m) => format!("unknown extend mode: {m}"),
        }
    }
}

/// Stand-in texture: size tuple (1-4 dims), format, sampler state, and a
/// CPU-side float payload for clear/update/read modelling.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuTexture {
    pub size: Vec<i32>,
    pub format: String,
    pub use_mipmap: bool,
    pub extend_mode_x: String,
    pub extend_mode_y: String,
    pub filter_mode: bool,
    pub mipmap_mode: bool,
    pub anisotropic_filter: bool,
    pub is_array: bool,
    freed: bool,
    data: Vec<f32>,
}
impl GpuTexture {
    /// `GPUTexture(size, format='RGBA8', data=None)`; size is int or tuple.
    pub fn new(size: &[i32], format: Option<&str>, data: Option<(&str, &[f32])>,
               has_context: bool) -> Result<Self, TextureError>
    {
        if !has_context { return Err(TextureError::NoContext); }
        if size.is_empty() { return Err(TextureError::BadSizeArg); }
        if size.len() > MAX_DIMENSIONS { return Err(TextureError::TooManyDimensions); }
        let format = resolve_format(format.unwrap_or("RGBA8"))
            .ok_or_else(|| TextureError::UnknownFormat(
                format.unwrap_or("").to_string()))?;
        let texels: usize = size.iter().map(|d| (*d).max(0) as usize).product();
        let needed = texels * format_components(format);
        let payload = match data {
            Some((buf_format, values)) => {
                if buf_format != "FLOAT" { return Err(TextureError::BufferFormatNotFloat); }
                if values.len() < needed { return Err(TextureError::BufferTooSmall); }
                values[..needed].to_vec()
            }
            None => vec![0.0; needed],
        };
        Ok(Self {
            size: size.to_vec(), format: format.to_string(), use_mipmap: false,
            extend_mode_x: "EXTEND".into(), extend_mode_y: "EXTEND".into(),
            filter_mode: true, mipmap_mode: false, anisotropic_filter: false,
            is_array: false, freed: false, data: payload,
        })
    }
    /// `gpu.texture.from_image(image)`.
    pub fn from_image(width: i32, height: i32) -> Result<Self, TextureError> {
        Self::new(&[width, height], Some("RGBA8"), None, true)
    }
    fn valid(&self) -> Result<(), TextureError> {
        if self.freed { Err(TextureError::Freed) } else { Ok(()) }
    }
    pub fn width(&self) -> i32 { self.size.first().copied().unwrap_or(0) }
    pub fn height(&self) -> i32 { self.size.get(1).copied().unwrap_or(0) }
    pub fn clear(&mut self, value: &[f32]) -> Result<(), TextureError> {
        self.valid()?;
        let comps = format_components(&self.format);
        for (i, slot) in self.data.iter_mut().enumerate() {
            *slot = value.get(i % comps).copied().unwrap_or(0.0);
        }
        Ok(())
    }
    /// `update(buffer)`: UBYTE buffer, RGBA8, 2D non-array only.
    pub fn update(&mut self, buffer_format: &str, bytes: &[u8], has_context: bool)
        -> Result<(), TextureError>
    {
        self.valid()?;
        if !has_context { return Err(TextureError::UpdateNoContext); }
        if buffer_format != "UBYTE" { return Err(TextureError::UpdateFormatNotUbyte); }
        if self.format != "RGBA8" { return Err(TextureError::UpdateNotRgba8); }
        if self.size.len() != 2 || self.is_array { return Err(TextureError::UpdateNot2d); }
        if bytes.len() != self.data.len() { return Err(TextureError::UpdateSizeMismatch); }
        for (slot, byte) in self.data.iter_mut().zip(bytes) {
            *slot = *byte as f32 / 255.0;
        }
        Ok(())
    }
    pub fn read(&self) -> Result<Vec<f32>, TextureError> {
        self.valid()?; Ok(self.data.clone())
    }
    pub fn set_extend_mode(&mut self, mode: &str) -> Result<(), TextureError> {
        if !EXTEND_MODE_ITEMS.contains(&mode) {
            return Err(TextureError::UnknownExtendMode(mode.to_string()));
        }
        self.extend_mode_x = mode.to_string();
        self.extend_mode_y = mode.to_string();
        Ok(())
    }
    pub fn free(&mut self) -> Result<(), TextureError> {
        self.valid()?; self.freed = true; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn formats_and_aliases() {
        assert_eq!(TEXTURE_FORMAT_ITEMS.len(), 44);
        assert_eq!(resolve_format("DEPTH_COMPONENT24"), Some("DEPTH_COMPONENT32F"));
        assert_eq!(resolve_format("NOPE"), None);
    }
    #[test] fn new_update_read() {
        let mut t = GpuTexture::new(&[2, 1], None, None, true).unwrap();
        assert_eq!(t.format, "RGBA8");
        t.update("UBYTE", &[255, 0, 0, 255, 0, 255, 0, 255], true).unwrap();
        assert_eq!(t.read().unwrap()[0], 1.0);
        assert!(t.update("FLOAT", &[], true).is_err());
        assert!(GpuTexture::new(&[1, 1, 1, 1, 1], None, None, true).is_err());
        t.set_extend_mode("REPEAT").unwrap();
        assert_eq!(t.extend_mode_y, "REPEAT");
    }
}
