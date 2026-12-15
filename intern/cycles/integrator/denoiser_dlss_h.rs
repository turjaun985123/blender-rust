//! Rust port of `intern/cycles/integrator/denoiser_dlss.h`: declaration of
//! the DLSS ray-reconstruction denoiser and its CUDA texture set.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_dlss.h";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: NGX handles and CUDA texture/surface objects are stand-ins";

pub const MIN_DIMENSION: i32 = 32; // feature creation fails below this

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CudaTexture {
    pub width: i32, pub height: i32, pub components: i32,
    pub texture_handle: u64, pub surface_handle: u64, pub allocated: bool,
}
impl CudaTexture {
    pub fn init(&mut self, width: i32, height: i32, components: i32) -> bool {
        if width <= 0 || height <= 0 || components <= 0 { return false; }
        self.width = width; self.height = height; self.components = components;
        self.texture_handle = 1; self.surface_handle = 1; self.allocated = true;
        true
    }
    pub fn destroy(&mut self) {
        self.texture_handle = 0; self.surface_handle = 0; self.allocated = false;
    }
    pub fn bytes(&self) -> usize {
        (self.width.max(0) as usize) * (self.height.max(0) as usize)
            * (self.components.max(0) as usize) * 4
    }
}

/// Texture slots in declaration order with their component counts
/// (input-resolution except output, which is display-resolution).
pub const TEXTURE_SLOTS: &[(&str, i32)] = &[
    ("color", 4), ("depth", 1), ("diffuse_albedo", 4), ("specular_albedo", 4),
    ("normal_roughness", 4), ("motion", 2), ("specular_motion", 2),
    ("output", 4),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DlssDenoiser {
    pub has_handle: bool,
    pub has_ngx_device: bool,
    pub textures: Vec<(String, CudaTexture)>,
    pub last_width: i32,
    pub last_height: i32,
    pub last_upscale_factor: f32,
}
impl DlssDenoiser {
    pub fn new() -> Self {
        Self { textures: TEXTURE_SLOTS.iter()
                   .map(|(n, _)| (n.to_string(), CudaTexture::default())).collect(),
               ..Default::default() }
    }
    pub fn texture(&self, name: &str) -> Option<&CudaTexture> {
        self.textures.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }
    pub fn needs_recreate(&self, width: i32, height: i32, upscale: f32) -> bool {
        !self.has_handle || self.last_width != width || self.last_height != height
            || self.last_upscale_factor != upscale
    }
    pub fn interface() -> &'static [&'static str] {
        &["is_device_supported", "denoise_create_if_needed",
          "denoise_configure_if_needed", "denoise_filter_color_preprocess",
          "denoise_filter_color_postprocess",
          "denoise_filter_guiding_preprocess", "denoise_run"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_lifecycle_and_recreate() {
        let mut d = DlssDenoiser::new();
        assert_eq!(d.textures.len(), 8);
        assert!(d.needs_recreate(64, 64, 1.0));
        let mut t = CudaTexture::default();
        assert!(t.init(64, 32, 4));
        assert_eq!(t.bytes(), 64 * 32 * 4 * 4);
        t.destroy();
        assert!(!t.allocated && t.texture_handle == 0);
        assert!(!t.init(0, 32, 4));
    }
}
