//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_retiming.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: sound animation sync omitted; key/segment logic ported on stand-in keys.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_retiming.hh";
pub const ORIGINAL_LINES: u32 = 90;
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

pub const RETIMING_KEY_NONE: u32 = 0;
pub const RETIMING_KEY_TRANSITION_START: u32 = 1 << 0;
pub const RETIMING_KEY_TRANSITION_END: u32 = 1 << 1;
pub const RETIMING_KEY_FREEZE_FRAME: u32 = 1 << 2;
pub const RETIMING_KEY_SELECTED: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeqRetimingKey {
    pub id: u64,
    /// Frame index within strip content.
    pub frame_index: f32,
    pub flag: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RetimingData {
    pub keys: Vec<SeqRetimingKey>,
    pub next_id: u64,
}
impl RetimingData {
    pub fn ensure(&mut self) {}
    pub fn clear(&mut self) { self.keys.clear(); }
    pub fn count(&self) -> usize { self.keys.len() }
    pub fn has_keys(&self) -> bool { !self.keys.is_empty() }
    fn sort(&mut self) {
        self.keys.sort_by(|a, b| a.frame_index.partial_cmp(&b.frame_index).unwrap());
    }
    pub fn add_key(&mut self, frame_index: f32) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.keys.push(SeqRetimingKey { id, frame_index, flag: RETIMING_KEY_NONE });
        self.sort();
        id
    }
    pub fn remove_key(&mut self, key_id: u64) {
        self.keys.retain(|k| k.id != key_id);
    }
    pub fn remove_multiple_keys(&mut self, ids: &[u64]) {
        self.keys.retain(|k| !ids.contains(&k.id));
    }
    pub fn key_index(&self, key_id: u64) -> Option<usize> {
        self.keys.iter().position(|k| k.id == key_id)
    }
    pub fn last_key(&self) -> Option<&SeqRetimingKey> { self.keys.last() }
    pub fn is_last_key(&self, key_id: u64) -> bool {
        self.keys.last().map_or(false, |k| k.id == key_id)
    }
    pub fn find_segment_start_key(&self, frame_index: f32) -> Option<&SeqRetimingKey> {
        self.keys.iter().rev().find(|k| k.frame_index <= frame_index)
    }
    pub fn key_by_frame(&self, frame_index: f32) -> Option<&SeqRetimingKey> {
        self.keys.iter().find(|k| (k.frame_index - frame_index).abs() < 0.5)
    }
}
pub fn retiming_is_allowed(strip: &Strip) -> bool {
    matches!(strip.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_SOUND | STRIP_TYPE_SCENE
             | STRIP_TYPE_MOVIECLIP | STRIP_TYPE_IMAGE)
}
pub fn left_fake_key_frame_get(strip: &Strip) -> i32 { strip.content_start() as i32 }
pub fn right_fake_key_frame_get(strip: &Strip) -> i32 { strip.content_end() as i32 }
pub fn fake_retiming_key_init(strip: &Strip, frame: i32) -> SeqRetimingKey {
    SeqRetimingKey { id: 0, frame_index: frame as f32 - strip.content_start(), flag: 0 }
}
pub fn ensure_left_and_right_keys(strip: &Strip, data: &mut RetimingData) {
    if data.keys.first().map_or(true, |k| k.frame_index > 0.0) {
        data.add_key(0.0);
    }
    let end = strip.content_end() - strip.content_start();
    if data.keys.last().map_or(true, |k| k.frame_index < end) {
        data.add_key(end);
    }
}
pub fn realize_fake_keys(strip: &Strip, data: &mut RetimingData) {
    ensure_left_and_right_keys(strip, data);
}
pub fn retiming_reset(data: &mut RetimingData) { data.clear(); }
/// Speed of segment starting at key: content frames per timeline frame,
/// approximated from neighbouring key spacing vs strip length share.
pub fn retiming_key_speed_get(data: &RetimingData, key_id: u64, strip: &Strip) -> f32 {
    let Some(i) = data.key_index(key_id) else { return 1.0 };
    if i + 1 >= data.keys.len() { return 1.0; }
    let span = data.keys[i + 1].frame_index - data.keys[i].frame_index;
    let total = (strip.content_end() - strip.content_start()).max(1.0);
    if span <= 0.0 { 0.0 } else { span / total * data.keys.len() as f32 }
}
pub fn retiming_key_is_transition_type(key: &SeqRetimingKey) -> bool {
    key.flag & (RETIMING_KEY_TRANSITION_START | RETIMING_KEY_TRANSITION_END) != 0
}
pub fn retiming_key_is_transition_start(key: &SeqRetimingKey) -> bool {
    key.flag & RETIMING_KEY_TRANSITION_START != 0
}
pub fn retiming_key_is_freeze_frame(key: &SeqRetimingKey) -> bool {
    key.flag & RETIMING_KEY_FREEZE_FRAME != 0
}
pub fn retiming_add_transition(data: &mut RetimingData, key_id: u64, offset: f32)
    -> Option<u64> {
    let start = data.keys.iter().find(|k| k.id == key_id)?.frame_index;
    if let Some(k) = data.keys.iter_mut().find(|k| k.id == key_id) {
        k.flag |= RETIMING_KEY_TRANSITION_START;
    }
    let end_id = data.add_key(start + offset);
    if let Some(k) = data.keys.iter_mut().find(|k| k.id == end_id) {
        k.flag |= RETIMING_KEY_TRANSITION_END;
    }
    Some(end_id)
}
pub fn retiming_add_freeze_frame(data: &mut RetimingData, key_id: u64, offset: i32)
    -> Option<u64> {
    let start = data.keys.iter().find(|k| k.id == key_id)?.frame_index;
    let id = data.add_key(start + offset as f32);
    if let Some(k) = data.keys.iter_mut().find(|k| k.id == id) {
        k.flag |= RETIMING_KEY_FREEZE_FRAME;
    }
    Some(id)
}
pub fn retiming_transition_start_get<'a>(data: &'a RetimingData, key: &SeqRetimingKey)
    -> Option<&'a SeqRetimingKey> {
    if retiming_key_is_transition_start(key) {
        return data.keys.iter().find(|k| k.id == key.id);
    }
    let i = data.key_index(key.id)?;
    data.keys[..i].iter().rev().find(|k| retiming_key_is_transition_start(k))
}
#[derive(Clone, Debug, Default)]
pub struct RetimingSelection { pub selected: Vec<u64> }
impl RetimingSelection {
    pub fn clear(&mut self) -> bool {
        let had = !self.selected.is_empty();
        self.selected.clear();
        had
    }
    pub fn append(&mut self, key_id: u64) {
        if !self.selected.contains(&key_id) { self.selected.push(key_id); }
    }
    pub fn remove(&mut self, key_id: u64) { self.selected.retain(|&k| k != key_id); }
    pub fn contains(&self, key_id: u64) -> bool { self.selected.contains(&key_id) }
    pub fn has_whole_transition(&self, data: &RetimingData, key_id: u64) -> bool {
        let Some(key) = data.keys.iter().find(|k| k.id == key_id) else { return false };
        let Some(start) = retiming_transition_start_get(data, key) else { return false };
        let Some(i) = data.key_index(start.id) else { return false };
        data.keys.get(i + 1).map_or(false, |end| {
            self.contains(start.id) && self.contains(end.id)
        })
    }
}
pub fn retiming_show_keys(strip: &Strip, data: &RetimingData) -> bool {
    retiming_is_allowed(strip) && data.has_keys()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_and_transition() {
        let strip = Strip::new(1, "m", STRIP_TYPE_MOVIE, 10.0, 1, 100.0);
        let mut data = RetimingData::default();
        ensure_left_and_right_keys(&strip, &mut data);
        assert_eq!(data.count(), 2);
        let mid = data.add_key(50.0);
        let end = retiming_add_transition(&mut data, mid, 10.0).unwrap();
        assert!(retiming_key_is_transition_type(
            data.keys.iter().find(|k| k.id == end).unwrap()));
        assert_eq!(data.find_segment_start_key(55.0).unwrap().id, mid);
    }
}
