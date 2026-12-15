//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_render.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: actual rendering, GPU context and ImBuf are state records; scale/mute logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_render.hh";
pub const ORIGINAL_LINES: u32 = 113;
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderData {
    pub main_id: u64,
    pub depsgraph_id: u64,
    pub scene_id: u64,
    pub rectx: i32,
    pub recty: i32,
    pub preview_render_size: i32,
    pub use_proxies: bool,
    pub ignore_missing_media: bool,
    pub skip_cache: bool,
    pub is_prefetch_render: bool,
    pub is_playing: bool,
    pub is_scrubbing: bool,
    pub view_id: i32,
    pub render_id: Option<u64>,
    pub gpu_offscreen_id: Option<u64>,
    pub gpu_viewport_id: Option<u64>,
    pub scene_render_scale: i16,
}
pub fn render_new_render_data(main_id: u64, depsgraph_id: u64, scene_id: u64,
                              rectx: i32, recty: i32, preview_render_size: i32,
                              render_id: Option<u64>, scene_render_scale: i16) -> RenderData {
    RenderData { main_id, depsgraph_id, scene_id, rectx, recty, preview_render_size,
                 render_id, scene_render_scale, ..Default::default() }
}
pub fn rendersize_to_scale_factor(render_size: i32) -> f32 {
    match render_size {
        SEQ_RENDER_SIZE_PROXY_25 => 0.25,
        SEQ_RENDER_SIZE_PROXY_50 => 0.5,
        SEQ_RENDER_SIZE_PROXY_75 => 0.75,
        SEQ_RENDER_SIZE_PROXY_100 | SEQ_RENDER_SIZE_FULL_DEPRECATED => 1.0,
        _ => 1.0,
    }
}
pub fn get_render_scale_factor(render_size: i32, scene_render_scale: i16) -> f32 {
    if render_size == SEQ_RENDER_SIZE_SCENE {
        scene_render_scale as f32 / 100.0
    } else {
        rendersize_to_scale_factor(render_size)
    }
}
pub fn get_render_scale_factor_context(context: &RenderData) -> f32 {
    get_render_scale_factor(context.preview_render_size, context.scene_render_scale)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuContextState { Unsupported, Success, AlreadyActive }
#[derive(Clone, Debug, Default)]
pub struct GpuContext { pub supported: bool, pub active: bool }
impl GpuContext {
    pub fn render_begin_gpu(&mut self) -> GpuContextState {
        if !self.supported { return GpuContextState::Unsupported; }
        if self.active { return GpuContextState::AlreadyActive; }
        self.active = true;
        GpuContextState::Success
    }
    pub fn render_end_gpu(&mut self, state: GpuContextState) {
        if state == GpuContextState::Success { self.active = false; }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub is_float: bool,
    pub linear_space: bool,
    pub memory_bytes: usize,
}
impl ImBuf {
    pub fn new(width: i32, height: i32, is_float: bool) -> Self {
        let bpp = if is_float { 16 } else { 4 };
        Self { width, height, is_float, linear_space: false,
               memory_bytes: (width.max(0) * height.max(0)) as usize * bpp }
    }
}
pub fn ensure_ibuf_is_linear_space(ibuf: &mut ImBuf, make_float: bool) {
    ibuf.linear_space = true;
    if make_float && !ibuf.is_float {
        *ibuf = ImBuf { linear_space: true, ..ImBuf::new(ibuf.width, ibuf.height, true) };
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelMute { pub index: i32, pub muted: bool }
pub fn render_is_muted(channels: &[ChannelMute], strip: &Strip) -> bool {
    strip.muted || channels.iter().find(|c| c.index == strip.channel)
        .map_or(false, |c| c.muted)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripElem {
    pub filename: String,
    pub orig_width: i32,
    pub orig_height: i32,
    pub orig_fps: f32,
}
/// Element for a timeline frame: index = frame - content start, clamped.
pub fn render_give_stripelem<'a>(strip: &Strip, elems: &'a [StripElem],
                                 timeline_frame: i32) -> Option<&'a StripElem> {
    if elems.is_empty() { return None; }
    let index = (timeline_frame as f32 - strip.content_start()).floor() as i32;
    let index = index.clamp(0, elems.len() as i32 - 1) as usize;
    elems.get(index)
}
/// Topmost unmuted strip at frame on/below `chanshown` (render stack head).
pub fn render_give_ibuf_strip(channels: &[ChannelMute], seqbase: &[Strip],
                              timeline_frame: f32, chanshown: i32) -> Option<u64> {
    seqbase.iter()
        .filter(|s| s.channel <= chanshown && s.contains_frame(timeline_frame)
                    && !render_is_muted(channels, s))
        .max_by_key(|s| s.channel)
        .map(|s| s.id)
}
pub fn render_scene_strip_thumbnail(size: i32, aspect: f32) -> ImBuf {
    let height = ((size as f32 / aspect.max(0.01)).round() as i32).max(1);
    ImBuf::new(size, height, false)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_and_mute() {
        assert_eq!(get_render_scale_factor(SEQ_RENDER_SIZE_SCENE, 50), 0.5);
        assert_eq!(get_render_scale_factor(SEQ_RENDER_SIZE_PROXY_25, 50), 0.25);
        let s = Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 3, 10.0);
        assert!(render_is_muted(&[ChannelMute { index: 3, muted: true }], &s));
        let mut gpu = GpuContext { supported: true, active: false };
        assert_eq!(gpu.render_begin_gpu(), GpuContextState::Success);
        assert_eq!(gpu.render_begin_gpu(), GpuContextState::AlreadyActive);
    }
}
