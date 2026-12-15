//! Rust port of upstream Blender file `source/blender/sequencer/intern/prefetch.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/prefetch.cc";
pub const ORIGINAL_LINES: u32 = 733;
pub const STATUS: &str = "written-partial: background task pool/depsgraph/GPU context modelled as job state machine; frame rendering modelled as caller-supplied render step";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}


pub const BEFORE_PLAYHEAD_FRAMES: i32 = 5;
pub const SEQ_CACHE_NONE: u32 = 0;
pub const SEQ_CACHE_STORE_RAW: u32 = 1 << 0;
pub const SEQ_CACHE_STORE_FINAL_OUT: u32 = 1 << 3;
pub const SEQ_CACHE_ALL_TYPES: u32 = SEQ_CACHE_STORE_RAW | SEQ_CACHE_STORE_FINAL_OUT;
pub const SEQ_CACHE_PREFETCH_ENABLE: u32 = 1 << 10;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_BLEND_REPLACE: u32 = 0;
pub const SEQ_SCENE_STRIPS: u32 = 1 << 30;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrefetchStrip {
    pub name: String,
    pub strip_type: u32,
    pub flag: u32,
    pub channel: i32,
    pub blend_mode: u32,
    pub input1: Option<Box<PrefetchStrip>>,
    pub input2: Option<Box<PrefetchStrip>>,
    pub mask_strips: Vec<PrefetchStrip>,
    pub children: Vec<PrefetchStrip>,
    pub scene_name: Option<String>,
    pub scene_has_editing: bool,
    /// Frame-index mapping inputs for meta/scene recursion.
    pub content_start: i32,
    pub target_scene_sfra: i32,
    pub frame_index_offset: i32,
    pub rendered: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PrefetchScene {
    pub name: String,
    pub has_editing: bool,
    pub cache_flag: u32,
    pub current_frame: i32,
    pub playback_start: i32,
    pub playback_end: i32,
    pub seqbase: Vec<PrefetchStrip>,
    pub current_meta_name: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct PrefetchRenderData {
    pub scene_name: String,
    pub is_prefetch_render: bool,
    pub is_playing: bool,
    pub is_scrubbing: bool,
    pub use_proxies: bool,
    pub rectx: i32,
    pub recty: i32,
    pub preview_render_size: i32,
}

/// Prefetch job state. The evaluated scene/depsgraph/task pool are
/// modelled as flags; the frame loop is driven by `seq_prefetch_frames`.
#[derive(Clone, Debug, Default)]
pub struct PrefetchJob {
    pub scene_name: String,
    pub has_depsgraph: bool,
    pub has_gpu_context: bool,
    pub context: PrefetchRenderData,
    pub context_cpy: PrefetchRenderData,
    pub cfra: i32,
    pub timeline_start: i32,
    pub timeline_end: i32,
    pub timeline_length: i32,
    pub num_frames_prefetched: i32,
    pub cache_flags: u32,
    pub running: bool,
    pub waiting: bool,
    pub stop: bool,
    pub is_scrubbing: bool,
    pub eval_cache_flag: u32,
    pub active_meta_name: Option<String>,
}

#[derive(Default)]
pub struct SceneRuntime {
    pub prefetch_job: Option<PrefetchJob>,
}

pub fn seq_prefetch_job_get(runtime: &SceneRuntime) -> Option<&PrefetchJob> {
    runtime.prefetch_job.as_ref()
}
pub fn seq_prefetch_job_is_running(runtime: &SceneRuntime) -> bool {
    seq_prefetch_job_get(runtime).is_some_and(|job| job.running)
}
pub fn seq_prefetch_job_scrubbing_set(runtime: &mut SceneRuntime, is_scrubbing: bool) {
    if let Some(job) = &mut runtime.prefetch_job {
        job.is_scrubbing = is_scrubbing;
    }
}
pub fn seq_prefetch_job_is_waiting(runtime: &SceneRuntime) -> bool {
    seq_prefetch_job_get(runtime).is_some_and(|job| job.waiting)
}

fn original_strip_get<'a>(name: &str, seqbase: &'a [PrefetchStrip])
    -> Option<&'a PrefetchStrip>
{
    for strip in seqbase {
        if strip.name == name {
            return Some(strip);
        }
        if strip.strip_type == STRIP_TYPE_META {
            if let Some(found) = original_strip_get(name, &strip.children) {
                return Some(found);
            }
        }
    }
    None
}

pub fn get_original_context<'a>(
    runtime: &'a SceneRuntime, context: &PrefetchRenderData,
) -> Option<&'a PrefetchRenderData> {
    let _ = context;
    seq_prefetch_job_get(runtime).map(|job| &job.context)
}

pub fn prefetch_get_original_scene(
    runtime: &SceneRuntime, context: &PrefetchRenderData,
) -> String {
    if context.is_prefetch_render {
        if let Some(original) = get_original_context(runtime, context) {
            return original.scene_name.clone();
        }
    }
    context.scene_name.clone()
}

pub fn prefetch_get_original_scene_and_strip(
    runtime: &SceneRuntime,
    context: &PrefetchRenderData,
    strip_name: &str,
    original_seqbase: &[PrefetchStrip],
) -> (String, Option<String>) {
    if context.is_prefetch_render {
        if let Some(original) = get_original_context(runtime, context) {
            let strip = original_strip_get(strip_name, original_seqbase)
                .map(|s| s.name.clone());
            return (original.scene_name.clone(), strip);
        }
    }
    (context.scene_name.clone(), Some(strip_name.to_owned()))
}

pub fn seq_prefetch_is_cache_full(cache_full: bool) -> bool {
    cache_full
}

pub fn prefetch_playback_range_get(scene: &PrefetchScene) -> (i32, i32) {
    (scene.playback_start, scene.playback_end)
}

/// Next frame to prefetch, wrapping at the playback range end.
pub fn seq_prefetch_cfra(job: &PrefetchJob, scene: &PrefetchScene) -> i32 {
    let mut new_frame = job.cfra + job.num_frames_prefetched;
    let (start, end) = prefetch_playback_range_get(scene);
    if new_frame >= end {
        new_frame = start + new_frame - end;
    }
    new_frame
}

pub fn seq_prefetch_anim_eval_context(job: &PrefetchJob, scene: &PrefetchScene) -> i32 {
    seq_prefetch_cfra(job, scene)
}

pub fn seq_prefetch_get_time_range(
    runtime: &SceneRuntime, scene: &PrefetchScene,
) -> (i32, i32) {
    let Some(job) = seq_prefetch_job_get(runtime) else {
        return (i32::MIN, i32::MIN);
    };
    if scene.cache_flag & SEQ_CACHE_PREFETCH_ENABLE == 0 || !job.running {
        return (i32::MIN, i32::MIN);
    }
    (job.cfra, seq_prefetch_cfra(job, scene))
}

impl PrefetchJob {
    pub fn free_depsgraph(&mut self) {
        self.has_depsgraph = false;
    }
    pub fn init_depsgraph(&mut self) {
        self.has_depsgraph = true;
        // Evaluated scene must not itself cache/prefetch.
        self.eval_cache_flag = SEQ_CACHE_NONE;
    }
    pub fn init_gpu(&mut self) {
        self.has_gpu_context = true;
    }
    pub fn free_gpu(&mut self) {
        self.has_gpu_context = false;
    }
}

pub fn seq_prefetch_update_depsgraph(job: &PrefetchJob, scene: &PrefetchScene) -> i32 {
    // Frame the depsgraph would be evaluated at.
    seq_prefetch_cfra(job, scene)
}

/// Rebase the prefetch window on the playhead and reset on range/flag changes.
pub fn seq_prefetch_update_area(job: &mut PrefetchJob, scene: &PrefetchScene) {
    let cfra = (scene.current_frame - BEFORE_PLAYHEAD_FRAMES).max(job.timeline_start);
    if cfra > job.cfra {
        let delta = cfra - job.cfra;
        job.cfra = cfra;
        job.num_frames_prefetched = (job.num_frames_prefetched - delta).max(0);
    }
    if cfra < job.cfra {
        job.cfra = cfra;
        job.num_frames_prefetched = 0;
    }
    let (start, end) = prefetch_playback_range_get(scene);
    if job.timeline_start != start || job.timeline_end != end {
        job.timeline_start = start;
        job.timeline_end = end;
        job.timeline_length = end - start;
        job.num_frames_prefetched = 0;
    }
    if job.cache_flags != scene.cache_flag {
        job.cache_flags = scene.cache_flag;
        job.num_frames_prefetched = 0;
    }
}

pub fn prefetch_stop(runtime: &mut SceneRuntime) {
    if let Some(job) = &mut runtime.prefetch_job {
        job.stop = true;
        job.waiting = false;
    }
}
pub fn prefetch_stop_all(runtimes: &mut [SceneRuntime]) {
    for runtime in runtimes {
        prefetch_stop(runtime);
    }
}

pub fn seq_prefetch_update_context(
    job: &mut PrefetchJob, context: &PrefetchRenderData,
) {
    job.context_cpy = PrefetchRenderData {
        scene_name: job.scene_name.clone(),
        is_prefetch_render: true,
        use_proxies: context.use_proxies,
        rectx: context.rectx,
        recty: context.recty,
        preview_render_size: context.preview_render_size,
        ..Default::default()
    };
    job.context = PrefetchRenderData {
        scene_name: job.scene_name.clone(),
        is_prefetch_render: false,
        rectx: context.rectx,
        recty: context.recty,
        preview_render_size: context.preview_render_size,
        ..Default::default()
    };
}

pub fn seq_prefetch_update_scene(job: &mut PrefetchJob, scene: &PrefetchScene) {
    job.scene_name = scene.name.clone();
    job.free_depsgraph();
    job.init_depsgraph();
}

pub fn seq_prefetch_update_active_seqbase(
    job: &mut PrefetchJob, scene: &PrefetchScene, eval_seqbase: &[PrefetchStrip],
) {
    job.active_meta_name = match &scene.current_meta_name {
        Some(name) => original_strip_get(name, eval_seqbase).map(|s| s.name.clone()),
        None => None,
    };
}

pub fn seq_prefetch_resume(runtime: &mut SceneRuntime) {
    if let Some(job) = &mut runtime.prefetch_job {
        if job.waiting {
            job.waiting = false;
        }
    }
}

pub fn seq_prefetch_free(runtime: &mut SceneRuntime) {
    if runtime.prefetch_job.is_none() {
        return;
    }
    prefetch_stop(runtime);
    if let Some(job) = &mut runtime.prefetch_job {
        job.free_depsgraph();
        job.free_gpu();
        job.running = false;
    }
    runtime.prefetch_job = None;
}

/// Whether rendering this seqbase at `frame` touches a camera-input or
/// recursive scene strip (unsupported in prefetch).
pub fn seqbase_renders_scene_strip(
    seqbase: &[PrefetchStrip], frame: i32, in_progress: &[String],
) -> bool {
    seqbase.iter()
        .filter(|strip| strip.rendered)
        .any(|strip| strip_renders_scene_strip(seqbase, strip, frame, in_progress))
}

pub fn strip_renders_scene_strip(
    seqbase: &[PrefetchStrip],
    strip: &PrefetchStrip,
    frame: i32,
    in_progress: &[String],
) -> bool {
    if in_progress.iter().any(|name| name == &strip.name) {
        return true;
    }
    if strip.strip_type == STRIP_TYPE_SCENE
        && strip.flag & SEQ_SCENE_STRIPS == 0
        && strip.scene_name.is_some()
    {
        return true;
    }
    if let Some(input) = &strip.input1 {
        if strip_renders_scene_strip(seqbase, input, frame, in_progress) {
            return true;
        }
    }
    if let Some(input) = &strip.input2 {
        if strip_renders_scene_strip(seqbase, input, frame, in_progress) {
            return true;
        }
    }
    for mask in &strip.mask_strips {
        if strip_renders_scene_strip(seqbase, mask, frame, in_progress) {
            return true;
        }
    }
    if strip.strip_type == STRIP_TYPE_ADJUSTMENT
        && strip.blend_mode == STRIP_BLEND_REPLACE
        && strip.channel > 1
    {
        for below in seqbase.iter()
            .filter(|s| s.rendered && s.channel <= strip.channel - 1)
        {
            if strip_renders_scene_strip(seqbase, below, frame, in_progress) {
                return true;
            }
        }
    }
    if strip.strip_type == STRIP_TYPE_META {
        let meta_frame = frame + strip.frame_index_offset + strip.content_start;
        if seqbase_renders_scene_strip(&strip.children, meta_frame, in_progress) {
            return true;
        }
    }
    if strip.strip_type == STRIP_TYPE_SCENE
        && strip.flag & SEQ_SCENE_STRIPS != 0
        && strip.scene_name.is_some()
        && strip.scene_has_editing
    {
        let mut progress = in_progress.to_vec();
        progress.push(strip.name.clone());
        let target_frame = frame + strip.frame_index_offset + strip.target_scene_sfra;
        if seqbase_renders_scene_strip(&strip.children, target_frame, &progress) {
            return true;
        }
    }
    false
}

pub fn seq_prefetch_must_skip_frame(
    job: &PrefetchJob, scene: &PrefetchScene, seqbase: &[PrefetchStrip],
) -> bool {
    let timeline_frame = seq_prefetch_cfra(job, scene);
    // Never prefetch the current frame: interactive edits live only there.
    if timeline_frame == scene.current_frame {
        return true;
    }
    seqbase_renders_scene_strip(seqbase, timeline_frame, &[])
}

pub fn seq_prefetch_need_suspend(job: &PrefetchJob, cache_full: bool) -> bool {
    seq_prefetch_is_cache_full(cache_full)
        || job.is_scrubbing
        || job.num_frames_prefetched >= job.timeline_length
}

/// Suspend decision: waiting while suspended and prefetch still enabled.
pub fn seq_prefetch_do_suspend(
    job: &mut PrefetchJob, scene: &PrefetchScene, cache_full: bool,
) -> bool {
    let suspended = seq_prefetch_need_suspend(job, cache_full)
        && scene.cache_flag & SEQ_CACHE_PREFETCH_ENABLE != 0
        && !job.stop;
    job.waiting = suspended;
    if suspended {
        seq_prefetch_update_area(job, scene);
    }
    suspended
}

fn prefetch_should_break(job: &PrefetchJob, scene: &PrefetchScene) -> bool {
    scene.cache_flag & SEQ_CACHE_PREFETCH_ENABLE == 0
        || scene.cache_flag & SEQ_CACHE_ALL_TYPES == 0
        || job.stop
}

/// Frame loop: render frames into cache through `render_frame` until
/// suspended, stopped, or the window is exhausted. `max_steps` bounds
/// the modelled loop (the real job suspends on a condition variable).
pub fn seq_prefetch_frames(
    job: &mut PrefetchJob,
    scene: &PrefetchScene,
    seqbase: &[PrefetchStrip],
    cache_full: bool,
    max_steps: usize,
    render_frame: &dyn Fn(i32),
) -> usize {
    let mut rendered = 0;
    for _ in 0..max_steps {
        if job.cfra < job.timeline_start || job.cfra > job.timeline_end {
            break;
        }
        if seq_prefetch_must_skip_frame(job, scene, seqbase) {
            job.num_frames_prefetched += 1;
            if prefetch_should_break(job, scene) {
                break;
            }
            continue;
        }
        render_frame(seq_prefetch_cfra(job, scene));
        rendered += 1;
        job.num_frames_prefetched += 1;
        if seq_prefetch_do_suspend(job, scene, cache_full) {
            break;
        }
        if prefetch_should_break(job, scene) {
            break;
        }
        seq_prefetch_update_area(job, scene);
    }
    if prefetch_should_break(job, scene)
        || job.cfra < job.timeline_start
        || job.cfra > job.timeline_end
    {
        job.running = false;
    }
    rendered
}

pub fn seq_prefetch_start_ex(
    runtime: &mut SceneRuntime,
    scene: &PrefetchScene,
    context: &PrefetchRenderData,
    cfra: f32,
) -> bool {
    if runtime.prefetch_job.is_none() {
        if !scene.has_editing {
            return false;
        }
        let mut job = PrefetchJob {
            scene_name: scene.name.clone(),
            ..Default::default()
        };
        job.init_depsgraph();
        job.init_gpu();
        runtime.prefetch_job = Some(job);
    }
    let job = runtime.prefetch_job.as_mut().unwrap();
    let (start, end) = prefetch_playback_range_get(scene);
    job.timeline_start = start;
    job.timeline_end = end;
    job.timeline_length = end - start;
    job.cfra = ((cfra as i32) - BEFORE_PLAYHEAD_FRAMES).max(start);
    job.num_frames_prefetched = 0;
    job.cache_flags = scene.cache_flag;
    job.waiting = false;
    job.stop = false;
    job.running = true;
    seq_prefetch_update_scene(job, scene);
    seq_prefetch_update_context(job, context);
    let eval_seqbase = scene.seqbase.clone();
    seq_prefetch_update_active_seqbase(job, scene, &eval_seqbase);
    true
}

/// Start prefetch when conditions allow; returns whether it started.
pub fn seq_prefetch_start(
    runtime: &mut SceneRuntime,
    scene: &PrefetchScene,
    context: &PrefetchRenderData,
    timeline_frame: f32,
    has_strips: bool,
    is_rendering: bool,
    is_moving: bool,
) -> bool {
    if context.is_prefetch_render {
        return false;
    }
    let running = seq_prefetch_job_is_running(runtime);
    seq_prefetch_job_scrubbing_set(runtime, context.is_scrubbing);
    seq_prefetch_resume(runtime);
    if scene.cache_flag & SEQ_CACHE_PREFETCH_ENABLE != 0
        && !running
        && !context.is_scrubbing
        && !context.is_playing
        && scene.cache_flag & SEQ_CACHE_ALL_TYPES != 0
        && has_strips
        && !is_rendering
        && !is_moving
    {
        return seq_prefetch_start_ex(runtime, scene, context, timeline_frame);
    }
    false
}

pub fn prefetch_need_redraw(
    runtime: &SceneRuntime, playing: bool, scrubbing: bool, showing_cache: bool,
) -> bool {
    let running = seq_prefetch_job_is_running(runtime);
    let suspended = seq_prefetch_job_is_waiting(runtime);
    if running && !playing && !suspended && showing_cache {
        return true;
    }
    scrubbing
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> PrefetchScene {
        PrefetchScene {
            name: "Scene".into(), has_editing: true,
            cache_flag: SEQ_CACHE_PREFETCH_ENABLE | SEQ_CACHE_ALL_TYPES,
            current_frame: 50, playback_start: 1, playback_end: 101,
            ..Default::default()
        }
    }
    #[test]
    fn start_window_and_wrap() {
        let scene = scene();
        let mut runtime = SceneRuntime::default();
        let context = PrefetchRenderData { scene_name: "Scene".into(), ..Default::default() };
        assert!(seq_prefetch_start(&mut runtime, &scene, &context, 50.0, true, false, false));
        let job = runtime.prefetch_job.as_ref().unwrap();
        assert_eq!(job.cfra, 45);
        assert_eq!(seq_prefetch_get_time_range(&runtime, &scene), (45, 45));
        let mut job = job.clone();
        job.num_frames_prefetched = 60;
        assert_eq!(seq_prefetch_cfra(&job, &scene), 5); // wraps past 101
    }
    #[test]
    fn does_not_start_while_playing_or_scrubbing() {
        let scene = scene();
        let mut runtime = SceneRuntime::default();
        let context = PrefetchRenderData { is_playing: true, ..Default::default() };
        assert!(!seq_prefetch_start(&mut runtime, &scene, &context, 50.0, true, false, false));
        let context = PrefetchRenderData { is_scrubbing: true, ..Default::default() };
        assert!(!seq_prefetch_start(&mut runtime, &scene, &context, 50.0, true, false, false));
    }
    #[test]
    fn camera_scene_strip_skips_frame() {
        let scene = scene();
        let strip = PrefetchStrip {
            name: "cam".into(), strip_type: STRIP_TYPE_SCENE, rendered: true,
            scene_name: Some("Other".into()), ..Default::default()
        };
        let job = PrefetchJob { cfra: 10, timeline_start: 1, timeline_end: 101,
                                timeline_length: 100, running: true,
                                ..Default::default() };
        assert!(seq_prefetch_must_skip_frame(&job, &scene, &[strip]));
    }
    #[test]
    fn update_area_rebases() {
        let mut scene = scene();
        let mut job = PrefetchJob { cfra: 45, timeline_start: 1, timeline_end: 101,
            timeline_length: 100, num_frames_prefetched: 10,
            cache_flags: scene.cache_flag, ..Default::default() };
        scene.current_frame = 60;
        seq_prefetch_update_area(&mut job, &scene);
        assert_eq!(job.cfra, 55);
        assert_eq!(job.num_frames_prefetched, 0);
        scene.current_frame = 20;
        seq_prefetch_update_area(&mut job, &scene);
        assert_eq!(job.cfra, 15);
        assert_eq!(job.num_frames_prefetched, 0);
    }
}
