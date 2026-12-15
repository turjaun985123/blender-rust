//! Viewport (OpenGL) render operator: frame gathering, multiview setup, write paths, modal job state.
//!
//! Original: `source/blender/editors/render/render_opengl.cc` (1511 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_opengl.cc";
pub const ORIGINAL_LINES: u32 = 1511;
pub const STATUS: &str = "written-partial: GPU viewport drawing, image/file writing and window-manager modal/job integration omitted; frame/view/path/job logic over stand-ins";

/// Static operator definition mirroring the upstream `wmOperatorType` setup:
/// identity, callbacks (by name, resolved by the host), flags and RNA props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub exec: Option<&'static str>, pub poll: Option<&'static str>,
    pub invoke: Option<&'static str>, pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>, pub ui: Option<&'static str>,
    pub flags: &'static [&'static str],
    pub properties: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RENDER_OT_opengl", name: "Viewport Render",
        description: "Take a snapshot of the active viewport", exec: Some("screen_opengl_render_exec"), poll: Some("ED_operator_screenactive"),
        invoke: Some("screen_opengl_render_invoke"), modal: Some("screen_opengl_render_modal"), cancel: Some("screen_opengl_render_cancel"), ui: None,
        flags: &[], properties: &[("animation", "bool"), ("render_keyed_only", "bool"), ("sequencer", "bool"), ("write_still", "bool"), ("view_context", "bool")] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderSource { Viewport, SequencerScene }
#[derive(Clone, Debug, PartialEq)]
pub struct OpenGlRenderProps { pub animation: bool, pub write_still: bool,
    pub view_context: bool, pub sequencer: bool, pub render_keyed_only: bool }
impl Default for OpenGlRenderProps {
    fn default() -> Self { Self{animation:false,write_still:false,view_context:true,sequencer:false,render_keyed_only:false} }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderView { pub name: String, pub suffix: String, pub use_for_render: bool }
/// Multiview only when enabled and >1 view is used for rendering.
pub fn is_multiview(enabled: bool, views: &[RenderView]) -> bool {
    enabled && views.iter().filter(|v| v.use_for_render).count() > 1
}
pub fn views_setup(enabled: bool, views: &[RenderView]) -> Vec<RenderView> {
    let fallback = || vec![RenderView{name:"left".into(),suffix:String::new(),use_for_render:true}];
    if !enabled { return fallback(); }
    let active: Vec<_> = views.iter().filter(|v| v.use_for_render).cloned().collect();
    if active.is_empty() { fallback() } else { active }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameSource { AnimationData, GreasePencil, Id }
/// Sorted de-duplicated frames: keyed-only keeps keyed frames in range,
/// otherwise every frame in `start..=end` stepping by `step` (min 1).
pub fn gather_frames(start: i32, end: i32, step: i32, keyed_only: bool,
                     keyed: &[(FrameSource, i32)]) -> Vec<i32> {
    if end < start { return Vec::new(); }
    if keyed_only {
        return keyed.iter().map(|(_, f)| *f).filter(|f| *f >= start && *f <= end)
            .collect::<BTreeSet<_>>().into_iter().collect();
    }
    let step = step.max(1); let mut out = Vec::new(); let mut f = start;
    while f <= end { out.push(f); f += step; } out
}
/// Expand `####` frame placeholders and insert a view suffix before the ext.
pub fn output_path(template: &str, frame: i32, view_suffix: &str) -> String {
    let mut out = String::new(); let chars: Vec<char> = template.chars().collect(); let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#' { let mut n = 0;
            while i < chars.len() && chars[i] == '#' { n += 1; i += 1; }
            out.push_str(&format!("{:0width$}", frame, width = n));
        } else { out.push(chars[i]); i += 1; }
    }
    if !view_suffix.is_empty() {
        if let Some(dot) = out.rfind('.') { out.insert_str(dot, view_suffix); }
        else { out.push_str(view_suffix); }
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobPhase { Idle, Rendering, Writing, Done, Cancelled }
/// Stand-in for `OGLRender` + write task: modal stepping renders one frame
/// (all views), queues writes, honours cancellation between frames.
#[derive(Clone, Debug)]
pub struct OglRender { pub props: OpenGlRenderProps, pub frames: Vec<i32>,
    pub views: Vec<RenderView>, pub phase: JobPhase, pub next_frame: usize,
    pub written: Vec<String>, pub pending_writes: Vec<String>,
    pub output_template: String, pub cancel_requested: bool }
impl OglRender {
    pub fn new(props: OpenGlRenderProps, frames: Vec<i32>, views: Vec<RenderView>, template: &str) -> Self {
        Self{props,frames,views,phase:JobPhase::Idle,next_frame:0,written:Vec::new(),
             pending_writes:Vec::new(),output_template:template.to_string(),cancel_requested:false}
    }
    pub fn init(&mut self) -> JobPhase {
        self.phase = if self.frames.is_empty() { JobPhase::Done } else { JobPhase::Rendering };
        self.phase
    }
    /// One modal step; false when the job should stop.
    pub fn step(&mut self) -> bool {
        if self.cancel_requested { self.phase = JobPhase::Cancelled; return false; }
        if self.phase != JobPhase::Rendering { return false; }
        if self.next_frame >= self.frames.len() { self.flush_writes(); self.phase = JobPhase::Done; return false; }
        let frame = self.frames[self.next_frame]; self.next_frame += 1;
        if self.props.write_still || self.props.animation {
            for view in &self.views {
                self.pending_writes.push(output_path(&self.output_template, frame, &view.suffix));
            }
        }
        self.flush_writes();
        if self.next_frame >= self.frames.len() { self.phase = JobPhase::Done; }
        self.phase == JobPhase::Rendering
    }
    fn flush_writes(&mut self) { self.written.append(&mut self.pending_writes); }
    pub fn cancel(&mut self) { self.cancel_requested = true;
        if self.phase == JobPhase::Rendering { self.phase = JobPhase::Cancelled; } }
    pub fn progress(&self) -> f32 {
        if self.frames.is_empty() { 1.0 } else { self.next_frame as f32 / self.frames.len() as f32 }
    }
    pub fn description(&self) -> &'static str {
        if self.props.animation { "Render the active viewport for all frames" }
        else { "Take a snapshot of the active viewport" }
    }
}
pub fn poll(screen_active: bool) -> bool { screen_active }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn frames_and_paths() {
        assert_eq!(gather_frames(1, 10, 3, false, &[]), vec![1, 4, 7, 10]);
        let k = [(FrameSource::AnimationData, 5), (FrameSource::GreasePencil, 5), (FrameSource::Id, 99)];
        assert_eq!(gather_frames(1, 10, 1, true, &k), vec![5]);
        assert_eq!(output_path("/tmp/f_####.png", 7, "_R"), "/tmp/f_0007_R.png");
    }
    #[test] fn job_runs() {
        let mut p = OpenGlRenderProps::default(); p.animation = true;
        let mut job = OglRender::new(p, vec![1, 2], views_setup(false, &[]), "/tmp/##.png");
        assert_eq!(job.init(), JobPhase::Rendering);
        while job.step() {}
        assert_eq!(job.written, vec!["/tmp/01.png", "/tmp/02.png"]);
        assert_eq!(operator_by_idname("RENDER_OT_opengl").unwrap().poll, Some("ED_operator_screenactive"));
    }
}
