//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_thumbnail_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: thumbnail generation job modelled as request state; sizing logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_thumbnail_cache.hh";
pub const ORIGINAL_LINES: u32 = 74;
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

pub const THUMB_SIZE: i32 = 256;
pub const MAX_THUMBNAILS: usize = 5000;

/// Scale (width, height) so the longer side equals `size`, preserving aspect.
pub fn image_size_to_thumb_size(width: i32, height: i32, size: i32) -> (i32, i32) {
    if width <= 0 || height <= 0 { return (1, 1); }
    let aspect = width as f32 / height as f32;
    if width >= height {
        (size, ((size as f32 / aspect).round() as i32).max(1))
    } else {
        (((size as f32 * aspect).round() as i32).max(1), size)
    }
}
pub fn strip_can_have_thumbnail(strip: &Strip) -> bool {
    matches!(strip.strip_type, STRIP_TYPE_IMAGE | STRIP_TYPE_MOVIE | STRIP_TYPE_SCENE
             | STRIP_TYPE_MASK | STRIP_TYPE_MOVIECLIP | STRIP_TYPE_META)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThumbnailRequest {
    pub strip_id: u64,
    pub timeline_frame: f32,
    pub requested_at: u64,
    pub channel: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ThumbnailCacheState {
    pub entries: Vec<(u64, i32, u64)>, // (strip, frame, used_at)
    pub pending: Vec<ThumbnailRequest>,
    pub logical_time: u64,
}
impl ThumbnailCacheState {
    pub fn get(&mut self, strip: &Strip, timeline_frame: f32) -> Option<i32> {
        if !strip_can_have_thumbnail(strip) { return None; }
        self.logical_time += 1;
        let frame = timeline_frame.round() as i32;
        // Nearest cached frame for this strip.
        let best = self.entries.iter().filter(|(id, _, _)| *id == strip.id)
            .min_by_key(|(_, f, _)| (f - frame).abs())
            .map(|(_, f, _)| *f);
        if best.is_none() || best != Some(frame) {
            if !self.pending.iter().any(|r| r.strip_id == strip.id
                                         && r.timeline_frame == frame as f32) {
                self.pending.push(ThumbnailRequest { strip_id: strip.id,
                    timeline_frame: frame as f32, requested_at: self.logical_time,
                    channel: strip.channel });
            }
        }
        best
    }
    pub fn has_pending_scene_requests(&self, scene_strip_ids: &[u64]) -> bool {
        self.pending.iter().any(|r| scene_strip_ids.contains(&r.strip_id))
    }
    pub fn invalidate_strip(&mut self, strip_id: u64) {
        self.entries.retain(|(id, _, _)| *id != strip_id);
        self.pending.retain(|r| r.strip_id != strip_id);
    }
    pub fn maintain_capacity(&mut self) {
        while self.entries.len() > MAX_THUMBNAILS {
            let oldest = self.entries.iter().enumerate()
                .min_by_key(|(_, (_, _, used))| *used).map(|(i, _)| i);
            match oldest { Some(i) => { self.entries.remove(i); } None => break }
        }
    }
    pub fn discard_requests_outside(&mut self, rect: [f32; 4]) {
        self.pending.retain(|r| r.timeline_frame >= rect[0] && r.timeline_frame <= rect[2]
                                && r.channel as f32 >= rect[1]
                                && r.channel as f32 <= rect[3]);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.pending.clear();
    }
    pub fn destroy(&mut self) { self.clear(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thumb_size_and_requests() {
        assert_eq!(image_size_to_thumb_size(1920, 1080, THUMB_SIZE), (256, 144));
        assert_eq!(image_size_to_thumb_size(1080, 1920, THUMB_SIZE), (144, 256));
        let mut cache = ThumbnailCacheState::default();
        let strip = Strip::new(1, "m", STRIP_TYPE_MOVIE, 0.0, 1, 100.0);
        assert_eq!(cache.get(&strip, 10.0), None);
        assert_eq!(cache.pending.len(), 1);
        cache.discard_requests_outside([20.0, 0.0, 30.0, 5.0]);
        assert!(cache.pending.is_empty());
    }
}
