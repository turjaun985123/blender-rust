//! Conversion of `source/blender/render/intern/render_types.h`: the
//! internal render state types. `BaseRender` is the common core (result,
//! engine, shared display), `ViewRender` the viewport flavour with no
//! tile highlight or compositor, and `Render` the full pipeline state.
//! GPU contexts and the compositor stay opaque handles, as upstream.

use std::sync::{Arc, Mutex, RwLock};

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/render_types.h";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str =
    "written-partial: GPU contexts, compositor and depsgraph are opaque handles";

pub const R_ANIMATION: i16 = 1 << 0;
pub const R_SKIP_WRITE: i16 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }

impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
}
impl Rctf {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
}

#[derive(Clone, Debug, Default)]
pub struct RenderStats {
    pub curfield: i32,
    pub curtilenr: i32,
    pub tottile: i32,
    pub lastframetime: f64,
    pub mem_used: f32,
    pub mem_peak: f32,
    pub info: String,
}

impl RenderStats {
    pub fn tile_progress(&self) -> f32 {
        if self.tottile <= 0 { 0.0 }
        else { (self.curtilenr as f32 / self.tottile as f32).clamp(0.0, 1.0) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    pub rectx: i32,
    pub recty: i32,
    pub layer_names: Vec<String>,
    pub view_names: Vec<String>,
    pub tilerect: Rcti,
    pub combined: Vec<f32>,
    pub has_gpu_texture_caches: bool,
    pub reference_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub xsch: i32,
    pub ysch: i32,
    pub size: i32,
    pub scemode: i32,
    pub engine: String,
    pub frame_start: i32,
    pub frame_end: i32,
}

/// Opaque display/GPU-context holder with the callback slots upstream
/// exposes; callbacks are boxed closures instead of function+handle pairs.
#[derive(Default)]
pub struct RenderDisplay {
    pub system_gpu_context: Option<u64>,
    pub blender_gpu_context: Option<u64>,
    pub draw_locked: bool,
    pub break_requested: bool,
    pub last_progress: f32,
    pub display_update_cb: Option<Box<dyn FnMut(&RenderResult) + Send>>,
    pub stats_draw_cb: Option<Box<dyn FnMut(&RenderStats) + Send>>,
    pub progress_cb: Option<Box<dyn FnMut(f32) + Send>>,
    pub draw_lock_cb: Option<Box<dyn FnMut(bool) + Send>>,
    pub test_break_cb: Option<Box<dyn FnMut() -> bool + Send>>,
}

/// Common core shared by viewport and pipeline renders.
pub struct BaseRender {
    pub result: RwLock<Option<RenderResult>>,
    pub engine_id: Option<String>,
    pub engine_draw_mutex: Mutex<()>,
    pub display: Option<Arc<Mutex<RenderDisplay>>>,
    pub display_shared: bool,
}

impl Default for BaseRender {
    fn default() -> Self {
        Self {
            result: RwLock::new(None),
            engine_id: None,
            engine_draw_mutex: Mutex::new(()),
            display: None,
            display_shared: false,
        }
    }
}

/// Behaviour distinguishing the two render flavours.
pub trait BaseRenderKind {
    fn has_tile_highlight(&self) -> bool;
    fn compositor_execute(&mut self) {}
    fn compositor_free(&mut self) {}
    fn prepare_viewlayer(&mut self, view_layer: &str) -> bool {
        let _ = view_layer;
        true
    }
}

pub struct ViewRender {
    pub base: BaseRender,
}

impl Default for ViewRender {
    fn default() -> Self { Self { base: BaseRender::default() } }
}

impl BaseRenderKind for ViewRender {
    fn has_tile_highlight(&self) -> bool { false }
}

/// Full pipeline render state: everything read-only during rendering.
pub struct Render {
    pub base: BaseRender,
    pub owner: u64,
    pub flag: i16,
    pub ok: bool,
    pub pushedresult: Option<RenderResult>,
    pub fullresult: Vec<RenderResult>,
    pub result_has_gpu_texture_caches: bool,
    pub winx: i32,
    pub winy: i32,
    pub disprect: Rcti,
    pub viewplane: Rctf,
    pub rectx: i32,
    pub recty: i32,
    pub winmat: [[f32; 4]; 4],
    pub clip_start: f32,
    pub clip_end: f32,
    pub scene_name: String,
    pub data: RenderData,
    pub single_view_layer: String,
    pub camera_override: Option<String>,
    pub highlighted_tiles: Vec<Rcti>,
    pub has_compositor: bool,
    pub prepare_viewlayer_cb: Option<Box<dyn FnMut(&str) -> bool + Send>>,
    pub stats: RenderStats,
    pub reports: Vec<String>,
    pub movie_writer_count: usize,
    pub viewname: String,
}

impl Default for Render {
    fn default() -> Self {
        Self {
            base: BaseRender::default(), owner: 0, flag: 0, ok: false,
            pushedresult: None, fullresult: Vec::new(),
            result_has_gpu_texture_caches: false,
            winx: 0, winy: 0, disprect: Rcti::default(), viewplane: Rctf::default(),
            rectx: 0, recty: 0, winmat: [[0.0; 4]; 4],
            clip_start: 0.0, clip_end: 0.0, scene_name: String::new(),
            data: RenderData::default(), single_view_layer: String::new(),
            camera_override: None, highlighted_tiles: Vec::new(),
            has_compositor: false, prepare_viewlayer_cb: None,
            stats: RenderStats::default(), reports: Vec::new(),
            movie_writer_count: 0, viewname: String::new(),
        }
    }
}

impl Render {
    pub fn is_animation(&self) -> bool { self.flag & R_ANIMATION != 0 }
    pub fn skip_write(&self) -> bool { self.flag & R_SKIP_WRITE != 0 }
    /// Pixel count of the full window; widened before multiplying, as
    /// upstream warns, so 16k+ resolutions cannot overflow.
    pub fn window_pixels(&self) -> i64 { self.winx as i64 * self.winy as i64 }
    pub fn highlight_tile(&mut self, tile: Rcti) {
        if !self.highlighted_tiles.contains(&tile) {
            self.highlighted_tiles.push(tile);
        }
    }
    pub fn unhighlight_tile(&mut self, tile: Rcti) {
        self.highlighted_tiles.retain(|t| *t != tile);
    }
}

impl BaseRenderKind for Render {
    fn has_tile_highlight(&self) -> bool { true }
    fn compositor_free(&mut self) { self.has_compositor = false; }
    fn prepare_viewlayer(&mut self, view_layer: &str) -> bool {
        match self.prepare_viewlayer_cb.as_mut() {
            Some(cb) => cb(view_layer),
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flavours_differ() {
        let view = ViewRender::default();
        let mut full = Render::default();
        assert!(!view.has_tile_highlight());
        assert!(full.has_tile_highlight());
        full.flag = R_ANIMATION | R_SKIP_WRITE;
        assert!(full.is_animation() && full.skip_write());
        full.winx = 16384;
        full.winy = 16384;
        assert_eq!(full.window_pixels(), 268_435_456);
    }

    #[test]
    fn prepare_viewlayer_callback_can_abort() {
        let mut full = Render::default();
        assert!(full.prepare_viewlayer("ViewLayer"));
        full.prepare_viewlayer_cb = Some(Box::new(|name| name != "Bad"));
        assert!(full.prepare_viewlayer("ViewLayer"));
        assert!(!full.prepare_viewlayer("Bad"));
    }

    #[test]
    fn tile_highlight_set_semantics() {
        let mut full = Render::default();
        let tile = Rcti { xmin: 0, xmax: 64, ymin: 0, ymax: 64 };
        full.highlight_tile(tile);
        full.highlight_tile(tile);
        assert_eq!(full.highlighted_tiles.len(), 1);
        full.unhighlight_tile(tile);
        assert!(full.highlighted_tiles.is_empty());
        assert_eq!(RenderStats { curtilenr: 3, tottile: 4, ..Default::default() }
            .tile_progress(), 0.75);
    }
}
