//! Conversion of `source/blender/render/intern/engine.cc`: the render
//! engine registry and the engine-facing result protocol — begin a tile
//! result, fill passes, update (merge) it into the pipeline result, end
//! it — plus stats/progress/report plumbing, bake result conversion,
//! tile highlighting, GPU-context state and viewport pause handling.
//! Python engines and depsgraphs are stand-ins; the protocol logic,
//! registry and merging are real.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/engine.cc";
pub const ORIGINAL_LINES: u32 = 1456;
pub const STATUS: &str =
    "written-partial: Python engine callbacks, depsgraph and GPU context are stand-ins";

// ---- shared stand-in types --------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
}

#[derive(Clone, Debug)]
pub struct RenderPass {
    pub name: String,
    pub view: String,
    pub channels: i32,
    pub rect: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderLayer {
    pub name: String,
    pub passes: Vec<RenderPass>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    pub rectx: i32,
    pub recty: i32,
    pub tilerect: Rcti,
    pub layers: Vec<RenderLayer>,
    pub views: Vec<String>,
}

impl RenderResult {
    pub fn new(rectx: i32, recty: i32, tilerect: Rcti) -> Self {
        Self { rectx, recty, tilerect, ..Default::default() }
    }
    pub fn layer_mut(&mut self, name: &str) -> &mut RenderLayer {
        if let Some(pos) = self.layers.iter().position(|l| l.name == name) {
            return &mut self.layers[pos];
        }
        self.layers.push(RenderLayer { name: name.into(), passes: vec![] });
        self.layers.last_mut().unwrap()
    }
    pub fn add_pass(&mut self, layer: &str, name: &str, view: &str, channels: i32) {
        let (rx, ry) = (self.rectx, self.recty);
        let layer = self.layer_mut(layer);
        if layer.passes.iter().any(|p| p.name == name && p.view == view) {
            return;
        }
        layer.passes.push(RenderPass {
            name: name.into(), view: view.into(), channels,
            rect: vec![0.0; (rx.max(0) * ry.max(0) * channels.max(1)) as usize],
        });
    }
    pub fn pass(&self, layer: &str, name: &str, view: &str) -> Option<&RenderPass> {
        self.layers.iter().find(|l| l.name == layer)
            .and_then(|l| l.passes.iter().find(|p| p.name == name && p.view == view))
    }
}

// ---- engine registry ----------------------------------------------------

#[derive(Clone, Debug)]
pub struct RenderEngineType {
    pub idname: String,
    pub name: String,
    pub is_external: bool, // Python-registered
    pub supports_preview: bool,
    pub use_shading_nodes_custom: bool,
    pub use_persistent_data: bool,
}

static REGISTRY: Mutex<Option<HashMap<String, RenderEngineType>>> = Mutex::new(None);

fn with_registry<R>(f: impl FnOnce(&mut HashMap<String, RenderEngineType>) -> R) -> R {
    let mut guard = REGISTRY.lock().unwrap();
    f(guard.get_or_insert_with(HashMap::new))
}

/// `RE_engines_init`: register the built-in engines.
pub fn re_engines_init() {
    with_registry(|reg| {
        for (id, name) in [("BLENDER_EEVEE_NEXT", "Eevee"),
                           ("CYCLES", "Cycles"),
                           ("BLENDER_WORKBENCH", "Workbench")] {
            reg.entry(id.into()).or_insert_with(|| RenderEngineType {
                idname: id.into(), name: name.into(), is_external: false,
                supports_preview: true, use_shading_nodes_custom: true,
                use_persistent_data: false,
            });
        }
    });
}

pub fn re_engines_exit() {
    *REGISTRY.lock().unwrap() = None;
}

pub fn re_engines_register(engine_type: RenderEngineType) {
    with_registry(|reg| { reg.insert(engine_type.idname.clone(), engine_type); });
}

pub fn re_engines_find(idname: &str) -> Option<RenderEngineType> {
    with_registry(|reg| reg.get(idname).cloned())
}

pub fn re_engines_is_registered(idname: &str) -> bool {
    with_registry(|reg| reg.contains_key(idname))
}

// ---- engine instance ----------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuContextState { None, Created, Enabled, Locked }

#[derive(Debug, Default)]
pub struct RenderStats {
    pub stats: String,
    pub info: String,
    pub mem_used: f32,
    pub mem_peak: f32,
}

pub struct RenderEngine {
    pub engine_type: RenderEngineType,
    pub result: Option<RenderResult>,
    pub active_view: String,
    pub progress: f32,
    pub stats: RenderStats,
    pub reports: Vec<(i32, String)>,
    pub error_message: String,
    pub break_requested: bool,
    pub depsgraph_ready: bool,
    pub persistent_data: bool,
    pub highlighted_tiles: Vec<Rcti>,
    pub gpu_context: GpuContextState,
    pub draw_acquired: bool,
    pub view_paused: bool,
    pub view_auto_paused: bool,
    pub frame: i32,
    pub subframe: f32,
    pub registered_passes: Vec<(String, String, i32)>, // layer, name, channels
}

impl RenderEngine {
    pub fn is_external(&self) -> bool { self.engine_type.is_external }
}

pub fn re_engine_create(engine_type: RenderEngineType) -> RenderEngine {
    RenderEngine {
        persistent_data: engine_type.use_persistent_data,
        engine_type,
        result: None,
        active_view: String::new(),
        progress: 0.0,
        stats: RenderStats::default(),
        reports: Vec::new(),
        error_message: String::new(),
        break_requested: false,
        depsgraph_ready: false,
        highlighted_tiles: Vec::new(),
        gpu_context: GpuContextState::None,
        draw_acquired: false,
        view_paused: false,
        view_auto_paused: false,
        frame: 1,
        subframe: 0.0,
        registered_passes: Vec::new(),
    }
}

fn engine_depsgraph_free(engine: &mut RenderEngine) {
    engine.depsgraph_ready = false;
}

/// `RE_engine_free`: tear down depsgraph, result, GPU context, highlight.
pub fn re_engine_free(engine: &mut RenderEngine) {
    engine_depsgraph_free(engine);
    engine.result = None;
    engine.highlighted_tiles.clear();
    re_engine_gpu_context_destroy(engine);
    engine.draw_acquired = false;
}

// ---- result protocol ----------------------------------------------------

/// The pipeline side an engine writes into.
#[derive(Default)]
pub struct Render {
    pub result: Option<RenderResult>,
    pub rectx: i32,
    pub recty: i32,
    pub layer_names: Vec<String>,
    pub view_names: Vec<String>,
    pub engine_id: String,
    pub camera_shift_x: f32,
    pub use_spherical_stereo: bool,
    pub tiles: Vec<Rcti>,
}

pub fn re_engine_is_external(re: &Render) -> bool {
    re_engines_find(&re.engine_id).map(|t| t.is_external).unwrap_or(false)
}

/// `RE_engine_begin_result`: create a tile result with the layer's
/// Combined pass and highlight the tile. Coordinates are full-image;
/// the tile result itself is tile-sized.
pub fn re_engine_begin_result(
    engine: &mut RenderEngine, re: &Render,
    x: i32, y: i32, w: i32, h: i32, layer: &str, view: &str,
) -> RenderResult {
    let tilerect = Rcti { xmin: x, xmax: x + w, ymin: y, ymax: y + h };
    let mut rr = RenderResult::new(w, h, tilerect);
    rr.views = vec![view.to_string()];
    rr.add_pass(layer, "Combined", view, 4);
    for (reg_layer, name, channels) in &engine.registered_passes {
        if reg_layer == layer {
            rr.add_pass(layer, name, view, *channels);
        }
    }
    let _ = re;
    if !engine.highlighted_tiles.contains(&tilerect) {
        engine.highlighted_tiles.push(tilerect);
    }
    rr
}

/// Merge a tile result into the full result (thread-safe entry point in
/// upstream; here the caller owns the lock, the merge itself is exact).
fn re_merge_result_thread_safe(re: &mut Render, part: &RenderResult) {
    let full = re.result.get_or_insert_with(|| {
        let mut rr = RenderResult::new(
            re.rectx, re.recty,
            Rcti { xmin: 0, xmax: re.rectx, ymin: 0, ymax: re.recty });
        rr.views = re.view_names.clone();
        for layer in &re.layer_names {
            rr.add_pass(layer, "Combined", "", 4);
        }
        rr
    });
    for part_layer in &part.layers {
        for part_pass in &part_layer.passes {
            // Ensure the destination pass exists with matching view.
            let view = if part_pass.view.is_empty() {
                String::new()
            } else {
                part_pass.view.clone()
            };
            if full.pass(&part_layer.name, &part_pass.name, &view).is_none() {
                full.add_pass(&part_layer.name, &part_pass.name, &view,
                              part_pass.channels);
            }
            let ch = part_pass.channels.max(1) as usize;
            let (fw, fh) = (full.rectx, full.recty);
            let layer = full.layer_mut(&part_layer.name);
            let pass = layer.passes.iter_mut()
                .find(|p| p.name == part_pass.name && p.view == view).unwrap();
            for ty in 0..part.recty {
                let dy = part.tilerect.ymin + ty;
                if dy < 0 || dy >= fh { continue; }
                for tx in 0..part.rectx {
                    let dx = part.tilerect.xmin + tx;
                    if dx < 0 || dx >= fw { continue; }
                    let src = ((ty * part.rectx + tx) as usize) * ch;
                    let dst = ((dy * fw + dx) as usize) * ch;
                    if src + ch <= part_pass.rect.len() && dst + ch <= pass.rect.len() {
                        pass.rect[dst..dst + ch]
                            .copy_from_slice(&part_pass.rect[src..src + ch]);
                    }
                }
            }
        }
    }
}

/// `RE_engine_update_result`: merge without ending (progressive render).
pub fn re_engine_update_result(engine: &mut RenderEngine, re: &mut Render,
                               result: &RenderResult) {
    re_merge_result_thread_safe(re, result);
    engine.result = re.result.clone();
}

/// `RE_engine_add_pass`: add a pass to a live tile result.
pub fn re_engine_add_pass(result: &mut RenderResult, name: &str, channels: i32,
                          layer: &str, view: &str) {
    result.add_pass(layer, name, view, channels);
}

/// `RE_engine_end_result`: final merge, unhighlight, optional cancel
/// discards the tile instead of merging.
pub fn re_engine_end_result(engine: &mut RenderEngine, re: &mut Render,
                            result: RenderResult, cancel: bool) {
    engine.highlighted_tiles.retain(|t| *t != result.tilerect);
    if !cancel {
        re_merge_result_thread_safe(re, &result);
        engine.result = re.result.clone();
    }
}

pub fn re_engine_get_result<'a>(engine: &'a RenderEngine) -> Option<&'a RenderResult> {
    engine.result.as_ref()
}

pub fn re_engine_test_break(engine: &RenderEngine) -> bool {
    engine.break_requested
}

pub fn re_engine_update_stats(engine: &mut RenderEngine, stats: &str, info: &str) {
    engine.stats.stats = stats.into();
    engine.stats.info = info.into();
}

pub fn re_engine_update_progress(engine: &mut RenderEngine, progress: f32) {
    engine.progress = progress.clamp(0.0, 1.0);
}

pub fn re_engine_update_memory_stats(engine: &mut RenderEngine, used: f32, peak: f32) {
    engine.stats.mem_used = used.max(0.0);
    engine.stats.mem_peak = peak.max(engine.stats.mem_used);
}

pub fn re_engine_report(engine: &mut RenderEngine, report_type: i32, msg: &str) {
    engine.reports.push((report_type, msg.into()));
}

pub fn re_engine_set_error_message(engine: &mut RenderEngine, msg: &str) {
    engine.error_message = msg.into();
    if !msg.is_empty() {
        engine.reports.push((1, msg.into())); // error report
    }
}

pub fn re_engine_pass_by_index_get<'a>(
    result: &'a RenderResult, layer_name: &str, index: usize,
) -> Option<&'a RenderPass> {
    result.layers.iter().find(|l| l.name == layer_name)
        .and_then(|l| l.passes.get(index))
}

pub fn re_engine_active_view_get(engine: &RenderEngine) -> &str {
    &engine.active_view
}

pub fn re_engine_active_view_set(engine: &mut RenderEngine, view: &str) {
    engine.active_view = view.into();
}

/// Camera shift, adjusted for spherical stereo (half shift per eye).
pub fn re_engine_get_camera_shift_x(re: &Render, use_spherical_stereo: bool) -> f32 {
    if use_spherical_stereo && re.use_spherical_stereo {
        re.camera_shift_x * 0.5
    } else {
        re.camera_shift_x
    }
}

pub fn re_engine_get_spherical_stereo(re: &Render) -> bool {
    re.use_spherical_stereo
}

pub fn re_engine_get_current_tiles(re: &Render) -> &[Rcti] {
    &re.tiles
}

pub fn re_engine_use_persistent_data(engine: &RenderEngine) -> bool {
    engine.persistent_data
}

fn engine_keep_depsgraph(engine: &RenderEngine) -> bool {
    engine.persistent_data && engine.depsgraph_ready
}

fn engine_depsgraph_init(engine: &mut RenderEngine) {
    if !engine_keep_depsgraph(engine) {
        engine.depsgraph_ready = true;
    }
}

fn engine_depsgraph_exit(engine: &mut RenderEngine) {
    if !engine.persistent_data {
        engine_depsgraph_free(engine);
    }
}

/// `RE_engine_frame_set`: move to a frame, invalidating nothing unless
/// the frame actually changed.
pub fn re_engine_frame_set(engine: &mut RenderEngine, frame: i32, subframe: f32) -> bool {
    let changed = engine.frame != frame || (engine.subframe - subframe).abs() > 1e-6;
    engine.frame = frame;
    engine.subframe = subframe;
    changed
}

// ---- bake conversion ------------------------------------------------------

/// Bake target image stand-in.
#[derive(Clone, Debug, Default)]
pub struct BakeImage {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub pixels: Vec<f32>,
}

/// Wrap a bake image as a one-layer result for the engine protocol.
pub fn render_result_from_bake(image: &BakeImage) -> RenderResult {
    let mut rr = RenderResult::new(
        image.width, image.height,
        Rcti { xmin: 0, xmax: image.width, ymin: 0, ymax: image.height });
    rr.add_pass("Bake", "Combined", "", image.channels);
    if let Some(pass) = rr.layers[0].passes.first_mut() {
        let n = pass.rect.len().min(image.pixels.len());
        pass.rect[..n].copy_from_slice(&image.pixels[..n]);
    }
    rr
}

/// Write a result's Combined pass back into the bake image.
pub fn render_result_to_bake(result: &RenderResult, image: &mut BakeImage) {
    if let Some(pass) = result.pass("Bake", "Combined", "") {
        let n = image.pixels.len().min(pass.rect.len());
        image.pixels[..n].copy_from_slice(&pass.rect[..n]);
    }
}

pub fn re_bake_has_engine(re: &Render) -> bool {
    re_engines_is_registered(&re.engine_id)
}

/// `RE_bake_engine`: run the bake callback through the result protocol.
pub fn re_bake_engine(
    engine: &mut RenderEngine, image: &mut BakeImage,
    bake: &mut dyn FnMut(&mut RenderResult) -> bool,
) -> bool {
    engine_depsgraph_init(engine);
    let mut rr = render_result_from_bake(image);
    let ok = bake(&mut rr) && !re_engine_test_break(engine);
    if ok {
        render_result_to_bake(&rr, image);
    }
    engine_depsgraph_exit(engine);
    ok
}

// ---- full render drive ----------------------------------------------------

/// Register a pass the engine will produce for a layer
/// (`RE_engine_register_pass` / update-passes path).
pub fn re_engine_register_pass(engine: &mut RenderEngine, layer: &str,
                               name: &str, channels: i32) {
    let entry = (layer.to_string(), name.to_string(), channels);
    if !engine.registered_passes.contains(&entry) {
        engine.registered_passes.push(entry);
    }
}

pub fn re_engine_free_blender_memory(engine: &mut RenderEngine) {
    engine.result = None;
    engine.highlighted_tiles.clear();
}

/// Render one view layer tile by tile through `render_tile`, honouring
/// break requests between tiles. Returns tiles completed.
pub fn engine_render_view_layer(
    engine: &mut RenderEngine, re: &mut Render, layer: &str,
    render_tile: &mut dyn FnMut(&mut RenderResult),
) -> usize {
    let tiles = if re.tiles.is_empty() {
        vec![Rcti { xmin: 0, xmax: re.rectx, ymin: 0, ymax: re.recty }]
    } else {
        re.tiles.clone()
    };
    let total = tiles.len();
    let mut done = 0;
    for tile in tiles {
        if re_engine_test_break(engine) { break; }
        let view = engine.active_view.clone();
        let mut rr = re_engine_begin_result(
            engine, re, tile.xmin, tile.ymin, tile.width(), tile.height(),
            layer, &view);
        render_tile(&mut rr);
        re_engine_end_result(engine, re, rr, false);
        done += 1;
        re_engine_update_progress(engine, done as f32 / total as f32);
    }
    done
}

/// `RE_engine_render`: all layers (or just the active one), with
/// depsgraph init/exit around the drive.
pub fn re_engine_render(
    engine: &mut RenderEngine, re: &mut Render, do_all: bool,
    render_tile: &mut dyn FnMut(&mut RenderResult),
) -> bool {
    engine_depsgraph_init(engine);
    engine.progress = 0.0;
    let layers = if do_all {
        re.layer_names.clone()
    } else {
        vec![re.layer_names.first().cloned().unwrap_or_else(|| "ViewLayer".into())]
    };
    for layer in &layers {
        engine_render_view_layer(engine, re, layer, render_tile);
        if re_engine_test_break(engine) { break; }
    }
    engine_depsgraph_exit(engine);
    !re_engine_test_break(engine)
}

// ---- draw / GPU / pause ---------------------------------------------------

pub fn re_engine_draw_acquire(engine: &mut RenderEngine) -> bool {
    if engine.draw_acquired { return false; }
    engine.draw_acquired = true;
    true
}

pub fn re_engine_draw_release(engine: &mut RenderEngine) {
    engine.draw_acquired = false;
}

pub fn re_engine_tile_highlight_set(engine: &mut RenderEngine, tile: Rcti, highlight: bool) {
    if highlight {
        if !engine.highlighted_tiles.contains(&tile) {
            engine.highlighted_tiles.push(tile);
        }
    } else {
        engine.highlighted_tiles.retain(|t| *t != tile);
    }
}

pub fn re_engine_tile_highlight_clear_all(engine: &mut RenderEngine) {
    engine.highlighted_tiles.clear();
}

pub fn re_engine_gpu_context_create(engine: &mut RenderEngine) -> bool {
    if engine.gpu_context == GpuContextState::None {
        engine.gpu_context = GpuContextState::Created;
    }
    true
}

pub fn re_engine_gpu_context_destroy(engine: &mut RenderEngine) {
    engine.gpu_context = GpuContextState::None;
}

pub fn re_engine_gpu_context_enable(engine: &mut RenderEngine) -> bool {
    if engine.gpu_context == GpuContextState::None
        && !re_engine_gpu_context_create(engine) {
        return false;
    }
    engine.gpu_context = GpuContextState::Enabled;
    true
}

pub fn re_engine_gpu_context_disable(engine: &mut RenderEngine) {
    if engine.gpu_context == GpuContextState::Enabled
        || engine.gpu_context == GpuContextState::Locked {
        engine.gpu_context = GpuContextState::Created;
    }
}

pub fn re_engine_gpu_context_lock(engine: &mut RenderEngine) {
    if engine.gpu_context == GpuContextState::Enabled {
        engine.gpu_context = GpuContextState::Locked;
    }
}

pub fn re_engine_gpu_context_unlock(engine: &mut RenderEngine) {
    if engine.gpu_context == GpuContextState::Locked {
        engine.gpu_context = GpuContextState::Enabled;
    }
}

pub fn re_engine_view_pause_set(engine: &mut RenderEngine, pause: bool) {
    engine.view_paused = pause;
}

pub fn re_engine_view_pause_get(engine: &RenderEngine) -> bool {
    engine.view_paused || engine.view_auto_paused
}

pub fn re_engine_view_auto_pause_set(engine: &mut RenderEngine, pause: bool) {
    engine.view_auto_paused = pause;
}

/// Notify of a pause-state change; returns the effective pause state.
pub fn re_engine_view_pause_notify(engine: &RenderEngine) -> bool {
    re_engine_view_pause_get(engine)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine() -> (RenderEngine, Render) {
        re_engines_init();
        let ty = re_engines_find("CYCLES").unwrap();
        let engine = re_engine_create(ty);
        let re = Render {
            rectx: 16, recty: 16,
            layer_names: vec!["ViewLayer".into()],
            view_names: vec![String::new()],
            engine_id: "CYCLES".into(),
            tiles: vec![
                Rcti { xmin: 0, xmax: 8, ymin: 0, ymax: 16 },
                Rcti { xmin: 8, xmax: 16, ymin: 0, ymax: 16 },
            ],
            ..Default::default()
        };
        (engine, re)
    }

    #[test]
    fn registry() {
        re_engines_init();
        assert!(re_engines_is_registered("CYCLES"));
        assert!(!re_engines_is_registered("NOPE"));
        re_engines_register(RenderEngineType {
            idname: "MY_ENGINE".into(), name: "Mine".into(), is_external: true,
            supports_preview: false, use_shading_nodes_custom: false,
            use_persistent_data: true,
        });
        assert!(re_engines_find("MY_ENGINE").unwrap().is_external);
    }

    #[test]
    fn tile_protocol_merges() {
        let (mut engine, mut re) = test_engine();
        let done = engine_render_view_layer(&mut engine, &mut re, "ViewLayer",
            &mut |rr| {
                for v in rr.layers[0].passes[0].rect.iter_mut() { *v = 0.75; }
            });
        assert_eq!(done, 2);
        assert!(engine.highlighted_tiles.is_empty());
        let result = re.result.as_ref().unwrap();
        let pass = result.pass("ViewLayer", "Combined", "").unwrap();
        assert!(pass.rect.iter().all(|v| *v == 0.75));
        assert_eq!(engine.progress, 1.0);
    }

    #[test]
    fn cancel_discards_and_break_stops() {
        let (mut engine, mut re) = test_engine();
        let mut rr = re_engine_begin_result(&mut engine, &re, 0, 0, 8, 16,
                                            "ViewLayer", "");
        for v in rr.layers[0].passes[0].rect.iter_mut() { *v = 1.0; }
        re_engine_end_result(&mut engine, &mut re, rr, true);
        assert!(re.result.is_none());
        engine.break_requested = true;
        assert!(!re_engine_render(&mut engine, &mut re, true, &mut |_| {}));
    }

    #[test]
    fn bake_roundtrip_and_gpu_states() {
        let (mut engine, _re) = test_engine();
        let mut image = BakeImage { width: 4, height: 4, channels: 4,
                                    pixels: vec![0.0; 64] };
        let ok = re_bake_engine(&mut engine, &mut image, &mut |rr| {
            for v in rr.layers[0].passes[0].rect.iter_mut() { *v = 0.5; }
            true
        });
        assert!(ok && image.pixels.iter().all(|v| *v == 0.5));
        assert!(re_engine_gpu_context_enable(&mut engine));
        re_engine_gpu_context_lock(&mut engine);
        assert_eq!(engine.gpu_context, GpuContextState::Locked);
        re_engine_gpu_context_unlock(&mut engine);
        re_engine_gpu_context_disable(&mut engine);
        assert_eq!(engine.gpu_context, GpuContextState::Created);
        re_engine_free(&mut engine);
        assert_eq!(engine.gpu_context, GpuContextState::None);
    }

    #[test]
    fn stats_progress_pause() {
        let (mut engine, _re) = test_engine();
        re_engine_update_progress(&mut engine, 1.4);
        assert_eq!(engine.progress, 1.0);
        re_engine_update_memory_stats(&mut engine, 100.0, 50.0);
        assert_eq!(engine.stats.mem_peak, 100.0);
        re_engine_view_auto_pause_set(&mut engine, true);
        assert!(re_engine_view_pause_get(&engine));
        assert!(re_engine_frame_set(&mut engine, 2, 0.0));
        assert!(!re_engine_frame_set(&mut engine, 2, 0.0));
    }
}
