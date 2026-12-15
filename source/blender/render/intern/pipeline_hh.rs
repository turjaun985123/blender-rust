//! Conversion of `source/blender/render/intern/pipeline.hh`: forward
//! declarations plus the two helpers shared by pipeline and result code,
//! here as self-contained stand-ins with the helpers' real logic.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/pipeline.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct RenderData {
    pub xsch: i32,
    pub ysch: i32,
    pub size: i32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frame_step: i32,
    pub fps: i32,
    pub fps_base: f32,
    pub engine: String,
    pub scemode: i32,
    pub border: [f32; 4],
    pub use_border: bool,
    pub use_crop: bool,
    pub threads: i32,
}

impl Default for RenderData {
    fn default() -> Self {
        Self {
            xsch: 1920, ysch: 1080, size: 100, frame_start: 1, frame_end: 250,
            frame_step: 1, fps: 24, fps_base: 1.0,
            engine: "BLENDER_EEVEE_NEXT".into(), scemode: 0,
            border: [0.0, 0.0, 1.0, 1.0], use_border: false, use_crop: false, threads: 0,
        }
    }
}

impl RenderData {
    pub fn resolution(&self) -> (i32, i32) {
        let pct = self.size.clamp(1, 100) as f32 / 100.0;
        (((self.xsch as f32 * pct) as i32).max(1), ((self.ysch as f32 * pct) as i32).max(1))
    }
    pub fn frame_count(&self) -> i32 {
        if self.frame_end < self.frame_start || self.frame_step <= 0 { 0 }
        else { (self.frame_end - self.frame_start) / self.frame_step + 1 }
    }
    pub fn is_animation_range(&self) -> bool { self.frame_count() > 1 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderLayer {
    pub name: String,
    pub pass_names: Vec<String>,
    pub combined: Vec<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderResult {
    pub rectx: i32,
    pub recty: i32,
    pub layers: Vec<RenderLayer>,
    pub views: Vec<String>,
    pub tilerect: [i32; 4],
}

impl RenderResult {
    pub fn layer(&self, name: &str) -> Option<&RenderLayer> {
        self.layers.iter().find(|l| l.name == name)
    }
    pub fn is_stereo(&self) -> bool { self.views.len() > 1 }
}

#[derive(Clone, Debug, Default)]
pub struct Render {
    pub data: RenderData,
    pub single_view_layer: String,
    pub result: Option<RenderResult>,
}

pub const R_SINGLE_LAYER: i32 = 1 << 5;

/// Single-layer mode returns the named layer, else the first layer.
pub fn render_get_single_layer<'a>(re: &Render, rr: &'a RenderResult) -> Option<&'a RenderLayer> {
    if re.data.scemode & R_SINGLE_LAYER != 0 && !re.single_view_layer.is_empty() {
        if let Some(l) = rr.layer(&re.single_view_layer) { return Some(l); }
    }
    rr.layers.first()
}

/// Copy render settings, clamping values the pipeline assumes sane.
pub fn render_copy_renderdata(to: &mut RenderData, from: &RenderData) {
    *to = from.clone();
    to.xsch = to.xsch.max(1);
    to.ysch = to.ysch.max(1);
    to.size = to.size.clamp(1, 100);
    to.frame_step = to.frame_step.max(1);
    if to.fps <= 0 { to.fps = 24; }
    if to.fps_base <= 0.0 || !to.fps_base.is_finite() { to.fps_base = 1.0; }
    for v in to.border.iter_mut() { *v = v.clamp(0.0, 1.0); }
    if to.border[2] < to.border[0] { to.border.swap(0, 2); }
    if to.border[3] < to.border[1] { to.border.swap(1, 3); }
    to.threads = to.threads.max(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layer(name: &str) -> RenderLayer {
        RenderLayer { name: name.into(), pass_names: vec![], combined: vec![] }
    }
    #[test]
    fn single_layer_selection() {
        let rr = RenderResult { layers: vec![layer("A"), layer("B")], ..Default::default() };
        let mut re = Render::default();
        assert_eq!(render_get_single_layer(&re, &rr).unwrap().name, "A");
        re.data.scemode = R_SINGLE_LAYER;
        re.single_view_layer = "B".into();
        assert_eq!(render_get_single_layer(&re, &rr).unwrap().name, "B");
        re.single_view_layer = "missing".into();
        assert_eq!(render_get_single_layer(&re, &rr).unwrap().name, "A");
    }
    #[test]
    fn copy_sanitises() {
        let mut from = RenderData::default();
        from.xsch = -5; from.size = 400; from.frame_step = 0;
        from.border = [0.9, 0.8, 0.1, 0.2];
        let mut to = RenderData::default();
        render_copy_renderdata(&mut to, &from);
        assert_eq!((to.xsch, to.size, to.frame_step), (1, 100, 1));
        assert_eq!(to.border, [0.1, 0.2, 0.9, 0.8]);
        assert_eq!(RenderData::default().frame_count(), 250);
        assert_eq!(RenderData { size: 50, ..Default::default() }.resolution(), (960, 540));
    }
}
