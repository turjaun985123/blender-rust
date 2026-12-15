//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_sequencer_retiming.cc`.
//! Write-only; local stand-ins replace DNA sequencer types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_sequencer_retiming.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str =
    "written-partial: overlap handling and cache invalidation are stand-in effects";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_2D_EDIT: u32 = 1 << 8;
    pub const T_NO_CONSTRAINT: u32 = 1 << 9; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const SEQ_KEY_SELECTED: u32 = 1 << 0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetimingKeyKind { Normal, TransitionStart, TransitionEnd }
impl RetimingKeyKind { pub fn is_transition(self) -> bool {
    matches!(self, RetimingKeyKind::TransitionStart | RetimingKeyKind::TransitionEnd) } }
#[derive(Clone, Debug)]
pub struct SeqRetimingKey { pub timeline_frame: f32, pub kind: RetimingKeyKind,
    pub selected: bool, pub transition_group: Option<usize> }
impl SeqRetimingKey { pub fn new(frame: f32) -> Self { Self { timeline_frame: frame,
    kind: RetimingKeyKind::Normal, selected:false, transition_group: None } } }
#[derive(Clone, Debug)]
pub struct Strip { pub name: String, pub channel: i32, pub start: i32, pub end: i32,
    pub keys: Vec<SeqRetimingKey>, pub show_keys: bool, pub locked: bool,
    pub overlap_flag: bool, pub is_effect: bool, pub inputs: Vec<usize> }
impl Strip { pub fn new(name: &str, channel: i32, start: i32, end: i32) -> Self {
    Self { name: name.to_string(), channel, start, end, keys: Vec::new(),
           show_keys:true, locked:false, overlap_flag:false, is_effect:false,
           inputs: Vec::new() } } }
#[derive(Clone, Debug)]
pub struct TransDataSeq { pub strip_index: usize, pub key_index: usize,
    pub orig_timeline_frame: f32 }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub custom: TransDataSeq }
#[derive(Clone, Debug, Default)]
pub struct ClampData { pub min_frame: f32, pub max_frame: f32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>, pub clamp: ClampData }
/// Whole transition selected when every key of its group is selected.
pub fn selection_has_whole_transition(strip: &Strip, key: &SeqRetimingKey) -> bool {
    match key.transition_group { None => true,
        Some(g) => strip.keys.iter()
            .filter(|k| k.transition_group == Some(g)).all(|k| k.selected) }
}
pub fn transition_start_index(strip: &Strip, key_index: usize) -> Option<usize> {
    let group = strip.keys.get(key_index)?.transition_group?;
    strip.keys.iter().position(|k| k.transition_group == Some(group)
        && k.kind == RetimingKeyKind::TransitionStart)
}
/// Clamp range from neighbouring unselected keys: selected keys may not
/// cross the nearest unselected key on either side; partial transitions
/// clamp against the transition start.
pub fn create_trans_seq_clamp_data(strips: &[Strip], selected: &[(usize,usize)])
    -> ClampData {
    let mut clamp = ClampData { min_frame: i32::MIN as f32, max_frame: i32::MAX as f32 };
    for &(si, ki) in selected {
        let Some(strip) = strips.get(si) else { continue };
        let Some(key) = strip.keys.get(ki) else { continue };
        if key.kind.is_transition() && !selection_has_whole_transition(strip, key) {
            if let Some(start) = transition_start_index(strip, ki) {
                let f = strip.keys[start].timeline_frame;
                clamp.min_frame = clamp.min_frame.max(f);
                clamp.max_frame = clamp.max_frame.min(f);
            }
            continue;
        }
        for (j, other) in strip.keys.iter().enumerate() {
            if other.selected { continue; }
            if j < ki { clamp.min_frame = clamp.min_frame.max(other.timeline_frame); }
            if j > ki { clamp.max_frame = clamp.max_frame.min(other.timeline_frame); }
        }
        if ki + 1 >= strip.keys.len() {
            clamp.max_frame = clamp.max_frame.min(strip.end as f32); }
        if ki == 0 { clamp.min_frame = clamp.min_frame.max(strip.start as f32); }
    }
    clamp
}
pub fn seq_to_trans_data(strip_index: usize, strip: &Strip, key_index: usize)
    -> TransData2D {
    let key = &strip.keys[key_index];
    let loc = [key.timeline_frame, strip.channel as f32, 0.0];
    TransData2D { loc, iloc: loc, center: loc, flag: TD_SELECTED,
        custom: TransDataSeq { strip_index, key_index,
            orig_timeline_frame: key.timeline_frame } }
}
/// Create entries for selected retiming keys on unlocked strips.
pub fn create_trans_seq_retiming_data(strips: &[Strip]) -> TransDataContainer {
    let mut selected = Vec::new();
    let mut data = Vec::new();
    for (si, strip) in strips.iter().enumerate() {
        if strip.locked { continue; }
        for (ki, key) in strip.keys.iter().enumerate() {
            if key.selected {
                selected.push((si, ki));
                data.push(seq_to_trans_data(si, strip, ki));
            }
        }
    }
    let clamp = create_trans_seq_clamp_data(strips, &selected);
    TransDataContainer { data, clamp }
}
pub fn clamp_frame(clamp: &ClampData, frame: f32) -> f32 {
    frame.clamp(clamp.min_frame, clamp.max_frame) }
/// Recalc: write key frames (transition keys rounded to whole frames when
/// the transition is only partly selected), invalidate caches, flag
/// overlaps with other strips on the same channel.
pub fn recalc_data_sequencer_retiming(tc: &TransDataContainer, strips: &mut [Strip],
                                      edited_frames: &[f32]) -> Vec<usize> {
    let mut invalidated = Vec::new();
    for (i, td) in tc.data.iter().enumerate() {
        let Some(frame) = edited_frames.get(i).copied() else { continue };
        let frame = clamp_frame(&tc.clamp, frame);
        let Some(strip) = strips.get_mut(td.custom.strip_index) else { continue };
        if !strip.show_keys { continue; }
        let Some(key) = strip.keys.get(td.custom.key_index).cloned() else { continue };
        let new_frame = if key.kind.is_transition()
            && !selection_has_whole_transition(strip, &key) {
            frame.round() } else { frame };
        strip.keys[td.custom.key_index].timeline_frame = new_frame;
        if !invalidated.contains(&td.custom.strip_index) {
            invalidated.push(td.custom.strip_index); }
    }
    // Overlap flags for transformed strips and their effect dependents.
    let transformed: Vec<usize> = tc.data.iter().map(|d| d.custom.strip_index).collect();
    for i in 0..strips.len() {
        if !transformed.contains(&i) { continue; }
        let (ch, s, e) = (strips[i].channel, strips[i].start, strips[i].end);
        let overlaps = strips.iter().enumerate().any(|(j, o)|
            j != i && o.channel == ch && o.start < e && s < o.end);
        strips[i].overlap_flag = overlaps;
    }
    invalidated
}
/// Free step: handle overlap for dependent effect strips that cannot be
/// translated themselves; returns strips needing overlap handling.
pub fn free_seq_data(tc: &TransDataContainer, strips: &[Strip]) -> Vec<usize> {
    let transformed: Vec<usize> = tc.data.iter().map(|d| d.custom.strip_index).collect();
    strips.iter().enumerate()
        .filter(|(i, s)| s.is_effect && !transformed.contains(i)
            && s.inputs.iter().any(|inp| transformed.contains(inp)))
        .map(|(i, _)| i).collect()
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_SEQUENCER_RETIMING: TransConvertTypeInfo =
    TransConvertTypeInfo { flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
        create_trans_data: "createTransSeqRetimingData",
        recalc_data: "recalcData_sequencer_retiming", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn strips() -> Vec<Strip> { let mut s = Strip::new("a", 1, 0, 100);
        s.keys = vec![SeqRetimingKey::new(0.0),
            { let mut k = SeqRetimingKey::new(50.0); k.selected = true; k },
            SeqRetimingKey::new(100.0)];
        let mut locked = Strip::new("b", 2, 0, 50); locked.locked = true;
        locked.keys = vec![{ let mut k = SeqRetimingKey::new(10.0);
                             k.selected = true; k }];
        vec![s, locked] }
    #[test] fn selected_keys_unlocked_only() {
        let tc = create_trans_seq_retiming_data(&strips());
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].iloc[0], 50.0);
        assert_eq!(tc.clamp.min_frame, 0.0);
        assert_eq!(tc.clamp.max_frame, 100.0); }
    #[test] fn recalc_clamps_and_writes() {
        let mut st = strips();
        let tc = create_trans_seq_retiming_data(&st);
        let inv = recalc_data_sequencer_retiming(&tc, &mut st, &[150.0]);
        assert_eq!(st[0].keys[1].timeline_frame, 100.0);
        assert_eq!(inv, vec![0]); }
    #[test] fn partial_transition_rounds() {
        let mut st = strips();
        st[0].keys[1].kind = RetimingKeyKind::TransitionEnd;
        st[0].keys[1].transition_group = Some(0);
        st[0].keys[0].kind = RetimingKeyKind::TransitionStart;
        st[0].keys[0].transition_group = Some(0);
        let tc = create_trans_seq_retiming_data(&st);
        // Clamp pins to transition start frame.
        assert_eq!(tc.clamp.min_frame, 0.0);
        recalc_data_sequencer_retiming(&tc, &mut st, &[0.4]);
        assert_eq!(st[0].keys[1].timeline_frame, 0.0); }
    #[test] fn overlap_flag_set() {
        let mut st = strips();
        st.push(Strip::new("c", 1, 50, 150));
        let tc = create_trans_seq_retiming_data(&st);
        recalc_data_sequencer_retiming(&tc, &mut st, &[60.0]);
        assert!(st[0].overlap_flag); }
}
