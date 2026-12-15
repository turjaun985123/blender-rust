//! Conversion of `source/blender/render/hydra/viewport_engine.hh`:
//! DrawTexture (fullscreen-quad texture blit) and ViewportEngine class
//! layouts.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/viewport_engine.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str =
    "written-partial: GPU texture/batch/shader types are stand-ins";

/// Quad geometry DrawTexture builds: positions double as texcoords.
pub const QUAD_COORDS: [f32; 8] = [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
pub const QUAD_ATTRIBUTES: &[(&str, &str)] =
    &[("pos", "SFLOAT_32_32"), ("texCoord", "SFLOAT_32_32")];
pub const VIEWPORT_TEXTURE_NAME: &str = "tex_hydra_render_viewport";
pub const IMAGE_SAMPLER: &str = "image";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { SFloat16x4, SFloat32x4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferFormat { Float16Vec4, Float32Vec4, Other }

/// HdRenderBuffer format -> GPU texture format mapping.
pub fn texture_format_for_buffer(format: BufferFormat) -> TextureFormat {
    match format {
        BufferFormat::Float16Vec4 => TextureFormat::SFloat16x4,
        _ => TextureFormat::SFloat32x4,
    }
}

#[derive(Clone, Debug, Default)]
pub struct DrawTextureState {
    pub texture: Option<(i32, i32, TextureFormat)>,
    pub has_batch: bool,
    pub draw_count: u64,
    pub last_viewport: [f64; 4],
}
impl DrawTextureState {
    pub fn new() -> Self {
        DrawTextureState { has_batch: true, ..Default::default() }
    }
    /// True when the existing texture must be recreated for this buffer.
    pub fn needs_recreate(&self, width: i32, height: i32,
                          format: TextureFormat) -> bool {
        match self.texture {
            None => true,
            Some((w, h, f)) => w != width || h != height || f != format,
        }
    }
    pub fn texture(&self) -> Option<(i32, i32, TextureFormat)> { self.texture }
}

#[derive(Clone, Debug, Default)]
pub struct ViewportEngineState {
    pub render_delegate_name: String,
    pub time_begin: f64,
    pub draw_texture: DrawTextureState,
    pub stats_title: String,
    pub stats_info: String,
    pub do_draw_requested: bool,
}
impl ViewportEngineState {
    pub fn new(render_delegate_name: &str) -> Self {
        ViewportEngineState { render_delegate_name: render_delegate_name.into(),
            draw_texture: DrawTextureState::new(), ..Default::default() }
    }
    /// Viewport notify: stats only, progress is not reported.
    pub fn notify_status(&mut self, _progress: f32, info: &str, status: &str) {
        self.stats_title = status.into();
        self.stats_info = info.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_recreate_rules() {
        let mut d = DrawTextureState::new();
        assert!(d.needs_recreate(800, 600, TextureFormat::SFloat32x4));
        d.texture = Some((800, 600, TextureFormat::SFloat32x4));
        assert!(!d.needs_recreate(800, 600, TextureFormat::SFloat32x4));
        assert!(d.needs_recreate(1024, 600, TextureFormat::SFloat32x4));
        assert_eq!(texture_format_for_buffer(BufferFormat::Float16Vec4),
                   TextureFormat::SFloat16x4);
    }
}
