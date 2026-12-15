//! Conversion of `source/blender/render/hydra/viewport_engine.cc`:
//! viewport rendering — render-border computation, DrawTexture blit of
//! the color AOV, execute + draw, and elapsed/percent status with
//! redraw requests until converged. GPU/Hydra objects are stand-ins
//! holding real pixel data; border and status logic follow upstream.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/viewport_engine.cc";
pub const ORIGINAL_LINES: u32 = 274;
pub const STATUS: &str =
    "written-partial: GPU batch/texture/shader and pxr execute are stand-ins";

pub const RE_ENGINE_DO_DRAW: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewSettings {
    pub screen_width: i32,
    pub screen_height: i32,
    /// Border rect (x1, y1, x2, y2) in pixels, clamped to the region.
    pub border: [i32; 4],
}
impl ViewSettings {
    /// `render_border` is the camera view border in pixels when the
    /// view is in camera view with border enabled, else None.
    pub fn new(screen_width: i32, screen_height: i32,
               render_border: Option<[f32; 4]>) -> Self {
        let (mut x1, mut y1) = (0, 0);
        let (mut x2, mut y2) = (screen_width, screen_height);
        if let Some(b) = render_border {
            x1 = (b[0] as i32).clamp(0, screen_width);
            x2 = (b[2] as i32).clamp(0, screen_width);
            y1 = (b[1] as i32).clamp(0, screen_height);
            y2 = (b[3] as i32).clamp(0, screen_height);
        }
        ViewSettings { screen_width, screen_height, border: [x1, y1, x2, y2] }
    }
    pub fn width(&self) -> i32 { self.border[2] - self.border[0] }
    pub fn height(&self) -> i32 { self.border[3] - self.border[1] }
    pub fn is_empty(&self) -> bool { self.width() * self.height() == 0 }
    /// Border as frame fractions for gf_camera.
    pub fn border_fractions(&self) -> [f32; 4] {
        [self.border[0] as f32 / self.screen_width.max(1) as f32,
         self.border[1] as f32 / self.screen_height.max(1) as f32,
         self.width() as f32 / self.screen_width.max(1) as f32,
         self.height() as f32 / self.screen_height.max(1) as f32]
    }
    pub fn viewport(&self) -> [f64; 4] {
        [0.0, 0.0, self.width() as f64, self.height() as f64]
    }
    pub fn draw_viewport(&self) -> [f64; 4] {
        [self.border[0] as f64, self.border[1] as f64,
         self.border[2] as f64, self.border[3] as f64]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { SFloat16x4, SFloat32x4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferFormat { Float16Vec4, Other }

#[derive(Clone, Debug, Default)]
pub struct DrawTexture {
    pub texture: Option<(i32, i32, TextureFormat)>,
    pub pixels: Vec<f32>,
    pub quad_coords: [f32; 8],
    pub draws: Vec<([f64; 4], bool)>, // (viewport, used_external_texture)
}
impl DrawTexture {
    pub fn new() -> Self {
        DrawTexture { quad_coords: [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0],
                      ..Default::default() }
    }
    /// Upload a render buffer, recreating the texture on size/format
    /// change. Half-float buffers keep the half texture format.
    pub fn create_from_buffer(&mut self, width: i32, height: i32,
                              format: BufferFormat, data: &[f32]) {
        let tex_format = match format {
            BufferFormat::Float16Vec4 => TextureFormat::SFloat16x4,
            BufferFormat::Other => TextureFormat::SFloat32x4,
        };
        let recreate = match self.texture {
            None => true,
            Some((w, h, f)) => w != width || h != height || f != tex_format,
        };
        if recreate {
            self.texture = Some((width, height, tex_format));
        }
        self.pixels = data.to_vec();
    }
    /// Blit into `viewport` (x1, y1, x2, y2): translate + scale of the
    /// unit quad. External texture (GPU delegate) wins over own.
    pub fn draw(&mut self, viewport: [f64; 4], external_texture: bool) {
        self.draws.push((viewport, external_texture));
    }
    pub fn texture(&self) -> Option<(i32, i32, TextureFormat)> { self.texture }
}

pub fn format_elapsed(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", total / 3600, (total / 60) % 60, total % 60)
}

#[derive(Clone, Debug, Default)]
pub struct ViewportEngine {
    pub draw_texture: DrawTexture,
    pub time_begin: f64,
    pub bl_engine_flag: u32,
    pub stats_title: String,
    pub stats_info: String,
    pub added_aovs: Vec<&'static str>,
    pub executed: u64,
    pub context_id: Option<i64>,
}
impl ViewportEngine {
    pub fn notify_status(&mut self, _progress: f32, info: &str, status: &str) {
        self.stats_title = status.into();
        self.stats_info = info.into();
    }
    pub fn camera_object(&self, view_camera_id: Option<i64>,
                         scene_camera_id: Option<i64>) -> Option<i64> {
        view_camera_id.or(scene_camera_id)
    }
    /// One viewport frame. `execute` runs the Hydra tasks and returns
    /// (percent_done, converged, gpu_color_texture_available).
    pub fn render(&mut self, settings: &ViewSettings, now_seconds: f64,
                  mut execute: impl FnMut(&mut Self) -> (f32, bool, bool)) {
        if settings.is_empty() { return; }
        for aov in ["color", "depth"] {
            if !self.added_aovs.contains(&aov) {
                self.added_aovs.push(aov);
            }
        }
        let (percent_done, converged, gpu_texture) = execute(self);
        self.executed += 1;
        // Draw the color AOV over the border rect.
        self.draw_texture.draw(settings.draw_viewport(), gpu_texture);
        if percent_done == 0.0 {
            self.time_begin = now_seconds;
        }
        let elapsed = format_elapsed(now_seconds - self.time_begin);
        if !converged {
            self.notify_status(percent_done / 100.0,
                &format!("Time: {elapsed} | Done: {}%", percent_done as i32),
                "Render");
            self.bl_engine_flag |= RE_ENGINE_DO_DRAW;
        } else {
            self.notify_status(percent_done / 100.0,
                &format!("Time: {elapsed}"), "Rendering Done");
        }
    }
    /// render(context) overload: remember context, then render.
    pub fn render_with_context(&mut self, context_id: i64,
                               settings: &ViewSettings, now_seconds: f64,
                               execute: impl FnMut(&mut Self) -> (f32, bool, bool)) {
        self.context_id = Some(context_id);
        self.render(settings, now_seconds, execute);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn border_clamped_to_region() {
        let s = ViewSettings::new(800, 600, Some([-10.0, 50.0, 900.0, 550.0]));
        assert_eq!(s.border, [0, 50, 800, 550]);
        assert_eq!(s.width(), 800);
        assert_eq!(s.height(), 500);
        let full = ViewSettings::new(800, 600, None);
        assert_eq!(full.border_fractions(), [0.0, 0.0, 1.0, 1.0]);
        assert!(ViewSettings::new(0, 600, None).is_empty());
    }
    #[test]
    fn draw_texture_recreate_on_change() {
        let mut d = DrawTexture::new();
        d.create_from_buffer(4, 4, BufferFormat::Float16Vec4, &[1.0; 64]);
        assert_eq!(d.texture(), Some((4, 4, TextureFormat::SFloat16x4)));
        d.create_from_buffer(4, 4, BufferFormat::Other, &[0.0; 64]);
        assert_eq!(d.texture(), Some((4, 4, TextureFormat::SFloat32x4)));
    }
    #[test]
    fn render_status_and_redraw_until_converged() {
        let mut e = ViewportEngine::default();
        let s = ViewSettings::new(800, 600, None);
        e.render(&s, 10.0, |_| (0.0, false, true));
        assert_eq!(e.time_begin, 10.0);
        assert_eq!(e.stats_title, "Render");
        assert!(e.bl_engine_flag & RE_ENGINE_DO_DRAW != 0);
        assert_eq!(e.added_aovs, ["color", "depth"]);
        e.render(&s, 12.5, |_| (100.0, true, false));
        assert_eq!(e.stats_title, "Rendering Done");
        assert!(e.stats_info.contains("00:00:02"));
        assert_eq!(e.draw_texture.draws.len(), 2);
        assert!(e.draw_texture.draws[0].1); // GPU texture path
        // Empty viewport renders nothing.
        let empty = ViewSettings::new(0, 0, None);
        e.render(&empty, 13.0, |_| (0.0, false, false));
        assert_eq!(e.executed, 2);
    }
}
