//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_iterator.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: channel mute/lock lookup uses stand-in channel records.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_iterator.hh";
pub const ORIGINAL_LINES: u32 = 147;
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

pub const RELATION_NONE: u32 = 0;
pub const RELATION_EFFECTS: u32 = 1 << 0;
pub const RELATION_INPUTS: u32 = 1 << 1;
pub const RELATION_META_CONTENTS: u32 = 1 << 2;
pub const RELATION_CONNECTED: u32 = 1 << 3;
pub const RELATION_SELECTED_CONNECTED: u32 = 1 << 4;
pub const RELATION_EFFECT_CHAIN: u32 = RELATION_EFFECTS | RELATION_INPUTS;
pub const RELATION_CONNECTED_EFFECT_CHAIN: u32 = RELATION_EFFECT_CHAIN | RELATION_CONNECTED;

pub fn foreach_strip<F: FnMut(&Strip) -> bool>(seqbase: &[Strip], callback: &mut F) {
    for strip in seqbase {
        if !callback(strip) { return; }
    }
}
pub fn query_selected_strips(seqbase: &[Strip]) -> Vec<u64> {
    seqbase.iter().filter(|s| s.selected).map(|s| s.id).collect()
}
pub fn query_unselected_strips(seqbase: &[Strip]) -> Vec<u64> {
    seqbase.iter().filter(|s| !s.selected).map(|s| s.id).collect()
}
pub fn query_all_strips(seqbase: &[Strip]) -> Vec<u64> {
    seqbase.iter().map(|s| s.id).collect()
}
pub fn query_all_strips_recursive(seqbase: &[Strip]) -> Vec<u64> {
    let mut out = Vec::new();
    fn walk(strips: &[Strip], out: &mut Vec<u64>) {
        for s in strips { out.push(s.id); walk(&s.seqbase, out); }
    }
    walk(seqbase, &mut out);
    out
}
pub fn query_strips_recursive_at_frame(seqbase: &[Strip], timeline_frame: i32) -> Vec<u64> {
    let mut out = Vec::new();
    fn walk(strips: &[Strip], frame: f32, out: &mut Vec<u64>) {
        for s in strips {
            if s.contains_frame(frame) { out.push(s.id); walk(&s.seqbase, frame, out); }
        }
    }
    walk(seqbase, timeline_frame as f32, &mut out);
    out
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelState { pub index: i32, pub muted: bool, pub locked: bool }
fn channel_muted(channels: &[ChannelState], index: i32) -> bool {
    channels.iter().find(|c| c.index == index).map_or(false, |c| c.muted)
}
/// Rendered strips at frame: unmuted, on/below displayed channel, plus
/// effect inputs recursively (inputs render even if below a muted channel
/// only when reached through an effect, matching upstream stack logic).
pub fn query_rendered_strips(channels: &[ChannelState], seqbase: &[Strip],
                             timeline_frame: i32, displayed_channel: i32) -> Vec<u64> {
    let frame = timeline_frame as f32;
    let mut out: Vec<u64> = Vec::new();
    fn add_with_inputs(seqbase: &[Strip], id: u64, out: &mut Vec<u64>) {
        if out.contains(&id) { return; }
        if let Some(s) = seqbase.iter().find(|s| s.id == id) {
            for input in [s.input1, s.input2].into_iter().flatten() {
                add_with_inputs(seqbase, input, out);
            }
            out.push(id);
        }
    }
    for s in seqbase {
        if s.channel <= displayed_channel && !s.muted
            && !channel_muted(channels, s.channel) && s.contains_frame(frame) {
            add_with_inputs(seqbase, s.id, &mut out);
        }
    }
    out
}
pub fn query_rendered_strips_sorted(channels: &[ChannelState], seqbase: &[Strip],
                                    timeline_frame: i32, chanshown: i32) -> Vec<u64> {
    let mut ids = query_rendered_strips(channels, seqbase, timeline_frame, chanshown);
    ids.sort_by_key(|id| seqbase.iter().find(|s| s.id == *id).map_or(0, |s| s.channel));
    ids
}
pub fn must_render_strip(strip_stack: &[u64], target_strip: u64) -> bool {
    strip_stack.contains(&target_strip)
}
/// Expand a set by relations: effects using a strip, its inputs, meta
/// contents, and connected strips (connections as id pairs).
pub fn expand_strips(seqbase: &[Strip], connections: &[(u64, u64)],
                     strips: &mut Vec<u64>, include: u32) {
    let mut i = 0;
    while i < strips.len() {
        let id = strips[i];
        let mut add = |candidate: u64, strips: &mut Vec<u64>| {
            if !strips.contains(&candidate) { strips.push(candidate); }
        };
        if include & RELATION_EFFECTS != 0 {
            for s in seqbase {
                if s.input1 == Some(id) || s.input2 == Some(id) { add(s.id, strips); }
            }
        }
        if let Some(s) = seqbase.iter().find(|s| s.id == id) {
            if include & RELATION_INPUTS != 0 {
                for input in [s.input1, s.input2].into_iter().flatten() { add(input, strips); }
            }
            if include & RELATION_META_CONTENTS != 0 {
                for child in query_all_strips_recursive(&s.seqbase) { add(child, strips); }
            }
        }
        if include & (RELATION_CONNECTED | RELATION_SELECTED_CONNECTED) != 0 {
            for &(a, b) in connections {
                let other = if a == id { Some(b) } else if b == id { Some(a) } else { None };
                if let Some(other) = other {
                    let selected_ok = include & RELATION_SELECTED_CONNECTED == 0
                        || seqbase.iter().find(|s| s.id == other).map_or(false, |s| s.selected);
                    if selected_ok { add(other, strips); }
                }
            }
        }
        i += 1;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rendered_and_expand() {
        let mut fx = Strip::new(3, "fx", STRIP_TYPE_CROSS, 0.0, 2, 50.0);
        fx.input1 = Some(1); fx.input2 = Some(2);
        let base = vec![Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 1, 50.0),
                        Strip::new(2, "b", STRIP_TYPE_MOVIE, 0.0, 1, 50.0), fx];
        assert_eq!(query_rendered_strips(&[], &base, 10, 2), vec![1, 2, 3]);
        let mut set = vec![1];
        expand_strips(&base, &[], &mut set, RELATION_EFFECT_CHAIN);
        assert!(set.contains(&2) && set.contains(&3));
    }
}
