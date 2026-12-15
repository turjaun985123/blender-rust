//! Rust port of `source/blender/editors/render/render_internal.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_internal.cc";
pub const ORIGINAL_LINES: u32 = 1167;
pub const STATUS: &str = "written-partial: threaded render job, image/sequencer/viewport integration over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RENDER_OT_render", name: "Render", description: "Render active scene",
        poll: "", flags: &[], props: &["animation", "write_still", "use_viewport",
        "use_sequencer_scene", "layer", "scene", "frame_start", "frame_end"] },
    OperatorDef { idname: "RENDER_OT_shutter_curve_preset", name: "Shutter Curve Preset",
        description: "Set shutter curve", poll: "", flags: &[], props: &["shape=SMOOTH"] },
];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderProps { pub animation: bool, pub write_still: bool, pub use_viewport: bool,
    pub use_sequencer_scene: bool, pub layer: String, pub scene: String,
    pub frame_start: Option<i32>, pub frame_end: Option<i32> }
#[derive(Clone, Debug, PartialEq)]
pub struct Scene { pub name: String, pub frame_start: i32, pub frame_end: i32,
    pub frame_current: i32, pub view_layers: Vec<String>, pub active_layer: usize,
    pub single_layer: bool, pub sequencer_scene: Option<String> }
impl Default for Scene { fn default() -> Self { Scene { name: "Scene".into(), frame_start: 1,
    frame_end: 250, frame_current: 1, view_layers: vec!["ViewLayer".into()],
    active_layer: 0, single_layer: false, sequencer_scene: None } } }
pub fn screen_render_get_description(props: &RenderProps) -> &'static str {
    if props.use_sequencer_scene { "Render active sequencer scene" } else { "Render active scene" } }
pub fn render_operator_has_custom_frame_range(props: &RenderProps) -> bool {
    props.frame_start.is_some() || props.frame_end.is_some() }
/// Frame range: custom props override scene range; still = current frame.
pub fn get_render_operator_frame_range(props: &RenderProps, scene: &Scene) -> (i32, i32) {
    if !props.animation { return (scene.frame_current, scene.frame_current); }
    (props.frame_start.unwrap_or(scene.frame_start),
     props.frame_end.unwrap_or(scene.frame_end)) }
/// Single-layer re-render restricts to the named/active layer.
pub fn screen_render_single_layer_set(scene: &mut Scene, layer: &str) -> bool {
    if layer.is_empty() { scene.single_layer = false; return true; }
    match scene.view_layers.iter().position(|l| l == layer) {
        Some(i) => { scene.active_layer = i; scene.single_layer = true; true }
        None => false } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderState { Idle, Running, Finished, Cancelled }
#[derive(Clone, Debug)]
pub struct RenderJob { pub scene: String, pub current_scene: String, pub state: RenderState,
    pub progress: f32, pub frame: i32, pub frame_end: i32, pub stop: bool,
    pub write_still: bool, pub animation: bool, pub layer: String, pub draw_locked: bool }
impl RenderJob {
    pub fn new(scene: &Scene, props: &RenderProps) -> Self {
        let (start, end) = get_render_operator_frame_range(props, scene);
        RenderJob { scene: scene.name.clone(), current_scene: scene.name.clone(),
            state: RenderState::Idle, progress: 0.0, frame: start, frame_end: end,
            stop: false, write_still: props.write_still, animation: props.animation,
            layer: props.layer.clone(), draw_locked: false } }
    pub fn startjob(&mut self) { self.state = RenderState::Running; }
    /// Advance one frame; progress across the range.
    pub fn step(&mut self) -> f32 {
        if self.state != RenderState::Running { return self.progress; }
        if self.stop { self.state = RenderState::Cancelled; return self.progress; }
        let total = (self.frame_end - self.frame + 1).max(1) as f32;
        self.progress = (1.0 - (self.frame_end - self.frame) as f32 / total).clamp(0.0, 1.0);
        if self.frame >= self.frame_end { self.progress = 1.0; self.state = RenderState::Finished; }
        else { self.frame += 1; }
        self.progress }
    pub fn breakjob(&self) -> bool { self.stop }
    pub fn cancel(&mut self) { self.stop = true; self.state = RenderState::Cancelled; }
    pub fn endjob(&mut self) { if self.state == RenderState::Running {
        self.state = RenderState::Finished; self.progress = 1.0; } }
    pub fn drawlock(&mut self, lock: bool) { self.draw_locked = lock; }
}
pub fn render_break(global_break: bool) -> bool { global_break }
#[derive(Clone, Debug, Default)]
pub struct RenderStats { pub frame: i32, pub samples: i32, pub time_seconds: f32,
    pub mem_mb: f32, pub scene: String, pub layer: String }
pub fn make_renderinfo_string(rs: &RenderStats) -> String {
    format!("Frame:{} | {} | {} | Sample {}/{} | Time:{:.2}s | Mem:{:.1}M",
        rs.frame, rs.scene, rs.layer, rs.samples, rs.samples, rs.time_seconds, rs.mem_mb) }
pub fn clean_viewport_memory(bases_with_caches: &mut [bool]) -> usize {
    let n = bases_with_caches.iter().filter(|&&c| c).count();
    bases_with_caches.iter_mut().for_each(|c| *c = false); n }
/// Job lookup: active scene first, then sequencer scene.
pub fn render_job_get<'a>(jobs: &'a [RenderJob], scene: &str, sequencer_scene: Option<&str>)
        -> Option<&'a RenderJob> {
    jobs.iter().find(|j| j.scene == scene)
        .or_else(|| sequencer_scene.and_then(|s| jobs.iter().find(|j| j.scene == s))) }
pub fn ed_render_job_get_scene(jobs: &[RenderJob], scene: &str, seq: Option<&str>) -> Option<String> {
    render_job_get(jobs, scene, seq).map(|j| j.scene.clone()) }
pub fn ed_render_job_get_current_scene(jobs: &[RenderJob], scene: &str, seq: Option<&str>)
        -> Option<String> { render_job_get(jobs, scene, seq).map(|j| j.current_scene.clone()) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurvePreset { Sharp, Smooth, Max, Line, Round, Root }
impl CurvePreset {
    pub fn identifier(self) -> &'static str { match self { Self::Sharp => "SHARP",
        Self::Smooth => "SMOOTH", Self::Max => "MAX", Self::Line => "LINE",
        Self::Round => "ROUND", Self::Root => "ROOT" } }
    /// Shutter curve sample at t in 0..=1.
    pub fn eval(self, t: f32) -> f32 { let t = t.clamp(0.0, 1.0); match self {
        Self::Sharp => if t < 0.5 { 0.0 } else { 1.0 },
        Self::Smooth => t * t * (3.0 - 2.0 * t),
        Self::Max => 1.0, Self::Line => t, Self::Round => (1.0 - (1.0-t)*(1.0-t)).sqrt(),
        Self::Root => t.sqrt() } }
}
pub const SHAPE_ITEMS: &[(&str, &str)] = &[("SHARP","Sharp"),("SMOOTH","Smooth"),
    ("MAX","Max"),("LINE","Line"),("ROUND","Round"),("ROOT","Root")];
#[derive(Clone, Debug)]
pub struct ShutterCurve { pub preset: CurvePreset, pub extend_extrapolate: bool }
impl Default for ShutterCurve { fn default() -> Self {
    ShutterCurve { preset: CurvePreset::Smooth, extend_extrapolate: false } } }
pub fn render_shutter_curve_preset_exec(curve: &mut ShutterCurve, preset: CurvePreset) {
    curve.extend_extrapolate = false; curve.preset = preset; }
#[cfg(test)] mod tests { use super::*;
    #[test] fn range_and_job() { let scene = Scene::default();
        let props = RenderProps { animation: true, frame_start: Some(10), ..Default::default() };
        assert_eq!(get_render_operator_frame_range(&props, &scene), (10, 250));
        let mut job = RenderJob::new(&scene, &RenderProps::default());
        job.startjob(); assert_eq!(job.step(), 1.0); assert_eq!(job.state, RenderState::Finished);
        assert_eq!(CurvePreset::Line.eval(0.25), 0.25); } }
