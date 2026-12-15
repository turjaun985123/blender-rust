//! AppCanvas.cpp: viewer forwarding and diffuse/Z pass pixel readback.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppCanvas.cpp";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox2i { pub min: [i32; 2], pub max: [i32; 2] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppView {
    pub width: i32, pub height: i32, pub border: BBox2i,
    pub thickness: f32, pub scene_bbox: BBox3,
}
impl Default for AppView {
    fn default() -> Self { Self { width: 0, height: 0, border: BBox2i::default(),
        thickness: 1.0, scene_bbox: BBox3::default() } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PassBuffer { pub buf: Option<Vec<f32>>, pub width: i32, pub height: i32 }
/// Image handed to `setArray` upstream: pixels plus canvas/window geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadbackImage {
    pub pixels: Vec<f32>,
    pub canvas_width: i32,
    pub canvas_height: i32,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layer { pub displayed: bool, pub present: bool, pub thickness_scale: f32 }
/// Which stroke rendering path RenderStroke took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeRenderPath { Basic, Full }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppCanvas {
    pub viewer: Option<AppView>,
    pub maps_path: String,
    pub basic: bool,
    pub layers: Vec<Layer>,
    pub pass_diffuse: PassBuffer,
    pub pass_z: PassBuffer,
    pub pre_draws: u32,
    pub post_draws: u32,
    pub erases: u32,
}
impl AppCanvas {
    /// Default ctor: no viewer, maps path from Config::Path.
    pub fn new(maps_dir: &str) -> Self {
        Self { maps_path: maps_dir.to_string(), ..Self::default() }
    }
    pub fn with_viewer(viewer: AppView) -> Self {
        Self { viewer: Some(viewer), ..Self::default() }
    }
    pub fn set_viewer(&mut self, viewer: Option<AppView>) { self.viewer = viewer; }
    pub fn width(&self) -> i32 { self.viewer.map(|v| v.width).unwrap_or(0) }
    pub fn height(&self) -> i32 { self.viewer.map(|v| v.height).unwrap_or(0) }
    pub fn border(&self) -> BBox2i { self.viewer.map(|v| v.border).unwrap_or_default() }
    pub fn thickness(&self) -> f32 { self.viewer.map(|v| v.thickness).unwrap_or(1.0) }
    pub fn scene_3d_bbox(&self) -> BBox3 {
        self.viewer.map(|v| v.scene_bbox).unwrap_or_default()
    }
    pub fn set_pass_diffuse(&mut self, buf: Option<Vec<f32>>, width: i32, height: i32) {
        self.pass_diffuse = PassBuffer { buf, width, height };
    }
    pub fn set_pass_z(&mut self, buf: Option<Vec<f32>>, width: i32, height: i32) {
        self.pass_z = PassBuffer { buf, width, height };
    }
    /// Base Canvas::preDraw.
    pub fn pre_draw(&mut self) { self.pre_draws += 1; }
    /// Upstream body is entirely `#if 0` (texture loading disabled).
    pub fn init(&mut self) {}
    /// Scale thickness of every displayed, present layer, then base postDraw.
    pub fn post_draw(&mut self) {
        let t = self.thickness();
        for layer in &mut self.layers {
            if !layer.displayed || !layer.present { continue; }
            layer.thickness_scale = t;
        }
        self.post_draws += 1;
    }
    pub fn erase(&mut self) { self.erases += 1; }
    /// Nearest-sample the diffuse pass into an RGB window; samples outside
    /// the pass rectangle stay zero. Scale factors map border space to
    /// pass space exactly as upstream.
    pub fn read_color_pixels(&self, x: i32, y: i32, w: i32, h: i32) -> ReadbackImage {
        let mut rgb = vec![0.0f32; (3 * w.max(0) * h.max(0)) as usize];
        if let Some(buf) = &self.pass_diffuse.buf {
            let b = self.border();
            let (rectx, recty) = (self.pass_diffuse.width, self.pass_diffuse.height);
            let xfac = rectx as f32 / (b.max[0] - b.min[0]) as f32;
            let yfac = recty as f32 / (b.max[1] - b.min[1]) as f32;
            for j in 0..h {
                let jj = ((y - b.min[1] + j) as f32 * yfac) as i32;
                if jj < 0 || jj >= recty { continue; }
                for i in 0..w {
                    let ii = ((x - b.min[0] + i) as f32 * xfac) as i32;
                    if ii < 0 || ii >= rectx { continue; }
                    let src = ((rectx * jj + ii) * 3) as usize;
                    let dst = ((w * j + i) * 3) as usize;
                    if src + 3 <= buf.len() && dst + 3 <= rgb.len() {
                        rgb[dst..dst + 3].copy_from_slice(&buf[src..src + 3]);
                    }
                }
            }
        }
        ReadbackImage { pixels: rgb, canvas_width: self.width(),
            canvas_height: self.height(), width: w, height: h, x, y }
    }
    /// Same sampling for the single-channel Z pass.
    pub fn read_depth_pixels(&self, x: i32, y: i32, w: i32, h: i32) -> ReadbackImage {
        let mut z = vec![0.0f32; (w.max(0) * h.max(0)) as usize];
        if let Some(buf) = &self.pass_z.buf {
            let b = self.border();
            let (rectx, recty) = (self.pass_z.width, self.pass_z.height);
            let xfac = rectx as f32 / (b.max[0] - b.min[0]) as f32;
            let yfac = recty as f32 / (b.max[1] - b.min[1]) as f32;
            for j in 0..h {
                let jj = ((y - b.min[1] + j) as f32 * yfac) as i32;
                if jj < 0 || jj >= recty { continue; }
                for i in 0..w {
                    let ii = ((x - b.min[0] + i) as f32 * xfac) as i32;
                    if ii < 0 || ii >= rectx { continue; }
                    let src = (rectx * jj + ii) as usize;
                    let dst = (w * j + i) as usize;
                    if src < buf.len() && dst < z.len() { z[dst] = buf[src]; }
                }
            }
        }
        ReadbackImage { pixels: z, canvas_width: self.width(),
            canvas_height: self.height(), width: w, height: h, x, y }
    }
    pub fn render_stroke(&self) -> StrokeRenderPath {
        if self.basic { StrokeRenderPath::Basic } else { StrokeRenderPath::Full }
    }
    /// Empty upstream.
    pub fn update(&mut self) {}
}
#[cfg(test)]
mod tests { use super::*;
    fn canvas() -> AppCanvas {
        let mut c = AppCanvas::with_viewer(AppView { width: 4, height: 4,
            border: BBox2i { min: [0, 0], max: [4, 4] }, thickness: 2.0,
            ..AppView::default() });
        // 2x2 diffuse pass, distinct RGB per pixel.
        c.set_pass_diffuse(Some((0..12).map(|i| i as f32).collect()), 2, 2);
        c.set_pass_z(Some(vec![10.0, 11.0, 12.0, 13.0]), 2, 2);
        c
    }
    #[test] fn readback_sampling() {
        let c = canvas();
        let img = c.read_color_pixels(0, 0, 4, 4);
        assert_eq!((img.canvas_width, img.width), (4, 4));
        // xfac = 2/4 = 0.5: columns map 0,0,1,1.
        assert_eq!(&img.pixels[0..3], &[0.0, 1.0, 2.0]);
        assert_eq!(&img.pixels[6..9], &[3.0, 4.0, 5.0]);
        let z = c.read_depth_pixels(2, 2, 2, 2);
        assert_eq!(z.pixels, vec![13.0, 13.0, 13.0, 13.0]);
        let out = c.read_depth_pixels(-8, 0, 2, 1); // fully left of pass
        assert_eq!(out.pixels, vec![0.0, 0.0]); }
    #[test] fn post_draw_and_stroke_path() {
        let mut c = canvas();
        c.layers = vec![Layer { displayed: true, present: true, thickness_scale: 0.0 },
                        Layer { displayed: false, present: true, thickness_scale: 0.0 },
                        Layer { displayed: true, present: false, thickness_scale: 0.0 }];
        c.post_draw();
        assert_eq!(c.layers[0].thickness_scale, 2.0);
        assert_eq!(c.layers[1].thickness_scale, 0.0);
        assert_eq!(c.render_stroke(), StrokeRenderPath::Full);
        c.basic = true;
        assert_eq!(c.render_stroke(), StrokeRenderPath::Basic); } }
