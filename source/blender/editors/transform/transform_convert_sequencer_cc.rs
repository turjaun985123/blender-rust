//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_sequencer.cc`.
//! Write-only; local stand-ins replace DNA sequencer types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_sequencer.cc";
pub const ORIGINAL_LINES: u32 = 962;
pub const STATUS: &str =
    "written-partial: ripple/overlap resolution, edge pan and animdata offset are stand-ins";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_2D_EDIT: u32 = 1 << 8;
    pub const T_NO_CONSTRAINT: u32 = 1 << 9; pub const T_NO_CURSOR_WRAP: u32 = 1 << 10; }
pub const TD_SELECTED: u32 = 1 << 0;
pub mod seq_flag { pub const SEQ_SELECT: u32 = 1 << 0;
    pub const SEQ_LEFTSEL: u32 = 1 << 1; pub const SEQ_RIGHTSEL: u32 = 1 << 2; }
pub const MAX_CHANNELS: i32 = 128;
#[derive(Clone, Debug)]
pub struct Strip { pub name: String, pub channel: i32,
    /// Content start/end (before handles) and displayed handle positions.
    pub start: i32, pub content_end: i32, pub left_handle: i32, pub right_handle: i32,
    pub flag: u32, pub locked: bool, pub is_effect: bool, pub inputs: Vec<usize>,
    pub overlap: bool, pub clamped_lh: bool, pub clamped_rh: bool,
    pub single_image: bool, pub can_translate: bool }
impl Strip { pub fn new(name: &str, channel: i32, start: i32, end: i32) -> Self {
    Self { name: name.to_string(), channel, start, content_end: end,
           left_handle: start, right_handle: end, flag:0, locked:false,
           is_effect:false, inputs: Vec::new(), overlap:false,
           clamped_lh:false, clamped_rh:false, single_image:false,
           can_translate:true } }
    pub fn selected(&self) -> bool { self.flag & seq_flag::SEQ_SELECT != 0 }
    pub fn length(&self) -> i32 { self.right_handle - self.left_handle } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqInputSide { Left, Right }
pub fn effect_input_get(strip: &Strip, side: SeqInputSide) -> Option<usize> {
    match side { SeqInputSide::Left => strip.inputs.first().copied(),
                 SeqInputSide::Right => strip.inputs.get(1).copied() } }
pub fn effect_base_input_get(strips: &[Strip], strip: &Strip, side: SeqInputSide)
    -> Option<usize> {
    let mut current = effect_input_get(strip, side)?;
    loop {
        let s = strips.get(current)?;
        if !s.is_effect { return Some(current); }
        current = effect_input_get(s, side)?;
    }
}
/// Time-extend handle flag: which handle the extend reaches, based on
/// which side of the strip the cursor frame falls.
pub fn transform_convert_sequencer_time_extend_flag(strip: &Strip, cursor_frame: i32)
    -> u32 {
    if cursor_frame <= strip.left_handle { seq_flag::SEQ_LEFTSEL }
    else if cursor_frame >= strip.right_handle { seq_flag::SEQ_RIGHTSEL }
    else { 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Translation, TimeExtend, TimeTranslate, SeqSlide, Other }
/// Per-strip transform info: entry count and effective selection flag.
pub fn seq_trans_info(mode: TransMode, strip: &Strip, cursor_frame: i32)
    -> (usize, u32) {
    if mode == TransMode::TimeExtend {
        let extend = transform_convert_sequencer_time_extend_flag(strip, cursor_frame);
        if !strip.selected() || strip.locked || extend == 0 { return (0, 0); }
        let mut flag = (strip.flag | seq_flag::SEQ_SELECT)
            & !(seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL);
        flag |= extend;
        return (1, flag);
    }
    if !strip.selected() || strip.locked { return (0, 0); }
    let both = strip.flag & (seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL)
        == (seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL);
    (if both { 2 } else { 1 }, strip.flag)
}
pub fn seq_trans_count(mode: TransMode, strips: &[Strip], cursor_frame: i32) -> usize {
    strips.iter().map(|s| seq_trans_info(mode, s, cursor_frame).0).sum() }
#[derive(Clone, Debug)]
pub struct TransDataSeq { pub strip_index: usize, pub flag: u32,
    pub start_offset: i32, pub sel_flag: u32 }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub custom: TransDataSeq }
#[derive(Clone, Debug, Default)]
pub struct ClampData { pub min_offset: [f32;2], pub max_offset: [f32;2],
    pub can_clamp: bool }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>, pub clamp: ClampData,
    pub time_dependent_strips: Vec<usize> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState,
    pub cursor_frame: i32, pub soft_clamp: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::Translation, state:TransState::Running, cursor_frame:0,
    soft_clamp:false } } }
fn seq_to_trans_data(strip_index: usize, strip: &Strip, flag: u32,
                     handle_side: Option<SeqInputSide>) -> TransData2D {
    let frame = match handle_side { Some(SeqInputSide::Left) => strip.left_handle,
        Some(SeqInputSide::Right) => strip.right_handle, None => strip.start };
    let loc = [frame as f32, strip.channel as f32, 0.0];
    TransData2D { loc, iloc: loc, center: loc, flag: TD_SELECTED,
        custom: TransDataSeq { strip_index, flag,
            start_offset: strip.left_handle - strip.start,
            sel_flag: flag & (seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL) } }
}
/// Clamp offsets so strips stay in channel range and (for handles) do
/// not cross content bounds.
pub fn create_trans_seq_clamp_data(strips: &[Strip], selected: &[usize]) -> ClampData {
    let mut clamp = ClampData { min_offset: [i32::MIN as f32, 0.0],
        max_offset: [i32::MAX as f32, 0.0], can_clamp: true };
    for &i in selected {
        let Some(s) = strips.get(i) else { continue };
        if s.locked || s.single_image { clamp.can_clamp = false; }
        clamp.min_offset[1] = clamp.min_offset[1].max(-(s.channel as f32) + 1.0);
        clamp.max_offset[1] = clamp.max_offset[1]
            .min((MAX_CHANNELS - s.channel) as f32);
    }
    clamp
}
pub fn transform_convert_sequencer_clamp(clamp: &ClampData, val: &mut [f32;2]) -> bool {
    if !clamp.can_clamp { return false; }
    let orig = *val;
    val[0] = val[0].clamp(clamp.min_offset[0], clamp.max_offset[0]);
    val[1] = val[1].clamp(clamp.min_offset[1], clamp.max_offset[1]);
    *val != orig
}
/// Strips whose animation must offset with the transform: effect chains
/// of selected strips.
pub fn query_time_dependent_strips(strips: &[Strip]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for (i, s) in strips.iter().enumerate() {
        if s.is_effect && s.inputs.iter().any(|&inp|
            strips.get(inp).map(|x| x.selected()).unwrap_or(false)) {
            out.push(i); } }
    out
}
pub fn query_selected_strips_no_handles(strips: &[Strip]) -> Vec<usize> {
    strips.iter().enumerate()
        .filter(|(_,s)| s.selected()
            && s.flag & (seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL) == 0)
        .map(|(i,_)| i).collect()
}
pub fn create_trans_seq_data(t: &TransInfo, strips: &[Strip]) -> TransDataContainer {
    let mut tc = TransDataContainer::default();
    let mut selected = Vec::new();
    for (i, strip) in strips.iter().enumerate() {
        let (count, flag) = seq_trans_info(t.mode, strip, t.cursor_frame);
        if count == 0 { continue; }
        selected.push(i);
        let left = flag & seq_flag::SEQ_LEFTSEL != 0;
        let right = flag & seq_flag::SEQ_RIGHTSEL != 0;
        if left && right {
            tc.data.push(seq_to_trans_data(i, strip, flag, Some(SeqInputSide::Left)));
            tc.data.push(seq_to_trans_data(i, strip, flag, Some(SeqInputSide::Right)));
        } else if left {
            tc.data.push(seq_to_trans_data(i, strip, flag, Some(SeqInputSide::Left)));
        } else if right {
            tc.data.push(seq_to_trans_data(i, strip, flag, Some(SeqInputSide::Right)));
        } else {
            tc.data.push(seq_to_trans_data(i, strip, flag, None));
        }
    }
    tc.clamp = create_trans_seq_clamp_data(strips, &selected);
    tc.time_dependent_strips = query_time_dependent_strips(strips);
    tc
}
pub fn seq_transform_check_overlap(strips: &[Strip], transformed: &[usize]) -> bool {
    transformed.iter().any(|&i| strips.iter().enumerate().any(|(j, o)|
        j != i && o.channel == strips[i].channel
        && o.left_handle < strips[i].right_handle
        && strips[i].left_handle < o.right_handle))
}
/// Flush: apply clamped integer offset; whole-strip moves translate and
/// change channel, handle moves trim. Returns max offset for animdata.
pub fn flush_trans_seq(t: &TransInfo, tc: &TransDataContainer, strips: &mut [Strip],
                       offset: [f32;2]) -> i32 {
    let mut clamped = offset;
    if t.soft_clamp { transform_convert_sequencer_clamp(&tc.clamp, &mut clamped); }
    let mut max_offset = 0i32;
    // Right handles first when moving right, avoiding left-handle clamp.
    let mut order: Vec<usize> = (0..tc.data.len()).collect();
    if clamped[0] > 0.0 {
        order.sort_by_key(|&i| if tc.data[i].custom.sel_flag
            & seq_flag::SEQ_RIGHTSEL != 0 { 0 } else { 1 }); }
    for i in order {
        let td = &tc.data[i];
        let new_frame = (td.iloc[0] + clamped[0]).round() as i32;
        let new_channel = (td.iloc[1] + clamped[1]).round() as i32;
        let Some(strip) = strips.get_mut(td.custom.strip_index) else { continue };
        let left = td.custom.sel_flag & seq_flag::SEQ_LEFTSEL != 0;
        let right = td.custom.sel_flag & seq_flag::SEQ_RIGHTSEL != 0;
        if !left && !right {
            if strip.can_translate && !strip.single_image {
                let delta = new_frame - td.custom.start_offset - strip.start;
                strip.start += delta; strip.content_end += delta;
                strip.left_handle += delta; strip.right_handle += delta;
                if delta.abs() > max_offset.abs() { max_offset = delta; }
            }
            strip.channel = new_channel.clamp(1, MAX_CHANNELS);
        } else {
            if left {
                let old = strip.left_handle;
                strip.left_handle = new_frame.min(strip.right_handle);
                strip.clamped_lh = clamped[0] > offset[0]
                    && strip.left_handle == strip.start;
                let d = strip.left_handle - old;
                if d.abs() > max_offset.abs() { max_offset = d; }
            }
            if right {
                let old = strip.right_handle;
                strip.right_handle = new_frame.max(strip.left_handle);
                strip.clamped_rh = clamped[0] < offset[0]
                    && strip.right_handle == strip.content_end;
                let d = strip.right_handle - old;
                if d.abs() > max_offset.abs() { max_offset = d; }
            }
        }
    }
    let transformed: Vec<usize> = tc.data.iter().map(|d| d.custom.strip_index).collect();
    for i in 0..strips.len() {
        if transformed.contains(&i) {
            strips[i].overlap = seq_transform_check_overlap(strips, &[i]); } }
    max_offset
}
pub fn recalc_data_sequencer(tc: &TransDataContainer, strips: &mut [Strip]) -> Vec<usize> {
    let mut invalidated: Vec<usize> = Vec::new();
    for td in &tc.data {
        if !invalidated.contains(&td.custom.strip_index) {
            invalidated.push(td.custom.strip_index); } }
    let _ = strips;
    invalidated
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapMode { Shuffle, Overwrite, Expand }
/// Handle overlap after transform according to mode (stand-in resolution:
/// shuffle pushes overlapping untransformed strips right).
pub fn seq_transform_handle_overlap(strips: &mut [Strip], transformed: &[usize],
                                    mode: OverlapMode) {
    if mode != OverlapMode::Shuffle { return; }
    for &i in transformed {
        let (ch, lh, rh) = (strips[i].channel, strips[i].left_handle,
                            strips[i].right_handle);
        for j in 0..strips.len() {
            if j == i || transformed.contains(&j) { continue; }
            if strips[j].channel == ch && strips[j].left_handle < rh
                && lh < strips[j].right_handle {
                let delta = rh - strips[j].left_handle;
                strips[j].start += delta; strips[j].content_end += delta;
                strips[j].left_handle += delta; strips[j].right_handle += delta;
            }
        }
    }
}
pub fn special_aftertrans_update_sequencer(canceled: bool) -> bool { !canceled }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_SEQUENCER: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransSeqData", recalc_data: "recalcData_sequencer",
    special_aftertrans_update: Some("special_aftertrans_update__sequencer") };
#[cfg(test)]
mod tests { use super::*;
    fn strips() -> Vec<Strip> { let mut a = Strip::new("a", 1, 0, 50);
        a.flag = seq_flag::SEQ_SELECT;
        let mut b = Strip::new("b", 1, 60, 100);
        b.flag = seq_flag::SEQ_SELECT | seq_flag::SEQ_LEFTSEL;
        let c = Strip::new("c", 2, 0, 40);
        vec![a,b,c] }
    #[test] fn counts_and_entries() {
        let st = strips();
        assert_eq!(seq_trans_count(TransMode::Translation, &st, 0), 2);
        let tc = create_trans_seq_data(&TransInfo::default(), &st);
        assert_eq!(tc.data.len(), 2);
        assert_eq!(tc.data[1].iloc[0], 60.0); }
    #[test] fn flush_translate_and_trim() {
        let mut st = strips();
        let t = TransInfo::default();
        let tc = create_trans_seq_data(&t, &st);
        let max = flush_trans_seq(&t, &tc, &mut st, [10.0, 1.0]);
        assert_eq!(st[0].start, 10); assert_eq!(st[0].channel, 2);
        assert_eq!(st[1].left_handle, 70);
        assert_eq!(max.abs(), 10); }
    #[test] fn both_handles_two_entries() {
        let mut st = strips();
        st[0].flag |= seq_flag::SEQ_LEFTSEL | seq_flag::SEQ_RIGHTSEL;
        let tc = create_trans_seq_data(&TransInfo::default(), &st);
        assert_eq!(tc.data.len(), 3); }
    #[test] fn time_extend_flag() {
        let st = strips();
        assert_eq!(transform_convert_sequencer_time_extend_flag(&st[0], -5),
                   seq_flag::SEQ_LEFTSEL);
        assert_eq!(transform_convert_sequencer_time_extend_flag(&st[0], 25), 0);
        assert_eq!(transform_convert_sequencer_time_extend_flag(&st[0], 60),
                   seq_flag::SEQ_RIGHTSEL); }
    #[test] fn locked_skipped_and_overlap_shuffle() {
        let mut st = strips(); st[0].locked = true;
        assert_eq!(seq_trans_count(TransMode::Translation, &st, 0), 1);
        let mut st = strips();
        seq_transform_handle_overlap(&mut st, &[0], OverlapMode::Shuffle);
        assert_eq!(st[1].left_handle, 60);
        st[0].right_handle = 70;
        seq_transform_handle_overlap(&mut st, &[0], OverlapMode::Shuffle);
        assert_eq!(st[1].left_handle, 70); }
}
