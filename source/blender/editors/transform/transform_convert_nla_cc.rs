//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_nla.cc`.
//! Write-only; local stand-ins replace DNA NLA/RNA types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_nla.cc";
pub const ORIGINAL_LINES: u32 = 1002;
pub const STATUS: &str =
    "written-partial: RNA writes, temporary-track management and autokey are stand-ins";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_2D_EDIT: u32 = 1 << 8; }
pub const TD_SELECTED: u32 = 1 << 0;
pub mod strip_flag { pub const NLASTRIP_FLAG_SELECT: u32 = 1 << 0;
    pub const NLASTRIP_FLAG_INVALID_LOCATION: u32 = 1 << 1; }
pub mod track_flag { pub const NLATRACK_PROTECTED: u32 = 1 << 0;
    pub const NLATRACK_TEMPORARILY_ADDED: u32 = 1 << 1; }
pub const NLATRACK_STEP: f32 = 1.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripType { Clip, Transition, Meta, Sound }
#[derive(Clone, Debug)]
pub struct NlaStrip { pub name: String, pub start: f32, pub end: f32,
    pub scale: f32, pub flag: u32, pub strip_type: StripType, pub owner_id: usize }
impl NlaStrip { pub fn new(name: &str, start: f32, end: f32) -> Self { Self {
    name: name.to_string(), start, end, scale:1.0, flag:0,
    strip_type: StripType::Clip, owner_id:0 } }
    pub fn selected(&self) -> bool { self.flag & strip_flag::NLASTRIP_FLAG_SELECT != 0 }
    pub fn invalid(&self) -> bool {
        self.flag & strip_flag::NLASTRIP_FLAG_INVALID_LOCATION != 0 } }
#[derive(Clone, Debug, Default)]
pub struct NlaTrack { pub strips: Vec<NlaStrip>, pub flag: u32 }
impl NlaTrack { pub fn protected(&self) -> bool {
    self.flag & track_flag::NLATRACK_PROTECTED != 0 } }
/// Handle encoding: -1 start, 1 end, 2 both ends, 0 dummy.
pub mod handle { pub const DUMMY: i32 = 0; pub const START: i32 = -1;
    pub const END: i32 = 1; pub const BOTH: i32 = 2; }
#[derive(Clone, Debug)]
pub struct TransDataNla { pub track_index: usize, pub signed_track_index: i32,
    pub strip_index: usize, pub h1: [f32;3], pub h2: [f32;3],
    pub orig_start: f32, pub orig_end: f32, pub orig_scale: f32,
    pub handle: i32, pub owner_id: usize }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub custom: TransDataNla }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Translation, TimeScale, TimeExtend, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::Translation, state:TransState::Running } } }
pub fn is_overlap(left_a: f32, right_a: f32, left_b: f32, right_b: f32) -> bool {
    left_a < right_b && left_b < right_a }
pub fn nlastrip_is_overlap(a: &NlaStrip, offset_a: f32,
                           b: &NlaStrip, offset_b: f32) -> bool {
    is_overlap(a.start+offset_a, a.end+offset_a, b.start+offset_b, b.end+offset_b) }
/// Sided time-shuffle offset: repeatedly push transformed strips past
/// overlapping non-transformed strips on their track until clear.
/// Transitions and invalid strips never block.
pub fn transdata_get_time_shuffle_offset_side(tracks: &[NlaTrack],
    transformed: &[(usize,usize)], shuffle_left: bool) -> f32 {
    let mut total = 0.0f32;
    loop {
        let mut offset = 0.0f32;
        for &(ti, si) in transformed {
            let Some(track) = tracks.get(ti) else { continue };
            let Some(xformed) = track.strips.get(si) else { continue };
            for (j, other) in track.strips.iter().enumerate() {
                if transformed.contains(&(ti,j)) || other.invalid()
                    || other.strip_type == StripType::Transition { continue; }
                if !nlastrip_is_overlap(other, 0.0, xformed, total) { continue; }
                offset = if shuffle_left {
                    offset.min(other.start - (xformed.end + total))
                } else {
                    offset.max(other.end - (xformed.start + total)) };
            }
        }
        total += offset;
        if offset.abs() <= 1e-4 { break; }
    }
    total
}
/// Minimal-magnitude shuffle offset in either direction.
pub fn transdata_get_time_shuffle_offset(tracks: &[NlaTrack],
    transformed: &[(usize,usize)]) -> f32 {
    let left = transdata_get_time_shuffle_offset_side(tracks, transformed, true);
    let right = transdata_get_time_shuffle_offset_side(tracks, transformed, false);
    debug_assert!(left <= 0.0 && right >= 0.0);
    if -left < right { left } else { right }
}
/// Track shuffle: can all transformed strips move `direction` tracks
/// (sign = up/down) without landing on a protected track or overlapping?
/// Returns total track offset, growing until valid or giving up.
pub fn transdata_get_track_shuffle_offset_side(tracks: &[NlaTrack],
    transformed: &[(usize,usize)], direction: i32) -> Option<i32> {
    if direction == 0 { return Some(0); }
    for magnitude in 1..=(tracks.len() as i32 + 1) {
        let offset = direction.signum() * magnitude;
        let mut valid = true;
        for &(ti, si) in transformed {
            let target = ti as i32 + offset;
            if target < 0 { valid = false; break; }
            if let Some(track) = tracks.get(target as usize) {
                if track.protected() { valid = false; break; }
                let strip = &tracks[ti].strips[si];
                let blocked = track.strips.iter().enumerate().any(|(j, o)|
                    !transformed.contains(&(target as usize, j)) && !o.invalid()
                    && o.strip_type != StripType::Transition
                    && nlastrip_is_overlap(strip, 0.0, o, 0.0));
                if blocked { valid = false; break; }
            }
            // Beyond existing tracks is fine: temporary tracks are added.
        }
        if valid { return Some(offset); }
    }
    None
}
pub fn transdata_get_track_shuffle_offset(tracks: &[NlaTrack],
    transformed: &[(usize,usize)], direction: i32) -> Option<i32> {
    transdata_get_track_shuffle_offset_side(tracks, transformed, direction)
        .or_else(|| transdata_get_track_shuffle_offset_side(tracks, transformed, -direction))
}
/// Remove temporary tracks that ended up empty.
pub fn nlatrack_truncate_temporary_tracks(tracks: &mut Vec<NlaTrack>) {
    tracks.retain(|t| t.flag & track_flag::NLATRACK_TEMPORARILY_ADDED == 0
                       || !t.strips.is_empty());
}
pub fn apply_transform_nla_translation(strip: &mut NlaStrip, td: &TransDataNla) {
    // Set end first when moving right so start is never clamped by end.
    if td.h1[0] > strip.start { strip.end = td.h2[0]; strip.start = td.h1[0]; }
    else { strip.start = td.h1[0]; strip.end = td.h2[0]; }
}
pub fn apply_transform_nla_time_scale(strip: &mut NlaStrip, value: f32) {
    strip.scale = value; }
/// Keep strips ordered by start for stack evaluation while dragging.
pub fn nlastrip_overlap_reorder(track: &mut NlaTrack) {
    track.strips.sort_by(|a,b| a.start.partial_cmp(&b.start)
        .unwrap_or(std::cmp::Ordering::Equal));
}
/// Flag overlap with adjacent unselected strips only (list is ordered).
pub fn nlastrip_flag_overlaps(track: &mut NlaTrack, strip_index: usize) {
    let mut invalid = false;
    if let Some(strip) = track.strips.get(strip_index).cloned() {
        for adj in [strip_index.checked_sub(1), Some(strip_index+1)] {
            if let Some(adj) = adj.and_then(|i| track.strips.get(i)) {
                if !adj.selected() && nlastrip_is_overlap(&strip, 0.0, adj, 0.0) {
                    invalid = true; } } }
    }
    if let Some(strip) = track.strips.get_mut(strip_index) {
        if invalid { strip.flag |= strip_flag::NLASTRIP_FLAG_INVALID_LOCATION; }
        else { strip.flag &= !strip_flag::NLASTRIP_FLAG_INVALID_LOCATION; } }
}
/// Fix an overlapping strip by shuffling it in time to the nearest gap.
pub fn nlastrip_fix_overlapping(tracks: &mut [NlaTrack], track_index: usize,
                                strip_index: usize) -> f32 {
    let offset = transdata_get_time_shuffle_offset(tracks, &[(track_index, strip_index)]);
    if let Some(strip) = tracks.get_mut(track_index)
        .and_then(|t| t.strips.get_mut(strip_index)) {
        strip.start += offset; strip.end += offset;
        strip.flag &= !strip_flag::NLASTRIP_FLAG_INVALID_LOCATION;
    }
    offset
}
/// Create entries for selected strips on unprotected tracks.
pub fn create_trans_nla_data(t: &TransInfo, tracks: &[NlaTrack]) -> TransDataContainer {
    let mut tc = TransDataContainer::default();
    for (ti, track) in tracks.iter().enumerate() {
        if track.protected() { continue; }
        for (si, strip) in track.strips.iter().enumerate() {
            if !strip.selected() { continue; }
            let handle = match t.mode {
                TransMode::TimeExtend => handle::END,
                _ => handle::BOTH };
            let center = [(strip.start+strip.end)*0.5, ti as f32 * NLATRACK_STEP, 0.0];
            tc.data.push(TransData2D { loc: center, iloc: center, center,
                flag: TD_SELECTED,
                custom: TransDataNla { track_index: ti,
                    signed_track_index: ti as i32, strip_index: si,
                    h1: [strip.start, ti as f32, 0.0],
                    h2: [strip.end, ti as f32, 0.0],
                    orig_start: strip.start, orig_end: strip.end,
                    orig_scale: strip.scale, handle, owner_id: strip.owner_id } });
        }
    }
    tc
}
/// Recalc: translation moves both handles (or one for extend), time-scale
/// sets strip scale, then reorder and flag overlaps. Cancel restores.
pub fn recalc_data_nla(t: &TransInfo, tc: &TransDataContainer, tracks: &mut [NlaTrack],
                       delta: [f32;2], scale_factor: f32) {
    for td in &tc.data {
        let (ti, si) = (td.custom.track_index, td.custom.strip_index);
        let Some(strip) = tracks.get_mut(ti).and_then(|tr| tr.strips.get_mut(si))
            else { continue };
        if t.state == TransState::Cancel {
            strip.start = td.custom.orig_start;
            strip.end = td.custom.orig_end;
            strip.scale = td.custom.orig_scale;
            continue;
        }
        match t.mode {
            TransMode::TimeScale => {
                let v = td.custom.orig_scale * scale_factor;
                apply_transform_nla_time_scale(strip, v);
                strip.end = strip.start
                    + (td.custom.orig_end - td.custom.orig_start) * scale_factor;
            }
            TransMode::TimeExtend => {
                strip.end = (td.custom.orig_end + delta[0]).max(strip.start);
            }
            _ => {
                let mut moved = td.custom.clone();
                moved.h1[0] = td.custom.orig_start + delta[0];
                moved.h2[0] = td.custom.orig_end + delta[0];
                apply_transform_nla_translation(strip, &moved);
            }
        }
    }
    for track in tracks.iter_mut() {
        nlastrip_overlap_reorder(track);
        for i in 0..track.strips.len() { nlastrip_flag_overlaps(track, i); }
    }
}
/// Group transformed entries by owner ID for shuffling.
#[derive(Clone, Debug, Default)]
pub struct IdGroupedTransData { pub owner_id: usize, pub entries: Vec<usize> }
pub fn group_by_owner(tc: &TransDataContainer) -> Vec<IdGroupedTransData> {
    let mut groups: Vec<IdGroupedTransData> = Vec::new();
    for (i, td) in tc.data.iter().enumerate() {
        if let Some(g) = groups.iter_mut().find(|g| g.owner_id == td.custom.owner_id) {
            g.entries.push(i);
        } else { groups.push(IdGroupedTransData { owner_id: td.custom.owner_id,
                                                  entries: vec![i] }); } }
    groups
}
/// Shuffle all transformed strips in time so none overlap untransformed.
pub fn nlastrip_shuffle_transformed(tc: &TransDataContainer, tracks: &mut [NlaTrack])
    -> f32 {
    let transformed: Vec<(usize,usize)> = tc.data.iter()
        .map(|d| (d.custom.track_index, d.custom.strip_index)).collect();
    let offset = transdata_get_time_shuffle_offset(tracks, &transformed);
    for &(ti, si) in &transformed {
        if let Some(strip) = tracks.get_mut(ti).and_then(|t| t.strips.get_mut(si)) {
            strip.start += offset; strip.end += offset;
            strip.flag &= !strip_flag::NLASTRIP_FLAG_INVALID_LOCATION; } }
    offset
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AfterTransEffects { pub autokey: bool, pub notifier: bool,
    pub truncate_temporary: bool }
pub fn special_aftertrans_update_nla(canceled: bool, autokey_on: bool)
    -> AfterTransEffects {
    AfterTransEffects { autokey: autokey_on && !canceled, notifier: true,
                        truncate_temporary: true }
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_NLA: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransNlaData", recalc_data: "recalcData_nla",
    special_aftertrans_update: Some("special_aftertrans_update__nla") };
#[cfg(test)]
mod tests { use super::*;
    fn tracks() -> Vec<NlaTrack> { let mut a = NlaStrip::new("a", 0.0, 10.0);
        a.flag |= strip_flag::NLASTRIP_FLAG_SELECT;
        vec![NlaTrack { flag:0, strips: vec![a, NlaStrip::new("b", 20.0, 30.0)] }] }
    #[test] fn overlap_predicate() {
        assert!(is_overlap(0.0,10.0,5.0,15.0));
        assert!(!is_overlap(0.0,10.0,10.0,20.0)); }
    #[test] fn shuffle_offset_nearest_gap() {
        let mut tr = tracks();
        tr[0].strips[0].start = 15.0; tr[0].strips[0].end = 25.0;
        // Overlaps b(20..30): left -5 (to 10..20) vs right +15.
        assert_eq!(transdata_get_time_shuffle_offset(&tr, &[(0,0)]), -5.0); }
    #[test] fn create_and_translate() {
        let mut tr = tracks();
        let t = TransInfo::default();
        let tc = create_trans_nla_data(&t, &tr);
        assert_eq!(tc.data.len(), 1);
        recalc_data_nla(&t, &tc, &mut tr, [5.0,0.0], 1.0);
        let a = tr[0].strips.iter().find(|s| s.name == "a").unwrap();
        assert_eq!((a.start, a.end), (5.0, 15.0)); }
    #[test] fn cancel_restores() {
        let mut tr = tracks();
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        let tc = create_trans_nla_data(&t, &tr);
        tr[0].strips[0].start = 99.0;
        recalc_data_nla(&t, &tc, &mut tr, [5.0,0.0], 1.0);
        assert_eq!(tr[0].strips[0].start, 0.0); }
    #[test] fn protected_track_skipped_and_temp_truncated() {
        let mut tr = tracks(); tr[0].flag = track_flag::NLATRACK_PROTECTED;
        assert!(create_trans_nla_data(&TransInfo::default(), &tr).data.is_empty());
        tr.push(NlaTrack { flag: track_flag::NLATRACK_TEMPORARILY_ADDED, strips: vec![] });
        nlatrack_truncate_temporary_tracks(&mut tr);
        assert_eq!(tr.len(), 1); }
    #[test] fn time_scale() {
        let mut tr = tracks();
        let t = TransInfo { mode: TransMode::TimeScale, ..Default::default() };
        let tc = create_trans_nla_data(&t, &tr);
        recalc_data_nla(&t, &tc, &mut tr, [0.0,0.0], 2.0);
        let a = tr[0].strips.iter().find(|s| s.name == "a").unwrap();
        assert_eq!(a.scale, 2.0); assert_eq!(a.end, 20.0); }
}
