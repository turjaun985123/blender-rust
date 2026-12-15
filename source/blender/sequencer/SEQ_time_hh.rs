//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_time.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: keyframe slipping omitted; frame-index/boundbox/edit-point logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_time.hh";
pub const ORIGINAL_LINES: u32 = 64;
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

pub const SIDE_MOUSE: i32 = -1;
pub const SIDE_NONE: i32 = 0;
pub const SIDE_LEFT: i32 = 1;
pub const SIDE_RIGHT: i32 = 2;
pub const SIDE_BOTH: i32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
pub fn timeline_init_boundbox(frame_start: i32, frame_end: i32) -> RectF {
    RectF { xmin: frame_start as f32, ymin: 0.0, xmax: frame_end as f32, ymax: 0.0 }
}
pub fn timeline_expand_boundbox(seqbase: &[Strip], rect: &mut RectF) {
    for s in seqbase {
        rect.xmin = rect.xmin.min(s.content_start());
        rect.xmax = rect.xmax.max(s.content_end());
        rect.ymax = rect.ymax.max(s.channel as f32 + 1.0);
        timeline_expand_boundbox(&s.seqbase, rect);
    }
}
pub fn timeline_boundbox(frame_start: i32, frame_end: i32, seqbase: &[Strip]) -> RectF {
    let mut rect = timeline_init_boundbox(frame_start, frame_end);
    if let Some(first) = seqbase.first() {
        rect.xmin = first.content_start();
        rect.xmax = first.content_end();
    }
    timeline_expand_boundbox(seqbase, &mut rect);
    rect
}
/// Next/previous edit point (strip start/end) from a frame.
pub fn time_find_next_prev_edit(seqbase: &[Strip], timeline_frame: i32, side: i32,
                               do_skip_mute: bool, do_center: bool,
                               do_unselected: bool) -> i32 {
    let mut points: Vec<i32> = Vec::new();
    fn walk(strips: &[Strip], skip_mute: bool, center: bool, unselected: bool,
            points: &mut Vec<i32>) {
        for s in strips {
            if skip_mute && s.muted { continue; }
            if unselected && s.selected { continue; }
            points.push(s.content_start() as i32);
            points.push(s.content_end() as i32);
            if center {
                points.push(((s.content_start() + s.content_end()) * 0.5) as i32);
            }
            walk(&s.seqbase, skip_mute, center, unselected, points);
        }
    }
    walk(seqbase, do_skip_mute, do_center, do_unselected, &mut points);
    points.sort(); points.dedup();
    match side {
        SIDE_LEFT => points.iter().rev().find(|&&p| p < timeline_frame)
            .copied().unwrap_or(timeline_frame),
        SIDE_RIGHT => points.iter().find(|&&p| p > timeline_frame)
            .copied().unwrap_or(timeline_frame),
        _ => timeline_frame,
    }
}
/// Frame index within strip content for a timeline frame, honouring
/// retiming speed factor and start offset.
pub fn give_frame_index(strip: &Strip, timeline_frame: f32, speed_factor: f32) -> f32 {
    (timeline_frame - strip.content_start()) * speed_factor + strip.start_offset
}
pub fn time_update_meta_strip_range(strip_meta: &mut Strip) {
    if strip_meta.seqbase.is_empty() { return; }
    let start = strip_meta.seqbase.iter().map(|s| s.content_start())
        .fold(f32::INFINITY, f32::min);
    let end = strip_meta.seqbase.iter().map(|s| s.content_end())
        .fold(f32::NEG_INFINITY, f32::max);
    strip_meta.start = start;
    strip_meta.length = (end - start).max(0.0);
    strip_meta.start_offset = 0.0;
    strip_meta.end_offset = 0.0;
}
/// Slip content within the strip without moving it on the timeline.
pub fn time_slip_strip(strip: &mut Strip, frame_delta: i32, subframe_delta: f32) {
    let delta = frame_delta as f32 + subframe_delta;
    let max_slip = (strip.length - (strip.content_end() - strip.content_start())).max(0.0);
    strip.start_offset = (strip.start_offset + delta).clamp(0.0, max_slip + strip.start_offset);
    strip.anim_start_offset += delta;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_and_meta_range() {
        let base = vec![Strip::new(1, "a", STRIP_TYPE_MOVIE, 10.0, 1, 20.0),
                        Strip::new(2, "b", STRIP_TYPE_MOVIE, 50.0, 1, 20.0)];
        assert_eq!(time_find_next_prev_edit(&base, 35, SIDE_RIGHT, false, false, false), 50);
        assert_eq!(time_find_next_prev_edit(&base, 35, SIDE_LEFT, false, false, false), 30);
        let mut meta = Strip::new(3, "m", STRIP_TYPE_META, 0.0, 2, 0.0);
        meta.seqbase = base;
        time_update_meta_strip_range(&mut meta);
        assert_eq!((meta.start, meta.length), (10.0, 60.0));
        assert_eq!(give_frame_index(&meta, 20.0, 1.0), 10.0);
    }
}
