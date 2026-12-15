//! Rust port of upstream Blender test `tests/python/bl_pyapi_gpu.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_gpu.py";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str = "written-partial: live GPU module/framebuffer/shaders omitted; buffer, texture-update and point-size rules modelled";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuError { SystemError, ValueError }
/// GPU module state: functions raise SystemError before `gpu.init`-equivalent.
#[derive(Default, Debug)]
pub struct GpuModule { pub initialized: bool }
impl GpuModule {
    pub fn init(&mut self) { self.initialized = true; }
    pub fn platform(&self) -> Result<&'static str, GpuError> {
        if self.initialized { Ok("stand-in") } else { Err(GpuError::SystemError) }
    }
}
#[derive(Clone, Debug)]
pub struct FrameBuffer { pub width: u32, pub height: u32, pub color: Vec<[f32; 4]> }
impl FrameBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, color: vec![[0.0; 4]; (width * height) as usize] }
    }
    /// `read_color` bounds check: outside reads raise ValueError.
    pub fn read_color(&self, x: i64, y: i64, w: u32, h: u32) -> Result<Vec<[f32; 4]>, GpuError> {
        if x < 0 || y < 0 || x + w as i64 > self.width as i64 || y + h as i64 > self.height as i64 {
            return Err(GpuError::ValueError);
        }
        let mut out = Vec::new();
        for row in 0..h { for col in 0..w {
            out.push(self.color[((y as u32 + row) * self.width + x as u32 + col) as usize]);
        } }
        Ok(out)
    }
}
/// Storage buffer of `vec4`-padded floats: writes are padded to a multiple of
/// four floats; over-long writes raise ValueError.
#[derive(Clone, Debug)]
pub struct StorageBuf { data: Vec<f32> }
impl StorageBuf {
    pub fn new(floats: usize) -> Self { Self { data: vec![0.0; floats.div_ceil(4) * 4] } }
    pub fn update(&mut self, values: &[f32]) -> Result<(), GpuError> {
        if values.len() > self.data.len() { return Err(GpuError::ValueError); }
        self.data.iter_mut().for_each(|v| *v = 0.0);
        self.data[..values.len()].copy_from_slice(values);
        Ok(())
    }
    pub fn read(&self) -> Vec<u8> { self.data.iter().flat_map(|f| f.to_le_bytes()).collect() }
    pub fn read_floats(&self) -> Vec<f32> { self.data.clone() }
    /// Compute-shader stand-in: doubles every element (upstream binding test).
    pub fn dispatch_double(&mut self) { self.data.iter_mut().for_each(|v| *v *= 2.0); }
}
/// Typedef'd struct array item: `vec4 + float`, padded to 32 bytes.
pub const TYPEDEF_ITEM_SIZE: usize = 32;
pub fn typedef_item(values: [f32; 5]) -> [u8; TYPEDEF_ITEM_SIZE] {
    let mut out = [0u8; TYPEDEF_ITEM_SIZE];
    for (i, v) in values.iter().enumerate() { out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes()); }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningKind { PointSizeMissing, DeprecatedBuiltin }
#[derive(Clone, Debug)]
pub struct PointShader { pub writes_point_size: bool, pub uses_deprecated_builtin: bool }
/// Drawing points: no `gl_PointSize` write means a warning and no pixels;
/// the deprecated builtin additionally raises a DeprecationWarning.
pub fn draw_point(shader: &PointShader) -> (Vec<WarningKind>, u32) {
    let mut warnings = Vec::new();
    if shader.uses_deprecated_builtin { warnings.push(WarningKind::DeprecatedBuiltin); }
    if shader.writes_point_size && !shader.uses_deprecated_builtin {
        (warnings, 1)
    } else {
        warnings.push(WarningKind::PointSizeMissing);
        (warnings, 0)
    }
}
pub fn point_size_warnings(warnings: &[WarningKind]) -> Vec<WarningKind> {
    warnings.iter().copied().filter(|w| *w == WarningKind::PointSizeMissing).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { Rgba8, Rgba16f, Depth }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferFormat { UByte, Float }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureKind { Texture2D, Texture1D, Texture3D, Array, Cube }
#[derive(Clone, Debug)]
pub struct Texture {
    pub width: u32, pub height: u32, pub format: TextureFormat, pub kind: TextureKind, data: Vec<u8>,
}
impl Texture {
    pub fn new(width: u32, height: u32, format: TextureFormat, kind: TextureKind) -> Self {
        Self { width, height, format, kind, data: vec![0; (width * height * 4) as usize] }
    }
    /// RGBA8 update accepts only ubyte buffers of exactly w*h*4 bytes on 2D
    /// RGBA8 textures; every other combination raises ValueError.
    pub fn update(&mut self, payload: &[u8], buffer_format: Option<BufferFormat>) -> Result<(), GpuError> {
        let buffer_format = buffer_format.unwrap_or(BufferFormat::UByte);
        if self.format != TextureFormat::Rgba8 || self.kind != TextureKind::Texture2D
            || buffer_format != BufferFormat::UByte
            || payload.len() != (self.width * self.height * 4) as usize {
            return Err(GpuError::ValueError);
        }
        self.data.copy_from_slice(payload);
        Ok(())
    }
    pub fn read(&self) -> &[u8] { &self.data }
}
pub fn rgba8_payload(width: u32, height: u32) -> Vec<u8> {
    (0..width * height * 4).map(|i| (i % 251) as u8).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_gpu_module_is_usable_after_init() {
        let mut gpu = GpuModule::default();
        assert_eq!(gpu.platform(), Err(GpuError::SystemError));
        gpu.init();
        assert!(gpu.platform().is_ok());
    }
    #[test] fn test_read_color_bounds_check() {
        let fb = FrameBuffer::new(4, 4);
        assert!(fb.read_color(0, 0, 4, 4).is_ok());
        for (x, y, w, h) in [(-1, 0, 1, 1), (0, -1, 1, 1), (3, 0, 2, 1), (0, 3, 1, 2), (4, 4, 1, 1)] {
            assert_eq!(fb.read_color(x, y, w, h), Err(GpuError::ValueError));
        }
    }
    #[test] fn test_create_update_read() {
        let mut ssbo = StorageBuf::new(4);
        ssbo.update(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(ssbo.read_floats(), vec![1.0, 2.0, 3.0, 4.0]);
        ssbo.update(&[10.0, 20.0, 30.0, 40.0]).unwrap();
        assert_eq!(ssbo.read_floats(), vec![10.0, 20.0, 30.0, 40.0]);
        ssbo.update(&[]).unwrap();
        assert_eq!(ssbo.read_floats(), vec![0.0, 0.0, 0.0, 0.0]);
    }
    #[test] fn test_padding() {
        let mut ssbo = StorageBuf::new(4);
        ssbo.update(&[1.0, 2.0, 3.0]).unwrap();
        assert_eq!(ssbo.read_floats(), vec![1.0, 2.0, 3.0, 0.0]);
        let mut ssbo = StorageBuf::new(8);
        ssbo.update(&[7.0, 8.0, 9.0, 10.0]).unwrap();
        assert_eq!(&ssbo.read_floats()[..4], &[7.0, 8.0, 9.0, 10.0]);
        ssbo.update(&[4.0, 5.0]).unwrap();
        assert_eq!(&ssbo.read_floats()[..4], &[4.0, 5.0, 0.0, 0.0]);
        assert_eq!(ssbo.update(&[0.0; 9]), Err(GpuError::ValueError));
    }
    #[test] fn test_compute_shader_binding() {
        let mut ssbo = StorageBuf::new(4);
        ssbo.update(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        ssbo.dispatch_double();
        assert_eq!(ssbo.read_floats(), vec![2.0, 4.0, 6.0, 8.0]);
    }
    #[test] fn test_typedef_source_struct_array() {
        assert_eq!(TYPEDEF_ITEM_SIZE, 32);
        let item = typedef_item([2.0, 4.0, 6.0, 8.0, 1.5]);
        let floats: Vec<f32> = item.chunks(4).take(5)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        assert_eq!(floats, vec![2.0, 4.0, 6.0, 8.0, 1.5]);
        assert!(item[20..].iter().all(|b| *b == 0), "tail padding zeroed");
    }
    #[test] fn test_shader_writes_point_size() {
        let (warnings, pixels) = draw_point(&PointShader { writes_point_size: true, uses_deprecated_builtin: false });
        assert!(warnings.is_empty());
        assert!(pixels > 0);
    }
    #[test] fn test_shader_without_point_size() {
        let (warnings, pixels) = draw_point(&PointShader { writes_point_size: false, uses_deprecated_builtin: false });
        assert_eq!(point_size_warnings(&warnings).len(), 1);
        assert_eq!(pixels, 0);
    }
    #[test] fn test_deprecated_point_builtin() {
        let (warnings, pixels) = draw_point(&PointShader { writes_point_size: true, uses_deprecated_builtin: true });
        assert!(warnings.contains(&WarningKind::DeprecatedBuiltin));
        assert_eq!(point_size_warnings(&warnings).len(), 1);
        assert_eq!(pixels, 0);
    }
    #[test] fn test_update_rgba8_ubyte_buffer() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, TextureKind::Texture2D);
        let payload = rgba8_payload(2, 2);
        tex.update(&payload, Some(BufferFormat::UByte)).unwrap();
        assert_eq!(tex.read(), payload.as_slice());
    }
    #[test] fn test_update_uses_ubyte_default_format() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, TextureKind::Texture2D);
        let payload = rgba8_payload(2, 2);
        tex.update(&payload, None).unwrap();
        assert_eq!(tex.read(), payload.as_slice());
    }
    #[test] fn test_update_rejects_float_buffer() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, TextureKind::Texture2D);
        assert_eq!(tex.update(&rgba8_payload(2, 2), Some(BufferFormat::Float)), Err(GpuError::ValueError));
    }
    #[test] fn test_update_rejects_non_ubyte_format() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, TextureKind::Texture2D);
        assert_eq!(tex.update(&rgba8_payload(2, 2), Some(BufferFormat::Float)), Err(GpuError::ValueError));
    }
    #[test] fn test_update_rejects_non_rgba8_texture() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba16f, TextureKind::Texture2D);
        assert_eq!(tex.update(&rgba8_payload(2, 2), None), Err(GpuError::ValueError));
    }
    #[test] fn test_update_rejects_wrong_byte_count() {
        let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, TextureKind::Texture2D);
        assert_eq!(tex.update(&rgba8_payload(2, 2)[..8], None), Err(GpuError::ValueError));
    }
    #[test] fn test_update_rejects_non_2d_texture() {
        for kind in [TextureKind::Texture1D, TextureKind::Texture3D] {
            let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, kind);
            assert_eq!(tex.update(&rgba8_payload(2, 2), None), Err(GpuError::ValueError));
        }
    }
    #[test] fn test_update_rejects_array_and_cube_texture() {
        for kind in [TextureKind::Array, TextureKind::Cube] {
            let mut tex = Texture::new(2, 2, TextureFormat::Rgba8, kind);
            assert_eq!(tex.update(&rgba8_payload(2, 2), None), Err(GpuError::ValueError));
        }
    }
}
