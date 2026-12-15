//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_select.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: none beyond stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_select.hh";
pub const ORIGINAL_LINES: u32 = 24;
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditingSelect {
    pub seqbase: SeqBase,
    pub active_strip: Option<u64>,
}
pub fn select_active_get(ed: &EditingSelect) -> Option<u64> {
    ed.active_strip.filter(|id| ed.seqbase.iter().any(|s| s.id == *id))
}
pub fn select_active_set(ed: &mut EditingSelect, strip: Option<u64>) {
    ed.active_strip = strip;
    if let Some(id) = strip {
        if let Some(s) = ed.seqbase.iter_mut().find(|s| s.id == id) { s.selected = true; }
    }
}
/// Active strip plus the other selected strip (pair operations); false
/// unless exactly an active and one other selected strip exist.
pub fn select_active_get_pair(ed: &EditingSelect) -> Option<(u64, u64)> {
    let active = select_active_get(ed)?;
    let others: Vec<u64> = ed.seqbase.iter()
        .filter(|s| s.selected && s.id != active).map(|s| s.id).collect();
    if others.len() == 1 { Some((active, others[0])) } else { None }
}
pub fn select_has_any(ed: &EditingSelect) -> bool {
    ed.seqbase.iter().any(|s| s.selected)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_pair() {
        let mut ed = EditingSelect { seqbase: vec![
            Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 1, 10.0),
            Strip::new(2, "b", STRIP_TYPE_MOVIE, 0.0, 2, 10.0)], active_strip: None };
        assert!(!select_has_any(&ed));
        select_active_set(&mut ed, Some(1));
        ed.seqbase[1].selected = true;
        assert_eq!(select_active_get_pair(&ed), Some((1, 2)));
    }
}
