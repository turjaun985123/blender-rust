//! Conversion of `source/blender/render/intern/pipeline.cc`: the render
//! pipeline driver. Owns the registry of `Render` instances keyed by
//! owner, result acquisition/swapping, state initialisation (resolution,
//! border, view plane), camera/compositor validity checks, the frame and
//! animation drives, output-write decisions and preview rendering.
//! Compositor, sequencer, movie writing and EXR IO are stand-in hooks;
//! the orchestration and decision logic around them is implemented.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/pipeline.cc";
pub const ORIGINAL_LINES: u32 = 2969;
pub const STATUS: &str = "written-partial: compositor, sequencer, movie writer and EXR IO are hooks";

// ---- stand-in types -----------------------------------------------------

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
    pub layers: Vec<RenderLayer>,
    pub views: Vec<String>,
    pub combined: Vec<f32>, // first view RGBA
    pub reference_count: i32,
    pub stamp_data: Vec<(String, String)>,
}

impl RenderResult {
    pub fn layer(&self, name: &str) -> Option<&RenderLayer> {
        self.layers.iter().find(|l| l.name == name)
    }
    pub fn is_multiview(&self) -> bool { self.views.len() > 1 }
}

#[derive(Clone, Debug)]
pub struct ViewLayer {
    pub name: String,
    pub use_render: bool,
    pub passes: Vec<(String, i32)>,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub name: String,
    pub camera: Option<String>,
    pub view_layers: Vec<ViewLayer>,
    pub has_compositor_nodes: bool,
    pub compositor_has_output: bool,
    pub compositor_needs_scene_render: bool,
    pub has_sequencer: bool,
    pub sequencer_has_strips: bool,
    pub frame_current: i32,
    pub use_multiview: bool,
    pub views: Vec<String>,
    pub active_view: String,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            name: "Scene".into(), camera: Some("Camera".into()),
            view_layers: vec![ViewLayer {
                name: "ViewLayer".into(), use_render: true,
                passes: vec![("Combined".into(), 4)],
            }],
            has_compositor_nodes: false, compositor_has_output: false,
            compositor_needs_scene_render: true,
            has_sequencer: false, sequencer_has_strips: false,
            frame_current: 1, use_multiview: false,
            views: vec![String::new()], active_view: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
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
    pub use_compositing: bool,
    pub use_sequencer: bool,
    pub use_stamp: bool,
    pub threads: i32,
    pub output_path: String,
    pub output_format: String, // "PNG", "OPEN_EXR_MULTILAYER", "FFMPEG", ...
    pub use_file_extension: bool,
    pub use_overwrite: bool,
    pub use_placeholder: bool,
}

impl Default for RenderData {
    fn default() -> Self {
        Self {
            xsch: 1920, ysch: 1080, size: 100,
            frame_start: 1, frame_end: 250, frame_step: 1,
            fps: 24, fps_base: 1.0, engine: "BLENDER_EEVEE_NEXT".into(),
            scemode: 0, border: [0.0, 0.0, 1.0, 1.0],
            use_border: false, use_crop: false,
            use_compositing: true, use_sequencer: true, use_stamp: false,
            threads: 0, output_path: "/tmp/".into(), output_format: "PNG".into(),
            use_file_extension: true, use_overwrite: true, use_placeholder: false,
        }
    }
}

pub const R_SINGLE_LAYER: i32 = 1 << 5;
pub const R_ANIMATION: i16 = 1 << 0;
pub const R_SKIP_WRITE: i16 = 1 << 1;

#[derive(Default)]
pub struct RenderStats {
    pub curframe: i32,
    pub curtilenr: i32,
    pub tottile: i32,
    pub lastframetime: f64,
    pub info: String,
}

pub struct Render {
    pub owner: u64,
    pub scene: Scene,
    pub data: RenderData,
    pub result: Option<RenderResult>,
    pub pushedresult: Option<RenderResult>,
    pub flag: i16,
    pub ok: bool,
    pub winx: i32,
    pub winy: i32,
    pub disprect: Rcti,
    pub rectx: i32,
    pub recty: i32,
    pub single_view_layer: String,
    pub viewname: String,
    pub stats: RenderStats,
    pub reports: Vec<String>,
    pub break_requested: bool,
    pub persistent_data: bool,
    pub has_gpu_texture_caches: bool,
    pub display_updates: u64,
    pub progress: f32,
    pub movie_writers_open: usize,
    pub callbacks_fired: Vec<String>,
    pub test_break_cb: Option<Box<dyn FnMut() -> bool + Send>>,
    pub progress_cb: Option<Box<dyn FnMut(f32) + Send>>,
    pub display_update_cb: Option<Box<dyn FnMut() + Send>>,
}

impl Render {
    pub fn new(owner: u64, scene: Scene, data: RenderData) -> Self {
        Self {
            owner, scene, data, result: None, pushedresult: None,
            flag: 0, ok: false, winx: 0, winy: 0, disprect: Rcti::default(),
            rectx: 0, recty: 0, single_view_layer: String::new(),
            viewname: String::new(), stats: RenderStats::default(),
            reports: Vec::new(), break_requested: false,
            persistent_data: false, has_gpu_texture_caches: false,
            display_updates: 0, progress: 0.0, movie_writers_open: 0,
            callbacks_fired: Vec::new(),
            test_break_cb: None, progress_cb: None, display_update_cb: None,
        }
    }
    pub fn test_break(&mut self) -> bool {
        if self.break_requested { return true; }
        match self.test_break_cb.as_mut() {
            Some(cb) => cb(),
            None => false,
        }
    }
    fn fire(&mut self, event: &str) {
        self.callbacks_fired.push(event.into());
    }
}

// ---- registry of renders --------------------------------------------------

static RENDERS: Mutex<Option<HashMap<u64, Render>>> = Mutex::new(None);
static NEXT_OWNER: Mutex<u64> = Mutex::new(1);

fn with_renders<R>(f: impl FnOnce(&mut HashMap<u64, Render>) -> R) -> R {
    let mut guard = RENDERS.lock().unwrap();
    f(guard.get_or_insert_with(HashMap::new))
}

fn fresh_owner() -> u64 {
    let mut next = NEXT_OWNER.lock().unwrap();
    let owner = *next;
    *next += 1;
    owner
}

/// `RE_NewRender` / `RE_NewSceneRender`: create and register.
pub fn re_new_scene_render(scene: Scene, data: RenderData) -> u64 {
    let owner = fresh_owner();
    with_renders(|map| { map.insert(owner, Render::new(owner, scene, data)); });
    owner
}

pub fn re_get_render(owner: u64) -> bool {
    with_renders(|map| map.contains_key(&owner))
}

/// Run `f` against the registered render for `owner`.
pub fn with_render<R>(owner: u64, f: impl FnOnce(&mut Render) -> R) -> Option<R> {
    with_renders(|map| map.get_mut(&owner).map(f))
}

pub fn re_free_render(owner: u64) {
    with_renders(|map| { map.remove(&owner); });
}

pub fn re_free_all_render() {
    with_renders(|map| map.clear());
}

pub fn re_free_all_render_results() {
    with_renders(|map| {
        for re in map.values_mut() {
            re.result = None;
            re.pushedresult = None;
        }
    });
}

pub fn re_free_all_persistent_data() {
    with_renders(|map| {
        for re in map.values_mut() {
            re.persistent_data = false;
        }
    });
}

pub fn re_free_gpu_texture_caches() {
    with_renders(|map| {
        for re in map.values_mut() {
            re.has_gpu_texture_caches = false;
        }
    });
}

pub fn re_free_persistent_data(owner: u64) {
    with_render(owner, |re| re.persistent_data = false);
}

// ---- result access --------------------------------------------------------

pub fn re_reference_render_result(rr: &mut RenderResult) {
    rr.reference_count += 1;
}

/// Returns true when the last reference went away.
pub fn re_free_render_result(rr: &mut RenderResult) -> bool {
    rr.reference_count -= 1;
    rr.reference_count <= 0
}

pub fn re_get_render_layer<'a>(rr: &'a RenderResult, name: &str)
    -> Option<&'a RenderLayer>
{
    if name.is_empty() { rr.layers.first() } else { rr.layer(name) }
}

pub fn re_render_layer_get_pass<'a>(
    layer: &'a RenderLayer, name: &str, view: &str,
) -> Option<&'a RenderPass> {
    layer.passes.iter().find(|p| p.name == name && (view.is_empty() || p.view == view))
}

pub fn re_has_single_layer(re: &Render) -> bool {
    re.data.scemode & R_SINGLE_LAYER != 0
}

pub fn render_get_single_layer<'a>(re: &Render, rr: &'a RenderResult)
    -> Option<&'a RenderLayer>
{
    if re_has_single_layer(re) && !re.single_view_layer.is_empty() {
        if let Some(layer) = rr.layer(&re.single_view_layer) {
            return Some(layer);
        }
    }
    rr.layers.first()
}

fn render_scene_has_layers_to_render(scene: &Scene, single: Option<&str>) -> bool {
    scene.view_layers.iter().any(|vl| {
        vl.use_render && single.map(|s| s == vl.name).unwrap_or(true)
    })
}

/// `RE_MultilayerConvert`: collapse to the single displayed layer.
pub fn re_multilayer_convert(re: &Render, rr: &RenderResult) -> Option<RenderResult> {
    let layer = render_get_single_layer(re, rr)?;
    let mut out = rr.clone();
    out.layers = vec![layer.clone()];
    if let Some(pass) = layer.passes.iter().find(|p| p.name == "Combined") {
        out.combined = pass.rect.clone();
    }
    Some(out)
}

pub fn re_clear_result(re: &mut Render) {
    re.result = None;
}

pub fn re_swap_result(re: &mut Render, other: &mut Option<RenderResult>) {
    std::mem::swap(&mut re.result, other);
}

pub fn re_result_is_multi_view(rr: &RenderResult) -> bool {
    rr.is_multiview()
}

/// `RE_ResultGet32`: combined rect to 8-bit RGBA.
pub fn re_result_get32(rr: &RenderResult) -> Vec<u8> {
    let pixels = (rr.rectx.max(0) * rr.recty.max(0)) as usize;
    let mut out = vec![0u8; pixels * 4];
    for px in 0..pixels {
        for c in 0..4 {
            let v = rr.combined.get(px * 4 + c).copied()
                .unwrap_or(if c == 3 { 1.0 } else { 0.0 });
            out[px * 4 + c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
    out
}

pub fn re_layers_have_name(rr: &RenderResult) -> bool {
    rr.layers.iter().all(|l| !l.name.is_empty())
}

pub fn re_passes_have_name(layer: &RenderLayer) -> bool {
    layer.passes.iter().all(|p| !p.name.is_empty())
}

pub fn re_pass_find_by_name<'a>(layer: &'a RenderLayer, name: &str, view: &str)
    -> Option<&'a RenderPass>
{
    re_render_layer_get_pass(layer, name, view)
}

pub fn re_allow_render_generic_object(is_renderable_type: bool, hide_render: bool) -> bool {
    is_renderable_type && !hide_render
}

/// `RE_init_threadcount`: 0 means auto (all cores), clamped sane.
pub fn re_init_threadcount(requested: i32, available_cores: i32) -> i32 {
    let cores = available_cores.max(1);
    if requested <= 0 { cores } else { requested.min(cores * 4) }
}

// ---- initialisation ---------------------------------------------------------

fn re_init_resolution(re: &mut Render) {
    let pct = re.data.size.clamp(1, 100) as f32 / 100.0;
    re.winx = ((re.data.xsch as f32 * pct) as i32).max(1);
    re.winy = ((re.data.ysch as f32 * pct) as i32).max(1);
    if re.data.use_border {
        let b = re.data.border;
        re.disprect = Rcti {
            xmin: (b[0].clamp(0.0, 1.0) * re.winx as f32) as i32,
            xmax: (b[2].clamp(0.0, 1.0) * re.winx as f32).ceil() as i32,
            ymin: (b[1].clamp(0.0, 1.0) * re.winy as f32) as i32,
            ymax: (b[3].clamp(0.0, 1.0) * re.winy as f32).ceil() as i32,
        };
        re.disprect.xmax = re.disprect.xmax.min(re.winx).max(re.disprect.xmin + 1);
        re.disprect.ymax = re.disprect.ymax.min(re.winy).max(re.disprect.ymin + 1);
    } else {
        re.disprect = Rcti { xmin: 0, xmax: re.winx, ymin: 0, ymax: re.winy };
    }
    if re.data.use_border && re.data.use_crop {
        re.rectx = re.disprect.width();
        re.recty = re.disprect.height();
    } else {
        re.rectx = re.winx;
        re.recty = re.winy;
    }
}

pub fn render_copy_renderdata(to: &mut RenderData, from: &RenderData) {
    *to = from.clone();
}

/// `RE_InitState`: adopt scene/data, resolve resolution and view.
pub fn re_init_state(re: &mut Render, scene: Scene, data: RenderData,
                     layer: Option<&str>, view: Option<&str>) {
    re.scene = scene;
    render_copy_renderdata(&mut re.data, &data);
    if let Some(layer) = layer {
        re.single_view_layer = layer.into();
        re.data.scemode |= R_SINGLE_LAYER;
    }
    re.viewname = view.map(|v| v.to_string())
        .unwrap_or_else(|| re.scene.active_view.clone());
    re_init_resolution(re);
    re.ok = false;
    re.progress = 0.0;
}

pub fn re_set_active_render_view(re: &mut Render, view: &str) {
    re.viewname = view.into();
    re.scene.active_view = view.into();
}

pub fn re_get_active_render_view(re: &Render) -> &str {
    &re.viewname
}

pub fn re_set_reports(re: &mut Render, reports: Vec<String>) {
    re.reports = reports;
}

// ---- validity checks ---------------------------------------------------------

/// 0 = ok, negative = problem (no camera / camera not an object).
pub fn check_valid_camera(scene: &Scene) -> i32 {
    match &scene.camera {
        None => -1,
        Some(name) if name.is_empty() => -2,
        Some(_) => 0,
    }
}

pub fn check_valid_camera_multiview(scene: &Scene) -> bool {
    if !scene.use_multiview { return true; }
    scene.views.len() >= 2 && scene.views.iter().all(|v| !v.is_empty())
}

fn scene_has_compositor_output(scene: &Scene) -> bool {
    scene.has_compositor_nodes && scene.compositor_has_output
}

fn scene_has_any_compositor_output(scene: &Scene) -> bool {
    scene_has_compositor_output(scene)
}

pub fn re_seq_render_active(scene: &Scene, data: &RenderData) -> bool {
    data.use_sequencer && scene.has_sequencer && scene.sequencer_has_strips
}

/// Whether saving output may be skipped (compositor file-output case).
pub fn re_disable_save_output_allowed(is_animation: bool, scene: &Scene) -> bool {
    !is_animation && scene_has_any_compositor_output(scene)
}

/// `RE_is_rendering_allowed`: the gate every render passes first.
pub fn re_is_rendering_allowed(scene: &Scene, data: &RenderData) -> Result<(), String> {
    if check_valid_camera(scene) != 0
        && !re_seq_render_active(scene, data)
        && !scene_has_any_compositor_output(scene) {
        return Err("No camera found in scene".into());
    }
    if !check_valid_camera_multiview(scene) {
        return Err("Multiview requires at least two named views".into());
    }
    if data.xsch <= 0 || data.ysch <= 0 {
        return Err("Invalid render resolution".into());
    }
    let single = if data.scemode & R_SINGLE_LAYER != 0 {
        scene.view_layers.first().map(|v| v.name.as_str())
    } else {
        None
    };
    if !render_scene_has_layers_to_render(scene, single)
        && !re_seq_render_active(scene, data) {
        return Err("No view layers enabled for rendering".into());
    }
    Ok(())
}

// ---- output decisions ---------------------------------------------------------

pub fn is_movie_format(format: &str) -> bool {
    matches!(format, "FFMPEG" | "AVI_JPEG" | "AVI_RAW")
}

pub fn is_multilayer_format(format: &str) -> bool {
    format == "OPEN_EXR_MULTILAYER"
}

/// Frame file path with `#` placeholders and extension handling,
/// the `path_templates` core used by `do_write_image_or_movie`.
pub fn frame_output_path(data: &RenderData, frame: i32, view: &str) -> String {
    let mut path = data.output_path.clone();
    if path.contains('#') {
        // Replace the run of # with zero-padded frame number.
        let hashes = path.matches('#').count();
        let padded = format!("{:0width$}", frame, width = hashes);
        let start = path.find('#').unwrap();
        path.replace_range(start..start + hashes, &padded);
    } else if !is_movie_format(&data.output_format) {
        if !path.ends_with('/') { path.push('/'); }
        path.push_str(&format!("{:04}", frame));
    }
    if !view.is_empty() && !is_multilayer_format(&data.output_format) {
        path.push('_');
        path.push_str(view);
    }
    if data.use_file_extension {
        let ext = match data.output_format.as_str() {
            "PNG" => ".png",
            "JPEG" => ".jpg",
            "OPEN_EXR" | "OPEN_EXR_MULTILAYER" => ".exr",
            "FFMPEG" => ".mp4",
            "TIFF" => ".tif",
            _ => "",
        };
        if !ext.is_empty() && !path.to_lowercase().ends_with(ext) {
            path.push_str(ext);
        }
    }
    path
}

/// Decide whether this frame's output is written, and where.
/// `exists` models the filesystem check for overwrite/placeholder rules.
pub fn do_write_image_or_movie(
    re: &Render, frame: i32, exists: impl Fn(&str) -> bool,
) -> Option<String> {
    if re.flag & R_SKIP_WRITE != 0 {
        return None;
    }
    let path = frame_output_path(&re.data, frame, &re.viewname);
    if exists(&path) && !re.data.use_overwrite && !re.data.use_placeholder {
        return None;
    }
    Some(path)
}

pub fn get_videos_dimensions(re: &Render) -> (i32, i32) {
    // Movie encoders want even dimensions.
    (re.rectx - re.rectx % 2, re.recty - re.recty % 2)
}

fn renderresult_stampinfo(re: &mut Render) {
    if !re.data.use_stamp { return; }
    if let Some(rr) = re.result.as_mut() {
        rr.stamp_data = vec![
            ("Scene".into(), re.scene.name.clone()),
            ("Frame".into(), re.stats.curframe.to_string()),
            ("Camera".into(), re.scene.camera.clone().unwrap_or_default()),
            ("Engine".into(), re.data.engine.clone()),
        ];
    }
}

// ---- render drives ---------------------------------------------------------

/// Build an empty result with the scene's layers/passes/views.
fn create_result(re: &Render) -> RenderResult {
    let views = if re.scene.use_multiview {
        re.scene.views.clone()
    } else {
        vec![re.viewname.clone()]
    };
    let mut rr = RenderResult {
        rectx: re.rectx, recty: re.recty, views: views.clone(),
        combined: vec![0.0; (re.rectx.max(0) * re.recty.max(0) * 4) as usize],
        reference_count: 1, ..Default::default()
    };
    for vl in &re.scene.view_layers {
        if re_has_single_layer(re) && vl.name != re.single_view_layer {
            continue;
        }
        if !vl.use_render && !re_has_single_layer(re) {
            continue;
        }
        let mut layer = RenderLayer { name: vl.name.clone(), passes: vec![] };
        for (pass_name, channels) in &vl.passes {
            for view in &views {
                layer.passes.push(RenderPass {
                    name: pass_name.clone(), view: view.clone(),
                    channels: *channels,
                    rect: vec![0.0; (re.rectx.max(0) * re.recty.max(0)
                        * (*channels).max(1)) as usize],
                });
            }
        }
        rr.layers.push(layer);
    }
    rr
}

/// The engine/compositor/sequencer hook: fills the result for a frame.
/// Returning false signals failure/break.
pub type RenderHook<'a> = &'a mut dyn FnMut(&mut Render, i32) -> bool;

fn do_render_engine(re: &mut Render, frame: i32, hook: RenderHook) -> bool {
    re.fire("render_pre");
    re.result = Some(create_result(re));
    let ok = hook(re, frame);
    if ok {
        // Combined rect mirrors the first layer's Combined pass.
        if let Some(rr) = re.result.as_mut() {
            if let Some(pass) = rr.layers.first()
                .and_then(|l| l.passes.iter().find(|p| p.name == "Combined")) {
                let n = rr.combined.len().min(pass.rect.len());
                let rect = pass.rect[..n].to_vec();
                rr.combined[..n].copy_from_slice(&rect);
            }
        }
        renderresult_stampinfo(re);
    }
    re.display_updates += 1;
    if let Some(cb) = re.display_update_cb.as_mut() { cb(); }
    re.fire("render_post");
    ok
}

fn do_render_full_pipeline(re: &mut Render, frame: i32, hook: RenderHook) -> bool {
    // Sequencer and compositor wrap the engine render; the hook stands
    // in for whichever stage produces pixels, the ordering/flags here
    // are the pipeline's.
    if re_seq_render_active(&re.scene, &re.data) {
        re.fire("sequencer");
    }
    let needs_engine = !re.data.use_compositing
        || !scene_has_compositor_output(&re.scene)
        || re.scene.compositor_needs_scene_render;
    let mut ok = true;
    if needs_engine {
        ok = do_render_engine(re, frame, hook);
    } else {
        re.result = Some(create_result(re));
        ok = hook(re, frame);
    }
    if ok && re.data.use_compositing && scene_has_compositor_output(&re.scene) {
        re.fire("compositor");
    }
    ok
}

/// `RE_RenderFrame`: render one frame through the full pipeline.
pub fn re_render_frame(re: &mut Render, frame: i32, hook: RenderHook)
    -> Result<(), String>
{
    re_is_rendering_allowed(&re.scene, &re.data)?;
    re_init_resolution(re);
    re.stats.curframe = frame;
    re.scene.frame_current = frame;
    re.fire("frame_change_pre");
    let ok = do_render_full_pipeline(re, frame, hook);
    re.ok = ok && !re.test_break();
    re.progress = if re.ok { 1.0 } else { re.progress };
    if let Some(cb) = re.progress_cb.as_mut() { cb(re.progress); }
    if re.ok {
        Ok(())
    } else {
        Err("Render cancelled or failed".into())
    }
}

/// `RE_RenderAnim`: step the frame range, writing each frame's output
/// path through `write` (the image/movie writer hook). Returns frames
/// written.
pub fn re_render_anim(
    re: &mut Render, hook: RenderHook,
    write: &mut dyn FnMut(&Render, i32, &str),
    exists: &dyn Fn(&str) -> bool,
) -> Result<usize, String> {
    re_is_rendering_allowed(&re.scene, &re.data)?;
    re.flag |= R_ANIMATION;
    let movie = is_movie_format(&re.data.output_format);
    if movie {
        re.movie_writers_open = 1;
    }
    let start = re.data.frame_start;
    let end = re.data.frame_end;
    let step = re.data.frame_step.max(1);
    let total = if end >= start { (end - start) / step + 1 } else { 0 };
    let mut written = 0usize;
    let mut frame = start;
    let mut index = 0;
    while frame <= end {
        if re.test_break() { break; }
        re_render_frame(re, frame, hook)?;
        if let Some(path) = do_write_image_or_movie(re, frame, exists) {
            write(re, frame, &path);
            written += 1;
        }
        index += 1;
        re.progress = index as f32 / total.max(1) as f32;
        if let Some(cb) = re.progress_cb.as_mut() { cb(re.progress); }
        frame += step;
    }
    re.movie_writers_open = 0;
    re.flag &= !R_ANIMATION;
    Ok(written)
}

/// `RE_PreviewRender`: small, single-layer, no write.
pub fn re_preview_render(re: &mut Render, hook: RenderHook) -> Result<(), String> {
    let saved_size = re.data.size;
    let saved_flag = re.flag;
    re.data.size = saved_size.min(25);
    re.flag |= R_SKIP_WRITE;
    let frame = re.scene.frame_current;
    let result = re_render_frame(re, frame, hook);
    re.data.size = saved_size;
    re.flag = saved_flag;
    result
}

/// Freestyle needs Eevee under the hood when the engine is not Cycles.
pub fn use_eevee_for_freestyle_render(engine_id: &str) -> bool {
    engine_id != "CYCLES"
}

pub fn change_renderdata_engine(data: &mut RenderData, new_engine: &str) {
    data.engine = new_engine.into();
}

/// Load a result from channel planes (EXR read stand-in).
pub fn re_result_load_from_channels(
    re: &mut Render, channels: &HashMap<String, Vec<f32>>,
) -> bool {
    if channels.is_empty() { return false; }
    let mut rr = create_result(re);
    for layer in rr.layers.iter_mut() {
        for pass in layer.passes.iter_mut() {
            let key = format!("{}.{}.R", layer.name, pass.name);
            if let Some(plane) = channels.get(&key) {
                let ch = pass.channels.max(1) as usize;
                for (px, v) in plane.iter().enumerate() {
                    if px * ch < pass.rect.len() {
                        pass.rect[px * ch] = *v;
                    }
                }
            }
        }
    }
    re.result = Some(rr);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_render() -> Render {
        let data = RenderData { xsch: 64, ysch: 64, frame_start: 1,
                                frame_end: 5, ..Default::default() };
        let mut re = Render::new(1, Scene::default(), data);
        re_init_state(&mut re, Scene::default(), re.data.clone(), None, None);
        re
    }

    fn fill_hook(re: &mut Render, _frame: i32) -> bool {
        if let Some(rr) = re.result.as_mut() {
            for layer in rr.layers.iter_mut() {
                for pass in layer.passes.iter_mut() {
                    for v in pass.rect.iter_mut() { *v = 0.5; }
                }
            }
        }
        true
    }

    #[test]
    fn registry_lifecycle() {
        let owner = re_new_scene_render(Scene::default(), RenderData::default());
        assert!(re_get_render(owner));
        with_render(owner, |re| re.progress = 0.5);
        re_free_render(owner);
        assert!(!re_get_render(owner));
    }

    #[test]
    fn resolution_border_crop() {
        let mut re = small_render();
        assert_eq!((re.winx, re.winy, re.rectx, re.recty), (64, 64, 64, 64));
        re.data.size = 50;
        re.data.use_border = true;
        re.data.border = [0.25, 0.25, 0.75, 0.75];
        re_init_resolution(&mut re);
        assert_eq!((re.winx, re.winy), (32, 32));
        assert_eq!(re.disprect.width(), 16);
        assert_eq!(re.rectx, 32); // no crop: full window
        re.data.use_crop = true;
        re_init_resolution(&mut re);
        assert_eq!(re.rectx, 16);
    }

    #[test]
    fn render_frame_and_anim() {
        let mut re = small_render();
        re_render_frame(&mut re, 3, &mut fill_hook).unwrap();
        assert!(re.ok);
        assert_eq!(re.stats.curframe, 3);
        let bytes = re_result_get32(re.result.as_ref().unwrap());
        assert_eq!(bytes[0], 128);
        let mut paths = Vec::new();
        let written = re_render_anim(&mut re, &mut fill_hook,
            &mut |_re, _f, path| paths.push(path.to_string()),
            &|_| false).unwrap();
        assert_eq!(written, 5);
        assert_eq!(paths[0], "/tmp/0001.png");
        assert_eq!(paths[4], "/tmp/0005.png");
        assert_eq!(re.flag & R_ANIMATION, 0);
    }

    #[test]
    fn validity_gates() {
        let mut scene = Scene::default();
        scene.camera = None;
        assert!(re_is_rendering_allowed(&scene, &RenderData::default()).is_err());
        scene.has_compositor_nodes = true;
        scene.compositor_has_output = true;
        assert!(re_is_rendering_allowed(&scene, &RenderData::default()).is_ok());
        let mut scene2 = Scene::default();
        scene2.view_layers[0].use_render = false;
        assert!(re_is_rendering_allowed(&scene2, &RenderData::default()).is_err());
    }

    #[test]
    fn output_paths_and_overwrite() {
        let mut data = RenderData::default();
        data.output_path = "/renders/shot_####".into();
        assert_eq!(frame_output_path(&data, 42, ""), "/renders/shot_0042.png");
        data.output_format = "OPEN_EXR_MULTILAYER".into();
        assert_eq!(frame_output_path(&data, 42, "left"), "/renders/shot_0042.exr");
        let mut re = small_render();
        re.data.use_overwrite = false;
        assert!(do_write_image_or_movie(&re, 1, |_| true).is_none());
        assert!(do_write_image_or_movie(&re, 1, |_| false).is_some());
        re.flag |= R_SKIP_WRITE;
        assert!(do_write_image_or_movie(&re, 1, |_| false).is_none());
    }

    #[test]
    fn preview_and_threads() {
        let mut re = small_render();
        re_preview_render(&mut re, &mut fill_hook).unwrap();
        assert_eq!(re.data.size, 100); // restored
        assert_eq!(re_init_threadcount(0, 8), 8);
        assert_eq!(re_init_threadcount(2, 8), 2);
        assert_eq!(re_init_threadcount(999, 8), 32);
        assert_eq!(get_videos_dimensions(&re), (64, 64));
    }
}
