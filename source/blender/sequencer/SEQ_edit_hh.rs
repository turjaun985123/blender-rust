//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_edit.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: animation/driver remapping on split and meta-stack bookkeeping omitted.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_edit.hh";
pub const ORIGINAL_LINES: u32 = 114;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitMethod { Soft, Hard }
pub const SPLIT_SOFT: i32 = 0;
pub const SPLIT_HARD: i32 = 1;

pub fn edit_strip_swap(seqbase: &mut SeqBase, a: u64, b: u64) -> Result<(), &'static str> {
    let ia = seqbase.iter().position(|s| s.id == a).ok_or("strip not found")?;
    let ib = seqbase.iter().position(|s| s.id == b).ok_or("strip not found")?;
    let (sa, ca) = (seqbase[ia].start, seqbase[ia].channel);
    seqbase[ia].start = seqbase[ib].start;
    seqbase[ia].channel = seqbase[ib].channel;
    seqbase[ib].start = sa;
    seqbase[ib].channel = ca;
    Ok(())
}
pub fn edit_move_strip_to_seqbase(src: &mut SeqBase, dst: &mut SeqBase, strip: u64) -> bool {
    match src.iter().position(|s| s.id == strip) {
        Some(i) => { dst.push(src.remove(i)); true }
        None => false,
    }
}
pub fn edit_move_strip_to_meta(seqbase: &mut SeqBase, src_strip: u64, dst_meta: u64)
    -> Result<(), &'static str> {
    if src_strip == dst_meta { return Err("cannot move strip into itself"); }
    let i = seqbase.iter().position(|s| s.id == src_strip).ok_or("strip not found")?;
    let strip = seqbase.remove(i);
    match seqbase.iter_mut().find(|s| s.id == dst_meta && s.strip_type == STRIP_TYPE_META) {
        Some(meta) => { meta.seqbase.push(strip); Ok(()) }
        None => { seqbase.insert(i, strip); Err("destination is not a meta strip") }
    }
}
#[derive(Clone, Debug, Default)]
pub struct RemovalFlags { pub flagged: Vec<u64> }
pub fn edit_flag_for_removal(flags: &mut RemovalFlags, strip: u64) {
    if !flags.flagged.contains(&strip) { flags.flagged.push(strip); }
}
pub fn edit_remove_flagged_strips(seqbase: &mut SeqBase, flags: &mut RemovalFlags) {
    seqbase.retain(|s| !flags.flagged.contains(&s.id));
    flags.flagged.clear();
}
/// A strip is effectively muted if it or any effect input chain is muted;
/// here: propagate mute from inputs to effects, return muted ids.
pub fn edit_update_muting(seqbase: &mut SeqBase) -> Vec<u64> {
    let muted: Vec<u64> = seqbase.iter().filter(|s| s.muted).map(|s| s.id).collect();
    for s in seqbase.iter_mut() {
        if s.is_effect() && [s.input1, s.input2].iter().flatten().any(|i| muted.contains(i)) {
            s.muted = true;
        }
    }
    seqbase.iter().filter(|s| s.muted).map(|s| s.id).collect()
}
pub fn edit_frame_splits_strip(strip: &Strip, timeline_frame: i32) -> bool {
    let f = timeline_frame as f32;
    f > strip.content_start() && f < strip.content_end()
}
pub fn edit_split_strips_get(seqbase: &SeqBase, frame: i32, channel: Option<i32>,
                             only_selected: bool) -> Vec<u64> {
    seqbase.iter()
        .filter(|s| edit_frame_splits_strip(s, frame))
        .filter(|s| channel.map_or(true, |c| s.channel == c))
        .filter(|s| !only_selected || s.selected)
        .map(|s| s.id).collect()
}
/// Split at frame; soft keeps offsets (content continues), hard trims the
/// right part's start offset so its content begins at the cut. Returns new id.
pub fn edit_strip_split(seqbase: &mut SeqBase, strip_id: u64, timeline_frame: i32,
                        method: SplitMethod) -> Result<u64, &'static str> {
    let i = seqbase.iter().position(|s| s.id == strip_id).ok_or("strip not found")?;
    if !edit_frame_splits_strip(&seqbase[i], timeline_frame) {
        return Err("frame does not split strip");
    }
    let f = timeline_frame as f32;
    let mut right = seqbase[i].clone();
    right.id = seqbase.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    let left_len = f - seqbase[i].start;
    right.length = seqbase[i].end() - f;
    right.start = f;
    if method == SplitMethod::Hard {
        right.start_offset += left_len - seqbase[i].start_offset;
    } else {
        right.start_offset += left_len;
    }
    seqbase[i].length = left_len;
    let id = right.id;
    seqbase.push(right);
    Ok(id)
}
pub fn edit_strips_split(seqbase: &mut SeqBase, strips: &[u64], timeline_frame: i32,
                         method: SplitMethod) -> Vec<u64> {
    strips.iter().filter_map(|&id| edit_strip_split(seqbase, id, timeline_frame, method).ok())
        .collect()
}
/// Shift strips right of each gap leftwards, per channel.
pub fn edit_remove_gaps(seqbase: &mut SeqBase, initial_frame: i32, remove_all_gaps: bool) -> bool {
    let mut changed = false;
    let mut channels: Vec<i32> = seqbase.iter().map(|s| s.channel).collect();
    channels.sort(); channels.dedup();
    for ch in channels {
        let mut order: Vec<usize> = seqbase.iter().enumerate()
            .filter(|(_, s)| s.channel == ch).map(|(i, _)| i).collect();
        order.sort_by(|&a, &b| seqbase[a].start.partial_cmp(&seqbase[b].start).unwrap());
        let mut cursor = initial_frame as f32;
        for idx in order {
            if seqbase[idx].start > cursor {
                if !remove_all_gaps && changed { break; }
                seqbase[idx].start = cursor;
                changed = true;
                if !remove_all_gaps { break; }
            }
            cursor = cursor.max(seqbase[idx].end());
        }
        if changed && !remove_all_gaps { break; }
    }
    changed
}
pub fn edit_strip_name_set(seqbase: &mut SeqBase, strip: u64, new_name: &str) {
    if let Some(s) = seqbase.iter_mut().find(|s| s.id == strip) {
        s.name = new_name.to_string();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_and_gaps() {
        let mut base = vec![Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 1, 100.0),
                            Strip::new(2, "b", STRIP_TYPE_MOVIE, 150.0, 1, 10.0)];
        let right = edit_strip_split(&mut base, 1, 40, SplitMethod::Soft).unwrap();
        assert_eq!(base.iter().find(|s| s.id == right).unwrap().start_offset, 40.0);
        assert!(edit_remove_gaps(&mut base, 0, true));
        assert_eq!(base.iter().find(|s| s.id == 2).unwrap().start, 100.0);
    }
}
