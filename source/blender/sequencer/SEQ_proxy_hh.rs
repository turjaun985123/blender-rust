//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_proxy.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: proxy file generation/job execution modelled as queue state.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_proxy.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial";

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: u32 = 15;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_TRANSFORM_LEGACY: u32 = 27;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;

/// Stand-in for DNA `Strip` (identity by `id`, inputs by id).
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub start: f32,
    pub length: f32,
    pub start_offset: f32,
    pub end_offset: f32,
    pub anim_start_offset: f32,
    pub input1: Option<u64>,
    pub input2: Option<u64>,
    pub selected: bool,
    pub muted: bool,
    pub locked: bool,
    pub seqbase: Vec<Strip>,
}
impl Strip {
    pub fn new(id: u64, name: &str, strip_type: u32, start: f32, channel: i32, length: f32) -> Self {
        Self { id, name: name.to_string(), strip_type, channel, start, length,
               start_offset: 0.0, end_offset: 0.0, anim_start_offset: 0.0,
               input1: None, input2: None, selected: false, muted: false,
               locked: false, seqbase: Vec::new() }
    }
    pub fn end(&self) -> f32 { self.start + self.length }
    pub fn content_start(&self) -> f32 { self.start + self.start_offset }
    pub fn content_end(&self) -> f32 { self.end() - self.end_offset }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.content_start() && frame < self.content_end()
    }
    pub fn is_effect(&self) -> bool {
        matches!(self.strip_type, 8..=16 | 25..=31 | 40..=42)
    }
    pub fn has_path(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE
                 | STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD)
    }
}
pub type SeqBase = Vec<Strip>;

pub const SEQ_RENDER_SIZE_NONE: i32 = -1;
pub const SEQ_RENDER_SIZE_SCENE: i32 = 0;
pub const SEQ_RENDER_SIZE_PROXY_25: i32 = 25;
pub const SEQ_RENDER_SIZE_PROXY_50: i32 = 50;
pub const SEQ_RENDER_SIZE_PROXY_75: i32 = 75;
pub const SEQ_RENDER_SIZE_PROXY_100: i32 = 99;
pub const SEQ_RENDER_SIZE_FULL_DEPRECATED: i32 = 100;
/// IMB_Proxy_Size stand-ins.
pub const IMB_PROXY_NONE: i32 = 0;
pub const IMB_PROXY_25: i32 = 1;
pub const IMB_PROXY_50: i32 = 2;
pub const IMB_PROXY_75: i32 = 3;
pub const IMB_PROXY_100: i32 = 4;

pub fn rendersize_to_scale_factor(render_size: i32) -> f32 {
    match render_size {
        SEQ_RENDER_SIZE_PROXY_25 => 0.25,
        SEQ_RENDER_SIZE_PROXY_50 => 0.5,
        SEQ_RENDER_SIZE_PROXY_75 => 0.75,
        SEQ_RENDER_SIZE_PROXY_100 | SEQ_RENDER_SIZE_FULL_DEPRECATED => 1.0,
        _ => 1.0,
    }
}
pub fn rendersize_to_proxysize(render_size: i32) -> i32 {
    match render_size {
        SEQ_RENDER_SIZE_PROXY_25 => IMB_PROXY_25,
        SEQ_RENDER_SIZE_PROXY_50 => IMB_PROXY_50,
        SEQ_RENDER_SIZE_PROXY_75 => IMB_PROXY_75,
        SEQ_RENDER_SIZE_PROXY_100 | SEQ_RENDER_SIZE_FULL_DEPRECATED => IMB_PROXY_100,
        _ => IMB_PROXY_NONE,
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderDataLite {
    pub use_proxies: bool,
    pub preview_render_size: i32,
}
pub fn can_use_proxy(context: &RenderDataLite, strip: &Strip, proxy_size: i32,
                     strip_proxy_enabled: bool) -> bool {
    context.use_proxies && strip_proxy_enabled && proxy_size != IMB_PROXY_NONE
        && matches!(strip.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE)
}
pub fn proxy_set(strip_proxy_enabled: &mut bool, value: bool) {
    *strip_proxy_enabled = value;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProxyBuildContext {
    pub strip_id: u64,
    pub filepath: String,
    pub proxy_sizes: Vec<i32>,
    pub progress: f32,
    pub finished: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ProxyJob {
    pub main_id: u64,
    pub scene_id: u64,
    pub queue: Vec<ProxyBuildContext>,
    pub stop: bool,
}
impl ProxyJob {
    /// Queue a strip unless its path was already processed this job.
    pub fn proxy_build_start(&mut self, strip: &Strip, filepath: &str,
                             processed_paths: &mut Vec<String>,
                             build_only_on_bad_performance: bool,
                             performance_bad: bool) -> bool {
        if processed_paths.iter().any(|p| p == filepath) { return false; }
        if build_only_on_bad_performance && !performance_bad { return false; }
        processed_paths.push(filepath.to_string());
        self.queue.push(ProxyBuildContext { strip_id: strip.id,
            filepath: filepath.to_string(), proxy_sizes: vec![IMB_PROXY_25, IMB_PROXY_50],
            progress: 0.0, finished: false });
        true
    }
    pub fn proxy_build_process(&mut self, should_stop: bool) -> Option<f32> {
        if should_stop || self.stop { return None; }
        let ctx = self.queue.iter_mut().find(|c| !c.finished)?;
        ctx.progress = (ctx.progress + 0.25).min(1.0);
        if ctx.progress >= 1.0 { ctx.finished = true; }
        Some(ctx.progress)
    }
    pub fn proxy_build_finish(&mut self) {
        self.queue.retain(|c| !c.finished);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scales_and_queue() {
        assert_eq!(rendersize_to_scale_factor(SEQ_RENDER_SIZE_PROXY_50), 0.5);
        assert_eq!(rendersize_to_proxysize(SEQ_RENDER_SIZE_PROXY_25), IMB_PROXY_25);
        let mut job = ProxyJob::default();
        let strip = Strip::new(1, "m", STRIP_TYPE_MOVIE, 0.0, 1, 10.0);
        let mut processed = Vec::new();
        assert!(job.proxy_build_start(&strip, "/a.mov", &mut processed, false, false));
        assert!(!job.proxy_build_start(&strip, "/a.mov", &mut processed, false, false));
        while job.proxy_build_process(false).is_some() {}
        job.proxy_build_finish();
        assert!(job.queue.is_empty());
    }
}
