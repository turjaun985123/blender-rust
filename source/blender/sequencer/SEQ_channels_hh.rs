//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_channels.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: none beyond stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_channels.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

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

pub const SEQ_CHANNEL_NONE: u32 = 0;
pub const SEQ_CHANNEL_LOCK: u32 = 1 << 0;
pub const SEQ_CHANNEL_MUTE: u32 = 1 << 1;
pub const MAX_CHANNELS: i32 = 128;

#[derive(Clone, Debug, PartialEq)]
pub struct SeqTimelineChannel {
    pub index: i32,
    pub name: String,
    pub flag: u32,
}
impl SeqTimelineChannel {
    pub fn new(index: i32) -> Self {
        Self { index, name: format!("Channel {}", index + 1), flag: SEQ_CHANNEL_NONE }
    }
    pub fn is_locked(&self) -> bool { self.flag & SEQ_CHANNEL_LOCK != 0 }
    pub fn is_muted(&self) -> bool { self.flag & SEQ_CHANNEL_MUTE != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Editing {
    pub channels: Vec<SeqTimelineChannel>,
    pub displayed_channels: Vec<SeqTimelineChannel>,
    pub seqbase: SeqBase,
    pub active_strip: Option<u64>,
}
pub fn channels_displayed_get(ed: &Editing) -> &[SeqTimelineChannel] { &ed.displayed_channels }
/// Ensure one channel record per index 0..MAX_CHANNELS, preserving existing.
pub fn channels_ensure(channels: &mut Vec<SeqTimelineChannel>) {
    for index in 0..MAX_CHANNELS {
        if !channels.iter().any(|c| c.index == index) {
            channels.push(SeqTimelineChannel::new(index));
        }
    }
    channels.sort_by_key(|c| c.index);
}
pub fn channels_duplicate(dst: &mut Vec<SeqTimelineChannel>, src: &[SeqTimelineChannel]) {
    *dst = src.to_vec();
}
pub fn channels_free(channels: &mut Vec<SeqTimelineChannel>) { channels.clear(); }
pub fn channel_get_by_index<'a>(channels: &'a [SeqTimelineChannel], index: i32)
    -> Option<&'a SeqTimelineChannel> {
    channels.iter().find(|c| c.index == index)
}
/// Channels of the seqbase owning `strip` (meta contents have their own list
/// upstream; here the top-level list is returned when the strip is found).
pub fn get_channels_by_strip<'a>(ed: &'a Editing, strip_id: u64)
    -> Option<&'a [SeqTimelineChannel]> {
    fn contains(strips: &[Strip], id: u64) -> bool {
        strips.iter().any(|s| s.id == id || contains(&s.seqbase, id))
    }
    if contains(&ed.seqbase, strip_id) { Some(&ed.channels) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ensure_all_channels() {
        let mut ch = vec![SeqTimelineChannel { index: 3, name: "V".into(), flag: SEQ_CHANNEL_MUTE }];
        channels_ensure(&mut ch);
        assert_eq!(ch.len(), MAX_CHANNELS as usize);
        assert!(channel_get_by_index(&ch, 3).unwrap().is_muted());
        assert_eq!(channel_get_by_index(&ch, 0).unwrap().name, "Channel 1");
    }
}
