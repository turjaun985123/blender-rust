//! Conversion of `source/blender/render/RE_pipeline.h`: render result
//! data model (views/layers/passes), the Render handle registry, result
//! acquire/release protocol, camera window matrices and output gates.
//! Actual frame/animation rendering, movie writing and GPU contexts are
//! stand-ins; the data model and protocol logic are real.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_pipeline.h";
pub const ORIGINAL_LINES: u32 = 509;
pub const STATUS: &str =
    "written-partial: frame/animation execution, movie/EXR IO and GPU contexts are stand-ins";

pub const MAX_ID_NAME: usize = 66;
pub const RE_MAXNAME: usize = (MAX_ID_NAME - 2) + 10;
pub const PASSNAME_COMBINED: &str = "Combined";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn is_empty(&self) -> bool { self.width() <= 0 || self.height() <= 0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }

#[derive(Clone, Debug, Default)]
pub struct ImBufStandIn {
    pub x: i32, pub y: i32, pub channels: i32,
    pub float_data: Vec<f32>,
    pub byte_data: Vec<u8>,
    pub has_gpu_texture: bool,
    pub colorspace: Option<String>,
}
impl ImBufStandIn {
    pub fn new_float(x: i32, y: i32, channels: i32) -> Self {
        ImBufStandIn { x, y, channels,
            float_data: vec![0.0; (x.max(0) * y.max(0) * channels.max(0)) as usize],
            ..Default::default() }
    }
    pub fn has_float(&self) -> bool { !self.float_data.is_empty() }
}

#[derive(Clone, Debug, Default)]
pub struct RenderView {
    pub name: String, // EXR_VIEW_MAXNAME 64
    pub ibuf: Option<ImBufStandIn>,
}

#[derive(Clone, Debug)]
pub struct RenderPass {
    pub channels: i32,
    pub name: String,
    pub chan_id: String,
    pub ibuf: Option<ImBufStandIn>,
    pub rectx: i32, pub recty: i32,
    pub fullname: String,
    pub view: String,
    pub view_id: i32,
}
impl RenderPass {
    pub fn new(name: &str, view: &str, view_id: i32, channels: i32,
               chan_id: &str, rectx: i32, recty: i32) -> Self {
        RenderPass { channels, name: name.into(), chan_id: chan_id.into(),
            ibuf: None, rectx, recty,
            fullname: render_result_full_channel_name("", name, chan_id),
            view: view.into(), view_id }
    }
    pub fn ensure_ibuf(&mut self) -> &mut ImBufStandIn {
        if self.ibuf.is_none() {
            self.ibuf = Some(ImBufStandIn::new_float(self.rectx, self.recty, self.channels));
        }
        self.ibuf.as_mut().unwrap()
    }
    pub fn set_buffer_data(&mut self, data: Vec<f32>) {
        let ibuf = self.ensure_ibuf();
        ibuf.float_data = data;
    }
    pub fn is_color(&self) -> bool {
        self.channels == 4 && self.chan_id != "XYZW"
            || self.channels == 3 && self.chan_id == "RGB"
    }
}

/// "Layer.Pass.Channel" style full name used by multilayer EXR.
pub fn render_result_full_channel_name(layer: &str, pass: &str, chan: &str) -> String {
    let mut s = String::new();
    if !layer.is_empty() { s.push_str(layer); s.push('.'); }
    s.push_str(pass);
    if !chan.is_empty() { s.push('.'); s.push_str(chan); }
    s.chars().take(63).collect()
}

#[derive(Clone, Debug, Default)]
pub struct RenderLayer {
    pub name: String,
    pub layflag: i32, pub passflag: i32, pub pass_xor: i32,
    pub rectx: i32, pub recty: i32,
    pub passes: Vec<RenderPass>,
}
impl RenderLayer {
    pub fn pass_by_name(&self, name: &str, view: &str) -> Option<&RenderPass> {
        self.passes.iter().find(|p| p.name == name
            && (view.is_empty() || p.view == view))
    }
    pub fn pass_by_name_mut(&mut self, name: &str, view: &str) -> Option<&mut RenderPass> {
        self.passes.iter_mut().find(|p| p.name == name
            && (view.is_empty() || p.view == view))
    }
    pub fn passes_have_name(&self) -> bool {
        self.passes.len() > 1 || self.passes.iter().any(|p| p.name != PASSNAME_COMBINED)
    }
}

#[derive(Clone, Debug, Default)]
pub struct StampData { pub entries: Vec<(String, String)> }

#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    /// Extra users; freed when a release brings this back through zero
    /// (upstream's off-by-one convention).
    pub user_counter: i32,
    pub rectx: i32, pub recty: i32,
    pub tilerect: Rcti,
    pub layers: Vec<RenderLayer>,
    pub views: Vec<RenderView>,
    pub active_layer: Option<usize>,
    pub framenr: i32,
    pub have_combined: bool,
    pub text: Option<String>,
    pub error: Option<String>,
    pub stamp_data: Option<StampData>,
    pub passes_allocated: bool,
}
impl RenderResult {
    pub fn new(rectx: i32, recty: i32) -> Self {
        RenderResult { rectx, recty,
            tilerect: Rcti { xmin: 0, xmax: rectx, ymin: 0, ymax: recty },
            ..Default::default() }
    }
    pub fn layer(&self, name: &str) -> Option<&RenderLayer> {
        self.layers.iter().find(|l| l.name == name)
    }
    pub fn layer_mut(&mut self, name: &str) -> &mut RenderLayer {
        if let Some(pos) = self.layers.iter().position(|l| l.name == name) {
            return &mut self.layers[pos];
        }
        self.layers.push(RenderLayer { name: name.into(),
            rectx: self.rectx, recty: self.recty, ..Default::default() });
        self.layers.last_mut().unwrap()
    }
    pub fn is_multiview(&self) -> bool { self.views.len() > 1 }
    pub fn is_stereo(&self) -> bool {
        self.views.iter().any(|v| v.name == "left")
            && self.views.iter().any(|v| v.name == "right")
    }
    pub fn view_by_id(&self, id: i32) -> Option<&RenderView> {
        self.views.get(id.max(0) as usize)
    }
    pub fn view_by_name(&self, name: &str) -> Option<&RenderView> {
        if name.is_empty() { return self.views.first(); }
        self.views.iter().find(|v| v.name == name)
    }
    pub fn has_single_layer(&self) -> bool { self.layers.len() <= 1 }
    pub fn layers_have_name(&self) -> bool { self.layers.len() > 1 }
    pub fn has_combined_layer(&self) -> bool {
        self.have_combined || self.layers.iter().any(|l|
            l.passes.iter().any(|p| p.name == PASSNAME_COMBINED))
    }
    pub fn has_float_pixels(&self) -> bool {
        self.layers.iter().flat_map(|l| &l.passes)
            .any(|p| p.ibuf.as_ref().map(|b| b.has_float()).unwrap_or(false))
    }
    pub fn create_render_pass(&mut self, layer: &str, name: &str, view: &str,
                              channels: i32, chan_id: &str) -> &mut RenderPass {
        let (rx, ry) = (self.rectx, self.recty);
        let view_id = self.views.iter().position(|v| v.name == view).unwrap_or(0) as i32;
        let rl = self.layer_mut(layer);
        if let Some(pos) = rl.passes.iter().position(|p| p.name == name && p.view == view) {
            return &mut rl.passes[pos];
        }
        rl.passes.push(RenderPass::new(name, view, view_id, channels, chan_id, rx, ry));
        self.passes_allocated = true;
        rl.passes.last_mut().unwrap()
    }
    /// Grease-pencil pass is a plain RGBA color pass.
    pub fn create_gp_pass(&mut self, layer: &str, view: &str) -> &mut RenderPass {
        self.create_render_pass(layer, "GreasePencil", view, 4, "RGBA")
    }
    pub fn duplicate(&self) -> RenderResult {
        let mut copy = self.clone();
        copy.user_counter = 0;
        copy
    }
    pub fn reference(&mut self) { self.user_counter += 1; }
    /// True when the caller should free the result.
    pub fn release(&mut self) -> bool {
        if self.user_counter == 0 { true }
        else { self.user_counter -= 1; false }
    }
    /// Combined pass of the active (or first) layer as 8-bit RGBA.
    pub fn result_get_32(&self, dst: &mut [u8]) {
        let layer = self.active_layer.and_then(|i| self.layers.get(i))
            .or_else(|| self.layers.first());
        let Some(pass) = layer.and_then(|l| l.pass_by_name(PASSNAME_COMBINED, ""))
            else { return };
        let Some(ibuf) = &pass.ibuf else { return };
        for (i, px) in ibuf.float_data.chunks(4).enumerate() {
            for c in 0..4 {
                if let Some(d) = dst.get_mut(i * 4 + c) {
                    *d = (px.get(c).copied().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderStats {
    pub cfra: i32,
    pub localview: bool,
    pub starttime: f64,
    pub lastframetime: f64,
    pub infostr: String,
    pub statstr: String,
    pub scene_name: String,
    pub mem_used: i32,
    pub mem_peak: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderKind { Scene, Preview, View, InteractiveCompositor }

#[derive(Clone, Debug)]
pub struct Render {
    pub owner: i64,
    pub kind: RenderKind,
    pub scene_id: Option<i64>,
    pub result: Option<RenderResult>,
    pub stats: RenderStats,
    pub camera_id: Option<i64>,
    pub override_camera_id: Option<i64>,
    pub active_view: String,
    pub thread_count: i32,
    pub display_callbacks: Vec<&'static str>,
    pub test_break: bool,
    pub persistent_data: bool,
    pub compositor_present: bool,
    pub seq_render_active: bool,
}
impl Render {
    pub fn new(owner: i64, kind: RenderKind) -> Self {
        Render { owner, kind, scene_id: None, result: None,
            stats: RenderStats::default(), camera_id: None,
            override_camera_id: None, active_view: String::new(),
            thread_count: 0, display_callbacks: Vec::new(),
            test_break: false, persistent_data: false,
            compositor_present: false, seq_render_active: false }
    }
    pub fn get_camera(&self) -> Option<i64> {
        self.override_camera_id.or(self.camera_id)
    }
    pub fn init_threadcount(&mut self, available: i32, fixed: i32) {
        self.thread_count = if fixed > 0 { fixed } else { available.max(1) };
    }
    pub fn clear_result(&mut self) { self.result = None; }
    pub fn swap_result(&mut self, other: &mut Option<RenderResult>) {
        std::mem::swap(&mut self.result, other);
    }
}

/// Registry of Render handles keyed by owner (scene datablock, area...).
/// Creating a render for an existing owner frees the old one.
#[derive(Default)]
pub struct RenderRegistry {
    renders: HashMap<i64, Render>,
}
impl RenderRegistry {
    pub fn new_render(&mut self, owner: i64, kind: RenderKind) -> &mut Render {
        self.renders.insert(owner, Render::new(owner, kind));
        self.renders.get_mut(&owner).unwrap()
    }
    pub fn get(&self, owner: i64) -> Option<&Render> { self.renders.get(&owner) }
    pub fn get_mut(&mut self, owner: i64) -> Option<&mut Render> {
        self.renders.get_mut(&owner)
    }
    pub fn free_render(&mut self, owner: i64) -> bool {
        self.renders.remove(&owner).is_some()
    }
    pub fn free_all(&mut self) { self.renders.clear(); }
    pub fn free_interactive_compositor_renders(&mut self) {
        self.renders.retain(|_, r| r.kind != RenderKind::InteractiveCompositor);
    }
    pub fn free_all_results(&mut self) {
        for r in self.renders.values_mut() { r.clear_result(); }
    }
    pub fn free_persistent_data(&mut self, scene_id: Option<i64>) {
        for r in self.renders.values_mut() {
            if scene_id.is_none() || r.scene_id == scene_id {
                r.persistent_data = false;
            }
        }
    }
    pub fn len(&self) -> usize { self.renders.len() }
    pub fn is_empty(&self) -> bool { self.renders.is_empty() }
}

/// Window (projection) matrix for a camera, with optional overscan
/// scaling of the view plane. Column-major 4x4 like Blender's winmat.
pub fn window_matrix(is_ortho: bool, viewplane: Rctf, clip_start: f32,
                     clip_end: f32, overscan: f32) -> [[f32; 4]; 4] {
    let cx = (viewplane.xmin + viewplane.xmax) * 0.5;
    let cy = (viewplane.ymin + viewplane.ymax) * 0.5;
    let hw = ((viewplane.xmax - viewplane.xmin) * 0.5 * (1.0 + overscan)).max(1e-6);
    let hh = ((viewplane.ymax - viewplane.ymin) * 0.5 * (1.0 + overscan)).max(1e-6);
    let mut m = [[0.0; 4]; 4];
    if is_ortho {
        m[0][0] = 1.0 / hw;
        m[1][1] = 1.0 / hh;
        m[2][2] = -2.0 / (clip_end - clip_start).max(1e-6);
        m[3][0] = -cx / hw;
        m[3][1] = -cy / hh;
        m[3][2] = -(clip_end + clip_start) / (clip_end - clip_start).max(1e-6);
        m[3][3] = 1.0;
    } else {
        // View plane is at z = -1 in camera space.
        m[0][0] = 1.0 / hw;
        m[1][1] = 1.0 / hh;
        m[2][0] = -cx / hw;
        m[2][1] = -cy / hh;
        m[2][2] = -(clip_end + clip_start) / (clip_end - clip_start).max(1e-6);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * clip_end * clip_start / (clip_end - clip_start).max(1e-6);
    }
    m
}

/// Saving output may be disabled only for animations when the scene
/// allows it; stills always may save.
pub fn disable_save_output_allowed(is_animation: bool, scene_allows: bool) -> bool {
    is_animation && scene_allows
}
pub fn is_rendering_allowed(has_scene: bool, has_camera: bool,
                            output_path_valid: bool) -> bool {
    has_scene && has_camera && output_path_valid
}
/// Generic objects render unless hidden for render.
pub fn allow_render_generic_object(hide_render: bool, is_placeholder: bool) -> bool {
    !hide_render && !is_placeholder
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn result_passes_views_and_release() {
        let mut rr = RenderResult::new(4, 4);
        rr.views.push(RenderView { name: "left".into(), ibuf: None });
        rr.views.push(RenderView { name: "right".into(), ibuf: None });
        assert!(rr.is_multiview() && rr.is_stereo());
        let pass = rr.create_render_pass("ViewLayer", "Combined", "left", 4, "RGBA");
        pass.set_buffer_data(vec![1.0; 4 * 4 * 4]);
        assert!(rr.has_combined_layer() && rr.has_float_pixels());
        assert!(rr.layer("ViewLayer").unwrap()
            .pass_by_name("Combined", "left").unwrap().is_color());
        rr.reference();
        assert!(!rr.release());
        assert!(rr.release());
    }
    #[test]
    fn registry_replaces_owner_and_frees_kinds() {
        let mut reg = RenderRegistry::default();
        reg.new_render(7, RenderKind::Scene);
        reg.new_render(7, RenderKind::Preview);
        assert_eq!(reg.len(), 1);
        reg.new_render(8, RenderKind::InteractiveCompositor);
        reg.free_interactive_compositor_renders();
        assert_eq!(reg.len(), 1);
        assert!(reg.free_render(7));
    }
    #[test]
    fn window_matrix_ortho_and_persp() {
        let vp = Rctf { xmin: -1.0, xmax: 1.0, ymin: -0.5, ymax: 0.5 };
        let o = window_matrix(true, vp, 0.1, 100.0, 0.0);
        assert_eq!(o[0][0], 1.0);
        assert_eq!(o[1][1], 2.0);
        assert_eq!(o[3][3], 1.0);
        let p = window_matrix(false, vp, 0.1, 100.0, 0.0);
        assert_eq!(p[2][3], -1.0);
        assert!(p[3][2] < 0.0);
    }
}
