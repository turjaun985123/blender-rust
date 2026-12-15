//! Rust port of upstream Blender file `source/blender/blenkernel/intern/nla.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! Non-linear animation: strips referencing actions, grouped into
//! tracks on an `AnimData`. Lists are owned vectors and strips/tracks
//! carry stable ids where upstream compares pointers (active strip,
//! tweaked track). Covered: copy/free (as clone/drop), track insertion
//! including library-override placement, strip creation, time mapping,
//! space checks, sorting, meta-strips, active/solo handling, bounds and
//! blend recalculation, resize-overlap fixing, F-curve validation, name
//! validation, auto-blends, state validation, action stash/push-down,
//! tweak mode enter/exit, debug flag printing and strip iteration.
//!
//! Omissions: blend-file write/read; ID user refcounting and animrig
//! action/slot assignment (actions are plain values here, slot
//! suitability is a membership test); Audaspace sound length for sound
//! strips (10-frame default only); RNA property identity in
//! `nlastrip_has_curves_for_property` (matched by property name); RNA
//! `frame_start`/`frame_end` updates during meta transform flushing
//! (scale is recomputed directly); F-modifier internals (cloned as
//! named placeholders).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/nla.cc";
pub const ORIGINAL_LINES: u32 = 2838;
pub const STATUS: &str = "written-partial: blend IO; ID refcount/animrig slot assignment; Audaspace sound length; RNA property identity and frame_start/end updates; F-modifier internals";

// ---- DNA flag values (DNA_anim_enums.h, verified) ----
pub const NLASTRIP_MODE_REPLACE: i16 = 0;
pub const NLASTRIP_MODE_ADD: i16 = 1;
pub const NLASTRIP_MODE_SUBTRACT: i16 = 2;
pub const NLASTRIP_MODE_MULTIPLY: i16 = 3;
pub const NLASTRIP_MODE_COMBINE: i16 = 4;

pub const NLASTRIP_EXTEND_HOLD: i16 = 0;
pub const NLASTRIP_EXTEND_HOLD_FORWARD: i16 = 1;
pub const NLASTRIP_EXTEND_NOTHING: i16 = 2;

pub const NLASTRIP_FLAG_ACTIVE: u32 = 1 << 0;
pub const NLASTRIP_FLAG_SELECT: u32 = 1 << 1;
pub const NLASTRIP_FLAG_TWEAKUSER: u32 = 1 << 4;
pub const NLASTRIP_FLAG_USR_INFLUENCE: u32 = 1 << 5;
pub const NLASTRIP_FLAG_USR_TIME: u32 = 1 << 6;
pub const NLASTRIP_FLAG_USR_TIME_CYCLIC: u32 = 1 << 7;
pub const NLASTRIP_FLAG_SYNC_LENGTH: u32 = 1 << 9;
pub const NLASTRIP_FLAG_AUTO_BLENDS: u32 = 1 << 10;
pub const NLASTRIP_FLAG_REVERSE: u32 = 1 << 11;
pub const NLASTRIP_FLAG_MUTED: u32 = 1 << 12;
pub const NLASTRIP_FLAG_INVALID_LOCATION: u32 = 1 << 28;
pub const NLASTRIP_FLAG_NO_TIME_MAP: u32 = 1 << 29;
pub const NLASTRIP_FLAG_TEMP_META: u32 = 1 << 30;
pub const NLASTRIP_FLAG_EDIT_TOUCHED: u32 = 1 << 31;

pub const NLASTRIP_TYPE_CLIP: i16 = 0;
pub const NLASTRIP_TYPE_TRANSITION: i16 = 1;
pub const NLASTRIP_TYPE_META: i16 = 2;
pub const NLASTRIP_TYPE_SOUND: i16 = 3;

pub const NLATRACK_ACTIVE: i32 = 1 << 0;
pub const NLATRACK_SELECTED: i32 = 1 << 1;
pub const NLATRACK_MUTED: i32 = 1 << 2;
pub const NLATRACK_SOLO: i32 = 1 << 3;
pub const NLATRACK_PROTECTED: i32 = 1 << 4;
pub const NLATRACK_DISABLED: i32 = 1 << 10;
pub const NLATRACK_TEMPORARILY_ADDED: i32 = 1 << 11;
pub const NLATRACK_OVERRIDELIBRARY_LOCAL: i32 = 1 << 16;

pub const ADT_NLA_SOLO_TRACK: i32 = 1 << 0;
pub const ADT_NLA_EVAL_OFF: i32 = 1 << 1;
pub const ADT_NLA_EDIT_ON: i32 = 1 << 2;
pub const ADT_NLA_EDIT_NOMAP: i32 = 1 << 3;
pub const ADT_NLA_SKEYS_COLLAPSED: i32 = 1 << 4;
pub const ADT_NLA_EVAL_UPPER_TRACKS: i32 = 1 << 5;

/// Time-conversion modes (`eNlaTime_ConvertModes`, BKE_nla.hh).
pub const NLATIME_CONVERT_EVAL: i16 = 0;
pub const NLATIME_CONVERT_UNMAP: i16 = 1;
pub const NLATIME_CONVERT_MAP: i16 = 2;

/// Minimum transition-strip length kept when clamping neighbours.
pub const NLASTRIP_MIN_LEN_THRESH: f32 = 0.1;
pub const MINAFRAMEF: f32 = -1_000_000.0;
pub const MAXFRAMEF: f32 = 1_000_000.0;

fn is_eqf(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-6
}

/// Reference to an action: identity, display name and the frame range
/// of the assigned slot (upstream reads these from the action/slot).
#[derive(Clone, Debug, PartialEq)]
pub struct ActionRef {
    pub id: u64,
    pub name: String,
    pub frame_range: (f32, f32),
    pub cyclic: bool,
    pub manual_frame_range: bool,
    /// Slot handles that exist on this action; empty means "any".
    pub slots: Vec<i32>,
}

impl ActionRef {
    pub fn new(id: u64, name: &str, frame_range: (f32, f32)) -> Self {
        Self {
            id,
            name: name.to_string(),
            frame_range,
            cyclic: false,
            manual_frame_range: false,
            slots: Vec::new(),
        }
    }
}

/// Control F-curve on a strip (influence / strip_time).
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i32,
    /// (frame, value) keys; only the seeded first key is modelled.
    pub keys: Vec<(f32, f32)>,
}

pub const FCURVE_VISIBLE: i32 = 1 << 0;
pub const FCURVE_SELECTED: i32 = 1 << 1;

/// Placeholder for an F-modifier; cloned with the strip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FModifier {
    pub name: String,
}

static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// One NLA strip. Meta strips hold child strips in `strips`.
#[derive(Clone, Debug, PartialEq)]
pub struct NlaStrip {
    pub id: u64,
    pub strips: Vec<NlaStrip>,
    pub act: Option<ActionRef>,
    pub action_slot_handle: i32,
    pub last_slot_identifier: String,
    pub fcurves: Vec<FCurve>,
    pub modifiers: Vec<FModifier>,
    pub name: String,
    pub influence: f32,
    pub strip_time: f32,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub repeat: f32,
    pub scale: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub blendmode: i16,
    pub extendmode: i16,
    pub strip_type: i16,
    pub flag: u32,
}

impl Default for NlaStrip {
    fn default() -> Self {
        Self {
            id: next_id(),
            strips: Vec::new(),
            act: None,
            action_slot_handle: 0,
            last_slot_identifier: String::new(),
            fcurves: Vec::new(),
            modifiers: Vec::new(),
            name: String::new(),
            influence: 0.0,
            strip_time: 0.0,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            repeat: 0.0,
            scale: 0.0,
            blendin: 0.0,
            blendout: 0.0,
            blendmode: NLASTRIP_MODE_REPLACE,
            extendmode: NLASTRIP_EXTEND_HOLD,
            strip_type: NLASTRIP_TYPE_CLIP,
            flag: 0,
        }
    }
}

impl NlaStrip {
    pub fn new_clip(start: f32, end: f32) -> Self {
        Self { start, end, actstart: start, actend: end, repeat: 1.0, scale: 1.0, ..Self::default() }
    }

    pub fn length(&self) -> f32 {
        self.end - self.start
    }

    /// Deep copy with fresh ids (upstream `BKE_nlastrip_copy`; the
    /// same-action vs duplicated-action choice collapses to cloning the
    /// action reference, since there is no ID database here).
    pub fn copy(&self) -> NlaStrip {
        let mut copy = self.clone();
        copy.id = next_id();
        copy.strips = self.strips.iter().map(NlaStrip::copy).collect();
        copy
    }

    /// Visit this strip and, recursively, meta children. Returning
    /// false from `callback` stops the walk.
    pub fn visit(&mut self, callback: &mut dyn FnMut(&mut NlaStrip) -> bool) -> bool {
        if !callback(self) {
            return false;
        }
        for child in &mut self.strips {
            if !child.visit(callback) {
                return false;
            }
        }
        true
    }

    /// Action ids referenced by this strip and its children
    /// (upstream `BKE_nla_strip_foreach_id`, minus F-curve drivers).
    pub fn foreach_id(&self, callback: &mut dyn FnMut(u64)) {
        if let Some(act) = &self.act {
            callback(act.id);
        }
        for child in &self.strips {
            child.foreach_id(callback);
        }
    }
}

/// One NLA track: an ordered, non-overlapping strip list.
#[derive(Clone, Debug, PartialEq)]
pub struct NlaTrack {
    pub id: u64,
    pub strips: Vec<NlaStrip>,
    pub flag: i32,
    pub index: i32,
    pub name: String,
}

impl Default for NlaTrack {
    fn default() -> Self {
        Self { id: next_id(), strips: Vec::new(), flag: 0, index: 0, name: String::new() }
    }
}

impl NlaTrack {
    /// Deep copy with fresh ids (upstream `BKE_nlatrack_copy`).
    pub fn copy(&self) -> NlaTrack {
        NlaTrack {
            id: next_id(),
            strips: self.strips.iter().map(NlaStrip::copy).collect(),
            flag: self.flag,
            index: self.index,
            name: self.name.clone(),
        }
    }

    pub fn is_local_in_liboverride(&self) -> bool {
        self.flag & NLATRACK_OVERRIDELIBRARY_LOCAL != 0
    }
}

/// Animation data: the track stack plus tweak-mode state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimData {
    pub flag: i32,
    pub nla_tracks: Vec<NlaTrack>,
    pub action: Option<ActionRef>,
    pub slot_handle: i32,
    pub tmpact: Option<ActionRef>,
    pub tmp_slot_handle: i32,
    pub act_track_id: Option<u64>,
    pub act_strip_id: Option<u64>,
    pub act_blendmode: i16,
    pub act_extendmode: i16,
    pub act_influence: f32,
}

impl AnimData {
    pub fn find_strip(&self, strip_id: u64) -> Option<&NlaStrip> {
        fn search<'a>(strips: &'a [NlaStrip], id: u64) -> Option<&'a NlaStrip> {
            for strip in strips {
                if strip.id == id {
                    return Some(strip);
                }
                if let Some(found) = search(&strip.strips, id) {
                    return Some(found);
                }
            }
            None
        }
        self.nla_tracks.iter().find_map(|t| search(&t.strips, strip_id))
    }

    pub fn find_strip_mut(&mut self, strip_id: u64) -> Option<&mut NlaStrip> {
        fn search<'a>(strips: &'a mut [NlaStrip], id: u64) -> Option<&'a mut NlaStrip> {
            for strip in strips {
                if strip.id == id {
                    return Some(strip);
                }
                if let Some(found) = search(&mut strip.strips, id) {
                    return Some(found);
                }
            }
            None
        }
        self.nla_tracks.iter_mut().find_map(|t| search(&mut t.strips, strip_id))
    }
}

/// Make `name` unique against `taken` by appending `.001`, `.002`, ...
/// (the shape of upstream `BLI_uniquename` with a `.` separator).
pub fn uniquename(name: &str, taken: &[String]) -> String {
    if !taken.iter().any(|t| t == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !taken.iter().any(|t| t == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

// ---- Copying whole stacks ----

/// Replace `dst` with copies of `src` tracks (upstream
/// `BKE_nla_tracks_copy`).
pub fn nla_tracks_copy(dst: &mut Vec<NlaTrack>, src: &[NlaTrack]) {
    *dst = src.iter().map(NlaTrack::copy).collect();
}

/// Position of the strip with `active_id` inside a (possibly nested)
/// strip list, as an index path, for mapping active state across a copy.
fn find_strip_path(strips: &[NlaStrip], active_id: u64) -> Option<Vec<usize>> {
    for (i, strip) in strips.iter().enumerate() {
        if strip.id == active_id {
            return Some(vec![i]);
        }
        if strip.strip_type == NLASTRIP_TYPE_META {
            if let Some(mut path) = find_strip_path(&strip.strips, active_id) {
                let mut full = vec![i];
                full.append(&mut path);
                return Some(full);
            }
        }
    }
    None
}

fn strip_id_at_path(strips: &[NlaStrip], path: &[usize]) -> Option<u64> {
    let (&first, rest) = path.split_first()?;
    let strip = strips.get(first)?;
    if rest.is_empty() {
        Some(strip.id)
    } else {
        strip_id_at_path(&strip.strips, rest)
    }
}

/// Copy tracks from one AnimData to another, remapping the active
/// track/strip to the corresponding copies (upstream
/// `BKE_nla_tracks_copy_from_adt`).
pub fn nla_tracks_copy_from_adt(dst: &mut AnimData, src: &AnimData) {
    dst.act_track_id = None;
    dst.act_strip_id = None;
    nla_tracks_copy(&mut dst.nla_tracks, &src.nla_tracks);
    if src.act_track_id.is_none() && src.act_strip_id.is_none() {
        return;
    }
    for (src_track, dst_track) in src.nla_tracks.iter().zip(dst.nla_tracks.iter()) {
        if Some(src_track.id) == src.act_track_id {
            dst.act_track_id = Some(dst_track.id);
        }
        if dst.act_strip_id.is_none() {
            if let Some(active) = src.act_strip_id {
                if let Some(path) = find_strip_path(&src_track.strips, active) {
                    dst.act_strip_id = strip_id_at_path(&dst_track.strips, &path);
                }
            }
        }
    }
}

// ---- Track creation / insertion ----

/// Fresh track, selected and marked local (upstream `BKE_nlatrack_new`).
pub fn nlatrack_new() -> NlaTrack {
    NlaTrack {
        flag: NLATRACK_SELECTED | NLATRACK_OVERRIDELIBRARY_LOCAL,
        ..NlaTrack::default()
    }
}

fn finish_track_insert(tracks: &mut [NlaTrack], pos: usize, seed_name: bool) {
    if seed_name || tracks[pos].name.is_empty() {
        tracks[pos].name = "NlaTrack".to_string();
    }
    let taken: Vec<String> = tracks
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != pos)
        .map(|(_, t)| t.name.clone())
        .collect();
    tracks[pos].name = uniquename(&tracks[pos].name.clone(), &taken);
    tracks[pos].index = pos as i32;
}

/// Insert `new_track` before the track `next_id` (or at the end).
/// In a library override, a local track may not be placed before a
/// non-local one; it goes after it instead.
pub fn nlatrack_insert_before(
    tracks: &mut Vec<NlaTrack>,
    next_id: Option<u64>,
    new_track: NlaTrack,
    is_liboverride: bool,
) -> u64 {
    let id = new_track.id;
    let next_pos = next_id.and_then(|nid| tracks.iter().position(|t| t.id == nid));
    if is_liboverride {
        if let Some(pos) = next_pos {
            if !tracks[pos].is_local_in_liboverride() {
                return nlatrack_insert_after(tracks, next_id, new_track, is_liboverride);
            }
        }
    }
    let pos = next_pos.unwrap_or(tracks.len());
    tracks.insert(pos, new_track);
    finish_track_insert(tracks, pos, true);
    id
}

/// Insert `new_track` after the track `prev_id` (or at the head,
/// subject to the library-override grouping rule).
pub fn nlatrack_insert_after(
    tracks: &mut Vec<NlaTrack>,
    prev_id: Option<u64>,
    new_track: NlaTrack,
    is_liboverride: bool,
) -> u64 {
    let id = new_track.id;
    let mut prev_pos = prev_id.and_then(|pid| tracks.iter().position(|t| t.id == pid));
    if prev_pos.is_none() && prev_id.is_none() {
        // Head insertion: upstream steps over a non-local first track.
        if let Some(first) = tracks.first() {
            if !first.is_local_in_liboverride() {
                prev_pos = Some(0);
            }
        }
    }
    if is_liboverride {
        if let Some(mut pos) = prev_pos {
            if !tracks[pos].is_local_in_liboverride() {
                // Advance past the run of non-local tracks.
                while pos + 1 < tracks.len() && !tracks[pos + 1].is_local_in_liboverride() {
                    pos += 1;
                }
                prev_pos = Some(pos);
            }
        }
    }
    let pos = prev_pos.map_or(0, |p| p + 1);
    tracks.insert(pos, new_track);
    finish_track_insert(tracks, pos, false);
    id
}

pub fn nlatrack_new_before(tracks: &mut Vec<NlaTrack>, next_id: Option<u64>, is_liboverride: bool) -> u64 {
    nlatrack_insert_before(tracks, next_id, nlatrack_new(), is_liboverride)
}

pub fn nlatrack_new_after(tracks: &mut Vec<NlaTrack>, prev_id: Option<u64>, is_liboverride: bool) -> u64 {
    nlatrack_insert_after(tracks, prev_id, nlatrack_new(), is_liboverride)
}

pub fn nlatrack_new_head(tracks: &mut Vec<NlaTrack>, is_liboverride: bool) -> u64 {
    let first = tracks.first().map(|t| t.id);
    nlatrack_new_before(tracks, first, is_liboverride)
}

pub fn nlatrack_new_tail(tracks: &mut Vec<NlaTrack>, is_liboverride: bool) -> u64 {
    let last = tracks.last().map(|t| t.id);
    nlatrack_new_after(tracks, last, is_liboverride)
}

/// Remove a track from the stack, returning it (upstream
/// `BKE_nlatrack_remove` + free is just dropping the return value).
pub fn nlatrack_remove(tracks: &mut Vec<NlaTrack>, track_id: u64) -> Option<NlaTrack> {
    let pos = tracks.iter().position(|t| t.id == track_id)?;
    Some(tracks.remove(pos))
}

pub fn nlatrack_remove_and_free(tracks: &mut Vec<NlaTrack>, track_id: u64) {
    let _ = nlatrack_remove(tracks, track_id);
}

/// Whether a track contributes, honouring solo mode.
pub fn nlatrack_is_enabled(adt: &AnimData, track: &NlaTrack) -> bool {
    if adt.flag & ADT_NLA_SOLO_TRACK != 0 {
        track.flag & NLATRACK_SOLO != 0
    } else {
        track.flag & NLATRACK_MUTED == 0
    }
}

// ---- Clip length helpers ----

pub fn nla_clip_length_get_nonzero(strip: &NlaStrip) -> f32 {
    if strip.actend <= strip.actstart {
        1.0
    } else {
        strip.actend - strip.actstart
    }
}

pub fn nla_clip_length_ensure_nonzero(actstart: f32, actend: &mut f32) {
    if *actend <= actstart {
        *actend = actstart + 1.0;
    }
}

// ---- Strip creation ----

fn nlastrip_new_inner(act: &ActionRef, slot_handle: i32) -> NlaStrip {
    let mut flag = NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_SYNC_LENGTH;
    if act.manual_frame_range {
        flag &= !NLASTRIP_FLAG_SYNC_LENGTH;
    }
    if act.cyclic {
        flag |= NLASTRIP_FLAG_USR_TIME_CYCLIC;
    }
    NlaStrip {
        act: Some(act.clone()),
        action_slot_handle: slot_handle,
        flag,
        scale: 1.0,
        repeat: 1.0,
        influence: 1.0,
        ..NlaStrip::default()
    }
}

fn nlastrip_set_initial_length(strip: &mut NlaStrip) {
    if let Some(act) = &strip.act {
        strip.actstart = act.frame_range.0;
        strip.actend = act.frame_range.1;
    }
    let actstart = strip.actstart;
    nla_clip_length_ensure_nonzero(actstart, &mut strip.actend);
    strip.start = strip.actstart;
    strip.end = strip.actend;
}

/// New clip strip for an action (upstream `BKE_nlastrip_new`).
pub fn nlastrip_new(act: Option<&ActionRef>) -> Option<NlaStrip> {
    let act = act?;
    let mut strip = nlastrip_new_inner(act, 0);
    nlastrip_set_initial_length(&mut strip);
    Some(strip)
}

/// New clip strip bound to a specific slot; fails when the slot does
/// not belong to the action (upstream `BKE_nlastrip_new_for_slot`).
pub fn nlastrip_new_for_slot(act: Option<&ActionRef>, slot_handle: i32) -> Option<NlaStrip> {
    let act = act?;
    if !act.slots.is_empty() && !act.slots.contains(&slot_handle) {
        return None;
    }
    let mut strip = nlastrip_new_inner(act, slot_handle);
    nlastrip_set_initial_length(&mut strip);
    Some(strip)
}

/// Push the AnimData's current action onto the stack as a strip,
/// reusing the last track when it has room (upstream
/// `BKE_nlastack_add_strip`). Returns the new strip's id.
pub fn nlastack_add_strip(adt: &mut AnimData, is_liboverride: bool) -> Option<u64> {
    let act = adt.action.clone()?;
    let strip = nlastrip_new_for_slot(Some(&act), adt.slot_handle)?;
    let strip_id = strip.id;
    let added_to_last = match adt.nla_tracks.last_mut() {
        Some(track) => nlatrack_add_strip(track, strip.clone(), is_liboverride),
        None => false,
    };
    if !added_to_last {
        let track_id = nlatrack_new_tail(&mut adt.nla_tracks, is_liboverride);
        nlatrack_set_active(&mut adt.nla_tracks, Some(track_id));
        if let Some(track) = adt.nla_tracks.iter_mut().find(|t| t.id == track_id) {
            let _ = nlatrack_add_strip(track, strip, is_liboverride);
            track.name = act.name.clone();
        }
    }
    nlastrip_validate_name(adt, strip_id);
    Some(strip_id)
}

/// New sound strip; without Audaspace the length is the 10-frame
/// default (upstream `BKE_nla_add_soundstrip`).
pub fn nla_add_soundstrip(sound_length_frames: Option<f32>) -> NlaStrip {
    NlaStrip {
        end: sound_length_frames.map_or(10.0, |len| len.ceil()),
        strip_type: NLASTRIP_TYPE_SOUND,
        flag: NLASTRIP_FLAG_SELECT,
        extendmode: NLASTRIP_EXTEND_NOTHING,
        scale: 1.0,
        repeat: 1.0,
        ..NlaStrip::default()
    }
}

// ---- Time mapping ----

fn nlastrip_get_frame_actionclip(strip: &mut NlaStrip, cframe: f32, mode: i16) -> f32 {
    if is_eqf(strip.repeat, 0.0) {
        strip.repeat = 1.0;
    }
    if is_eqf(strip.scale, 0.0) {
        strip.scale = 1.0;
    }
    let scale = strip.scale.abs();
    let actlength = nla_clip_length_get_nonzero(strip);
    if strip.flag & NLASTRIP_FLAG_REVERSE != 0 {
        if mode == NLATIME_CONVERT_MAP {
            return strip.end - scale * (cframe - strip.actstart);
        }
        if mode == NLATIME_CONVERT_UNMAP {
            return (strip.end + (strip.actstart * scale - cframe)) / scale;
        }
        if is_eqf(cframe, strip.end) && is_eqf(strip.repeat, strip.repeat.floor()) {
            return strip.actstart;
        }
        return strip.actend - (cframe - strip.start) % (actlength * scale) / scale;
    }
    if mode == NLATIME_CONVERT_MAP {
        return strip.start + scale * (cframe - strip.actstart);
    }
    if mode == NLATIME_CONVERT_UNMAP {
        return strip.actstart + (cframe - strip.start) / scale;
    }
    if is_eqf(cframe, strip.end) && is_eqf(strip.repeat, strip.repeat.floor()) {
        return strip.actend;
    }
    strip.actstart + (cframe - strip.start) % (actlength * scale) / scale
}

fn nlastrip_get_frame_transition(strip: &NlaStrip, cframe: f32, mode: i16) -> f32 {
    let length = strip.end - strip.start;
    if strip.flag & NLASTRIP_FLAG_REVERSE != 0 {
        if mode == NLATIME_CONVERT_MAP {
            return strip.end - length * cframe;
        }
        return (strip.end - cframe) / length;
    }
    if mode == NLATIME_CONVERT_MAP {
        length * cframe + strip.start
    } else {
        (cframe - strip.start) / length
    }
}

/// Map a frame between global time and strip/action time.
pub fn nlastrip_get_frame(strip: &mut NlaStrip, cframe: f32, mode: i16) -> f32 {
    match strip.strip_type {
        NLASTRIP_TYPE_META | NLASTRIP_TYPE_TRANSITION => {
            nlastrip_get_frame_transition(strip, cframe, mode)
        }
        _ => nlastrip_get_frame_actionclip(strip, cframe, mode),
    }
}

/// Remap a frame while tweak-editing (upstream `BKE_nla_tweakedit_remap`).
pub fn nla_tweakedit_remap(adt: &mut AnimData, cframe: f32, mode: i16) -> f32 {
    if adt.flag & ADT_NLA_EDIT_ON == 0 || adt.flag & ADT_NLA_EDIT_NOMAP != 0 {
        return cframe;
    }
    if adt.act_track_id.is_none() {
        adt.act_track_id = if adt.act_strip_id.is_some() {
            nlatrack_find_tweaked(adt)
        } else {
            nlatrack_find_active(&adt.nla_tracks)
        };
    }
    if adt.act_strip_id.is_none() {
        if let Some(track_id) = adt.act_track_id {
            if let Some(track) = adt.nla_tracks.iter().find(|t| t.id == track_id) {
                adt.act_strip_id = nlastrip_find_active(track);
            }
        }
    }
    let Some(strip_id) = adt.act_strip_id else { return cframe };
    let Some(strip) = adt.find_strip_mut(strip_id) else { return cframe };
    if strip.flag & NLASTRIP_FLAG_USR_TIME != 0 {
        return cframe;
    }
    nlastrip_get_frame(strip, cframe, mode)
}

// ---- Strip lists ----

/// Whether `[start, end]` fits in a sorted strip list without overlap.
pub fn nlastrips_has_space(strips: &[NlaStrip], start: f32, end: f32) -> bool {
    if is_eqf(start, end) {
        return false;
    }
    let (start, end) = if start > end { (end, start) } else { (start, end) };
    for strip in strips {
        if strip.start >= end {
            return true;
        }
        if strip.end > start || strip.end > end {
            return false;
        }
    }
    true
}

/// Stable sort by start frame (upstream insertion sort).
pub fn nlastrips_sort_strips(strips: &mut [NlaStrip]) {
    strips.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));
}

/// Insert in start order without checking for overlap.
pub fn nlastrips_add_strip_unsafe(strips: &mut Vec<NlaStrip>, strip: NlaStrip) {
    let pos = strips.iter().position(|s| s.start >= strip.start).unwrap_or(strips.len());
    strips.insert(pos, strip);
}

/// Insert in start order if the strip fits.
pub fn nlastrips_add_strip(strips: &mut Vec<NlaStrip>, strip: Option<NlaStrip>) -> bool {
    let Some(strip) = strip else { return false };
    if !nlastrips_has_space(strips, strip.start, strip.end) {
        return false;
    }
    nlastrips_add_strip_unsafe(strips, strip);
    true
}

/// Group each run of selected strips into a meta strip.
pub fn nlastrips_make_metas(strips: &mut Vec<NlaStrip>, is_temp: bool) {
    let mut result: Vec<NlaStrip> = Vec::with_capacity(strips.len());
    let mut open_meta: Option<usize> = None;
    for strip in strips.drain(..) {
        if strip.flag & NLASTRIP_FLAG_SELECT != 0 {
            let meta_pos = match open_meta {
                Some(pos) => pos,
                None => {
                    let mut meta = NlaStrip {
                        strip_type: NLASTRIP_TYPE_META,
                        flag: NLASTRIP_FLAG_SELECT,
                        repeat: 1.0,
                        scale: 1.0,
                        start: strip.start,
                        end: strip.end,
                        ..NlaStrip::default()
                    };
                    if is_temp {
                        meta.flag |= NLASTRIP_FLAG_TEMP_META;
                    }
                    result.push(meta);
                    open_meta = Some(result.len() - 1);
                    result.len() - 1
                }
            };
            result[meta_pos].end = strip.end;
            result[meta_pos].strips.push(strip);
        } else {
            open_meta = None;
            result.push(strip);
        }
    }
    *strips = result;
}

/// Dissolve the meta strip at `index`, splicing its children in place.
pub fn nlastrips_clear_metastrip(strips: &mut Vec<NlaStrip>, index: usize) {
    if index >= strips.len() {
        return;
    }
    let meta = strips.remove(index);
    for (offset, child) in meta.strips.into_iter().enumerate() {
        strips.insert(index + offset, child);
    }
}

/// Dissolve meta strips matching the selection/temp filters.
pub fn nlastrips_clear_metas(strips: &mut Vec<NlaStrip>, only_sel: bool, only_temp: bool) {
    let mut i = 0;
    while i < strips.len() {
        let strip = &strips[i];
        let matches = strip.strip_type == NLASTRIP_TYPE_META
            && (!only_sel || strip.flag & NLASTRIP_FLAG_SELECT != 0)
            && (!only_temp || strip.flag & NLASTRIP_FLAG_TEMP_META != 0);
        if matches {
            nlastrips_clear_metastrip(strips, i);
        } else {
            i += 1;
        }
    }
}

/// Add a strip into the meta strip at `meta_index`, expanding the meta
/// when the neighbours leave room.
pub fn nlameta_add_strip(strips: &mut Vec<NlaStrip>, meta_index: usize, strip: NlaStrip) -> bool {
    if meta_index >= strips.len() {
        return false;
    }
    if !nlastrips_has_space(&strips[meta_index].strips, strip.start, strip.end) {
        return false;
    }
    if strip.start < strips[meta_index].start {
        let room = meta_index == 0 || strips[meta_index - 1].end <= strip.start;
        if !room {
            return false;
        }
        strips[meta_index].start = strip.start;
        strips[meta_index].strips.insert(0, strip);
        return true;
    }
    if strip.end > strips[meta_index].end {
        let room = meta_index + 1 >= strips.len() || strips[meta_index + 1].start >= strip.end;
        if !room {
            return false;
        }
        strips[meta_index].end = strip.end;
        strips[meta_index].strips.push(strip);
        return true;
    }
    nlastrips_add_strip(&mut strips[meta_index].strips, Some(strip))
}

/// Push a meta strip's moved/rescaled extents down to its children.
pub fn nlameta_flush_transforms(mstrip: &mut NlaStrip) {
    if mstrip.strips.is_empty() || mstrip.strip_type != NLASTRIP_TYPE_META {
        return;
    }
    let old_start = mstrip.strips.first().unwrap().start;
    let old_end = mstrip.strips.last().unwrap().end;
    let offset = mstrip.start - old_start;
    let old_len = old_end - old_start;
    let new_len = mstrip.end - mstrip.start;
    let scale_changed = !is_eqf(old_len, new_len);
    if is_eqf(old_start, mstrip.start) && is_eqf(old_end, mstrip.end) && !scale_changed {
        return;
    }
    for strip in &mut mstrip.strips {
        if scale_changed {
            let (p1, p2) = if old_len != 0.0 {
                ((strip.start - old_start) / old_len, (strip.end - old_start) / old_len)
            } else {
                (0.0, 1.0)
            };
            strip.start = p1 * new_len + mstrip.start;
            strip.end = p2 * new_len + mstrip.start;
            let repeated_len = f64::from(strip.actend - strip.actstart) * f64::from(strip.repeat);
            if repeated_len != 0.0 {
                strip.scale = (f64::from(strip.end - strip.start) / repeated_len) as f32;
            }
        } else {
            strip.start += offset;
            strip.end += offset;
        }
    }
    for strip in &mut mstrip.strips {
        nlameta_flush_transforms(strip);
    }
}

// ---- Track queries / editing ----

pub fn nlatrack_find_active(tracks: &[NlaTrack]) -> Option<u64> {
    tracks.iter().find(|t| t.flag & NLATRACK_ACTIVE != 0).map(|t| t.id)
}

/// Track being tweaked: active/disabled and containing the active strip.
pub fn nlatrack_find_tweaked(adt: &AnimData) -> Option<u64> {
    for track in &adt.nla_tracks {
        if track.flag & (NLATRACK_ACTIVE | NLATRACK_DISABLED) != 0 {
            let contains = adt.act_strip_id.is_some_and(|sid| {
                track.strips.iter().any(|s| s.id == sid)
            });
            if contains {
                return Some(track.id);
            }
        }
    }
    None
}

/// Toggle solo on one track, clearing it on all others.
pub fn nlatrack_solo_toggle(adt: &mut AnimData, track_id: Option<u64>) {
    if adt.nla_tracks.is_empty() {
        return;
    }
    for track in &mut adt.nla_tracks {
        if Some(track.id) != track_id {
            track.flag &= !NLATRACK_SOLO;
        }
    }
    match track_id.and_then(|id| adt.nla_tracks.iter_mut().find(|t| t.id == id)) {
        Some(track) => {
            track.flag ^= NLATRACK_SOLO;
            if track.flag & NLATRACK_SOLO != 0 {
                adt.flag |= ADT_NLA_SOLO_TRACK;
            } else {
                adt.flag &= !ADT_NLA_SOLO_TRACK;
            }
        }
        None => adt.flag &= !ADT_NLA_SOLO_TRACK,
    }
}

pub fn nlatrack_set_active(tracks: &mut [NlaTrack], track_id: Option<u64>) {
    for track in tracks.iter_mut() {
        track.flag &= !NLATRACK_ACTIVE;
    }
    if let Some(id) = track_id {
        if let Some(track) = tracks.iter_mut().find(|t| t.id == id) {
            track.flag |= NLATRACK_ACTIVE;
        }
    }
}

pub fn nlatrack_has_space(track: &NlaTrack, start: f32, end: f32) -> bool {
    if track.flag & NLATRACK_PROTECTED != 0 || is_eqf(start, end) {
        return false;
    }
    nlastrips_has_space(&track.strips, start, end)
}

pub fn nlatrack_has_strips(tracks: &[NlaTrack]) -> bool {
    tracks.iter().any(|t| !t.strips.is_empty())
}

pub fn nlatrack_sort_strips(track: &mut NlaTrack) {
    nlastrips_sort_strips(&mut track.strips);
}

/// Add a strip to a track, respecting protection and liboverride rules.
pub fn nlatrack_add_strip(track: &mut NlaTrack, strip: NlaStrip, is_liboverride: bool) -> bool {
    if track.flag & NLATRACK_PROTECTED != 0
        || (is_liboverride && !track.is_local_in_liboverride())
    {
        return false;
    }
    nlastrips_add_strip(&mut track.strips, Some(strip))
}

pub fn nlatrack_remove_strip(track: &mut NlaTrack, strip_id: u64) {
    track.strips.retain(|s| s.id != strip_id);
}

/// (first start, last end) of a track's strips.
pub fn nlatrack_get_bounds(track: &NlaTrack) -> Option<(f32, f32)> {
    Some((track.strips.first()?.start, track.strips.last()?.end))
}

pub fn nlatrack_is_nonlocal_in_liboverride(id_is_override: bool, track: Option<&NlaTrack>) -> bool {
    id_is_override && track.is_none_or(|t| !t.is_local_in_liboverride())
}

// ---- Strip queries ----

fn find_active_in(strips: &[NlaStrip]) -> Option<u64> {
    for strip in strips {
        if strip.flag & NLASTRIP_FLAG_ACTIVE != 0 {
            return Some(strip.id);
        }
        if strip.strip_type == NLASTRIP_TYPE_META {
            if let Some(id) = find_active_in(&strip.strips) {
                return Some(id);
            }
        }
    }
    None
}

pub fn nlastrip_find_active(track: &NlaTrack) -> Option<u64> {
    find_active_in(&track.strips)
}

/// Earliest frame a strip at `index` may start, given its predecessor.
pub fn nlastrip_compute_frame_from_previous_strip(strips: &[NlaStrip], index: usize) -> f32 {
    if index == 0 {
        return MINAFRAMEF;
    }
    let prev = &strips[index - 1];
    if prev.strip_type == NLASTRIP_TYPE_TRANSITION {
        prev.start + NLASTRIP_MIN_LEN_THRESH
    } else {
        prev.end
    }
}

/// Latest frame a strip at `index` may end, given its successor.
pub fn nlastrip_compute_frame_to_next_strip(strips: &[NlaStrip], index: usize) -> f32 {
    match strips.get(index + 1) {
        None => MAXFRAMEF,
        Some(next) if next.strip_type == NLASTRIP_TYPE_TRANSITION => {
            next.end - NLASTRIP_MIN_LEN_THRESH
        }
        Some(next) => next.start,
    }
}

pub fn nlastrip_next_in_track(strips: &[NlaStrip], index: usize, skip_transitions: bool) -> Option<usize> {
    (index + 1..strips.len()).find(|&i| {
        !(skip_transitions && strips[i].strip_type == NLASTRIP_TYPE_TRANSITION)
    })
}

pub fn nlastrip_prev_in_track(strips: &[NlaStrip], index: usize, skip_transitions: bool) -> Option<usize> {
    (0..index).rev().find(|&i| {
        !(skip_transitions && strips[i].strip_type == NLASTRIP_TYPE_TRANSITION)
    })
}

pub fn nlastrip_remove(strips: &mut Vec<NlaStrip>, strip_id: u64) -> Option<NlaStrip> {
    let pos = strips.iter().position(|s| s.id == strip_id)?;
    Some(strips.remove(pos))
}

/// Mark one strip active across all tracks (top level only, as upstream).
pub fn nlastrip_set_active(adt: &mut AnimData, strip_id: Option<u64>) {
    for track in &mut adt.nla_tracks {
        for strip in &mut track.strips {
            if Some(strip.id) == strip_id {
                strip.flag |= NLASTRIP_FLAG_ACTIVE;
            } else {
                strip.flag &= !NLASTRIP_FLAG_ACTIVE;
            }
        }
    }
}

fn find_by_name_in(strips: &[NlaStrip], name: &str) -> Option<u64> {
    for strip in strips {
        if strip.name == name {
            return Some(strip.id);
        }
        if strip.strip_type == NLASTRIP_TYPE_META {
            if let Some(id) = find_by_name_in(&strip.strips, name) {
                return Some(id);
            }
        }
    }
    None
}

pub fn nlastrip_find_by_name(track: &NlaTrack, name: &str) -> Option<u64> {
    find_by_name_in(&track.strips, name)
}

/// Whether any part of the strip lies inside `[min, max]`.
pub fn nlastrip_within_bounds(strip: &NlaStrip, min: f32, max: f32) -> bool {
    let strip_len = strip.end - strip.start;
    let bounds_len = (max - min).abs();
    if is_eqf(strip_len, 0.0) || is_eqf(bounds_len, 0.0) {
        return false;
    }
    let in_range = |v: f32, lo: f32, hi: f32| v >= lo && v <= hi;
    if strip_len < bounds_len
        && !(in_range(strip.start, min, max) || in_range(strip.end, min, max))
    {
        return false;
    }
    if strip_len > bounds_len
        && !(in_range(min, strip.start, strip.end) || in_range(max, strip.start, strip.end))
    {
        return false;
    }
    true
}

pub fn nlastrip_distance_to_frame(strip: &NlaStrip, timeline_frame: f32) -> f32 {
    if timeline_frame < strip.start {
        strip.start - timeline_frame
    } else if strip.end < timeline_frame {
        timeline_frame - strip.end
    } else {
        0.0
    }
}

// ---- Bounds / blend recalculation ----

/// After resizing the strip at `index`, grow/shrink adjacent transition
/// strips or shift following/preceding strips out of the way.
fn nlastrip_fix_resize_overlaps(strips: &mut [NlaStrip], index: usize) {
    if index + 1 < strips.len() {
        let strip_end = strips[index].end;
        if strips[index + 1].strip_type == NLASTRIP_TYPE_TRANSITION {
            if strip_end < strips[index + 1].end {
                strips[index + 1].start = strip_end;
            } else {
                strips[index + 1].start = strips[index + 1].end - 1.0;
                let offset = (strip_end - strips[index + 1].start).ceil();
                for strip in &mut strips[index + 1..] {
                    strip.start += offset;
                    strip.end += offset;
                }
            }
        } else if strip_end > strips[index + 1].start {
            let offset = (strip_end - strips[index + 1].start).ceil();
            for strip in &mut strips[index + 1..] {
                strip.start += offset;
                strip.end += offset;
            }
        }
    }
    if index > 0 {
        let strip_start = strips[index].start;
        if strips[index - 1].strip_type == NLASTRIP_TYPE_TRANSITION {
            if strip_start > strips[index - 1].start {
                strips[index - 1].end = strip_start;
            } else {
                strips[index - 1].end = strips[index - 1].start + 1.0;
                let offset = (strips[index - 1].end - strip_start).ceil();
                for strip in &mut strips[..index] {
                    strip.start -= offset;
                    strip.end -= offset;
                }
            }
        } else if strip_start < strips[index - 1].end {
            let offset = (strips[index - 1].end - strip_start).ceil();
            for strip in &mut strips[..index] {
                strip.start -= offset;
                strip.end -= offset;
            }
        }
    }
}

/// Recompute a clip strip's end from action length, scale and repeat,
/// then fix neighbour overlaps.
pub fn nlastrip_recalculate_bounds(strips: &mut [NlaStrip], index: usize) {
    if strips[index].strip_type != NLASTRIP_TYPE_CLIP {
        return;
    }
    let actlen = nla_clip_length_get_nonzero(&strips[index]);
    let mapping = strips[index].scale * strips[index].repeat;
    if !is_eqf(mapping, 0.0) {
        strips[index].end = actlen * mapping + strips[index].start;
    }
    nlastrip_fix_resize_overlaps(strips, index);
}

/// Sync a clip strip to a (possibly changed) action frame range,
/// keeping keys visually stationary.
pub fn nlastrip_recalculate_bounds_sync_action(
    strips: &mut [NlaStrip],
    index: usize,
    frame_range: (f32, f32),
) {
    if strips[index].strip_type != NLASTRIP_TYPE_CLIP {
        return;
    }
    let prev_actstart = strips[index].actstart;
    strips[index].actstart = frame_range.0;
    strips[index].actend = frame_range.1;
    let actstart = strips[index].actstart;
    nla_clip_length_ensure_nonzero(actstart, &mut strips[index].actend);
    strips[index].start += (strips[index].actstart - prev_actstart) * strips[index].scale;
    nlastrip_recalculate_bounds(strips, index);
}

/// Clamp blend-in/out to the strip length; blend-in gives way first.
pub fn nlastrip_recalculate_blend(strip: &mut NlaStrip) {
    if strip.blendin == 0.0 && strip.blendout == 0.0 {
        return;
    }
    let strip_len = f64::from(strip.end - strip.start);
    let mut blend_in = f64::from(strip.blendin);
    let mut blend_out = f64::from(strip.blendout);
    let blend_in_max = (strip_len - blend_out).max(0.0);
    blend_in = blend_in.clamp(0.0, blend_in_max);
    blend_out = blend_out.clamp(0.0, strip_len - blend_in);
    strip.blendin = blend_in as f32;
    strip.blendout = blend_out as f32;
}

// ---- Animated (control-curve) strips ----

pub fn nlatrack_has_animated_strips(track: &NlaTrack) -> bool {
    track.strips.iter().any(|s| !s.fcurves.is_empty())
}

pub fn nlatracks_have_animated_strips(tracks: &[NlaTrack]) -> bool {
    tracks.iter().any(nlatrack_has_animated_strips)
}

/// Ensure control F-curves exist for the user-controlled properties.
/// `default_key` supplies (auto-smoothing is not modelled) the seeded
/// influence key value handling; the key sits at the strip start.
pub fn nlastrip_validate_fcurves(strip: &mut NlaStrip) {
    if strip.flag & NLASTRIP_FLAG_USR_INFLUENCE != 0
        && !strip.fcurves.iter().any(|f| f.rna_path == "influence" && f.array_index == 0)
    {
        strip.fcurves.push(FCurve {
            rna_path: "influence".to_string(),
            array_index: 0,
            flag: FCURVE_VISIBLE | FCURVE_SELECTED,
            keys: vec![(strip.start, strip.influence)],
        });
    }
    if strip.flag & NLASTRIP_FLAG_USR_TIME != 0
        && !strip.fcurves.iter().any(|f| f.rna_path == "strip_time" && f.array_index == 0)
    {
        strip.fcurves.push(FCurve {
            rna_path: "strip_time".to_string(),
            array_index: 0,
            flag: FCURVE_VISIBLE | FCURVE_SELECTED,
            keys: Vec::new(),
        });
    }
}

/// Remove a control curve by path, clearing the matching user flag.
pub fn nlastrip_controlcurve_remove(strip: &mut NlaStrip, rna_path: &str) -> bool {
    match rna_path {
        "strip_time" => strip.flag &= !NLASTRIP_FLAG_USR_TIME,
        "influence" => strip.flag &= !NLASTRIP_FLAG_USR_INFLUENCE,
        _ => return false,
    }
    strip.fcurves.retain(|f| f.rna_path != rna_path);
    true
}

/// Whether a property of an NLA strip can carry control curves
/// (matched by name; upstream compares RNA property pointers).
pub fn nlastrip_has_curves_for_property(is_nla_strip: bool, property_name: &str) -> bool {
    is_nla_strip && matches!(property_name, "influence" | "strip_time")
}

// ---- Validation ----

/// Give a strip a default name if needed and make it unique across the
/// top-level strips of all tracks.
pub fn nlastrip_validate_name(adt: &mut AnimData, strip_id: u64) {
    let Some(strip) = adt.find_strip(strip_id) else { return };
    let default_name = if strip.name.is_empty() {
        Some(match strip.strip_type {
            NLASTRIP_TYPE_CLIP => strip
                .act
                .as_ref()
                .map_or_else(|| "<No Action>".to_string(), |a| a.name.clone()),
            NLASTRIP_TYPE_TRANSITION => "Transition".to_string(),
            NLASTRIP_TYPE_META => "Meta".to_string(),
            _ => "NLA Strip".to_string(),
        })
    } else {
        None
    };
    let taken: Vec<String> = adt
        .nla_tracks
        .iter()
        .flat_map(|t| t.strips.iter())
        .filter(|s| s.id != strip_id)
        .map(|s| s.name.clone())
        .collect();
    if let Some(strip) = adt.find_strip_mut(strip_id) {
        if let Some(name) = default_name {
            strip.name = name;
        }
        strip.name = uniquename(&strip.name.clone(), &taken);
    }
}

/// Endpoint overlaps of `strip` against one neighbouring track:
/// (end frame overlapping the strip start, start frame overlapping the
/// strip end), each only when that neighbour strip is not part of a
/// continuous island on the relevant side.
fn nlastrip_get_endpoint_overlaps(
    strip: &NlaStrip,
    track: &NlaTrack,
) -> (Option<f32>, Option<f32>) {
    let mut start = None;
    let mut end = None;
    for (i, nls) in track.strips.iter().enumerate() {
        if nls.start <= strip.start && nls.end >= strip.end {
            return (None, None);
        }
        if nls.end < strip.start {
            continue;
        }
        if nls.start > strip.end {
            break;
        }
        let next = track.strips.get(i + 1);
        if next.is_none_or(|n| !is_eqf(n.start, nls.end))
            && nls.end > strip.start
            && nls.end < strip.end
        {
            start = Some(nls.end);
        }
        let prev = if i == 0 { None } else { track.strips.get(i - 1) };
        if prev.is_none_or(|p| !is_eqf(p.end, nls.start))
            && nls.start < strip.end
            && nls.start > strip.start
        {
            end = Some(nls.start);
        }
    }
    (start, end)
}

fn nlastrip_validate_autoblends(tracks: &mut [NlaTrack], track_index: usize, strip_index: usize) {
    if tracks.len() < 2 {
        return;
    }
    if tracks[track_index].strips[strip_index].flag & NLASTRIP_FLAG_AUTO_BLENDS == 0 {
        return;
    }
    let strip = tracks[track_index].strips[strip_index].clone();
    let (ps, pe) = if track_index > 0 {
        nlastrip_get_endpoint_overlaps(&strip, &tracks[track_index - 1])
    } else {
        (None, None)
    };
    let (ns, ne) = if track_index + 1 < tracks.len() {
        nlastrip_get_endpoint_overlaps(&strip, &tracks[track_index + 1])
    } else {
        (None, None)
    };
    let prev_end = if strip_index == 0 {
        None
    } else {
        Some(tracks[track_index].strips[strip_index - 1].end)
    };
    let next_start = tracks[track_index].strips.get(strip_index + 1).map(|s| s.start);
    let target = &mut tracks[track_index].strips[strip_index];
    if (ps.is_some() || ns.is_some()) && prev_end.is_none_or(|e| !is_eqf(e, target.start)) {
        let overlap_end = match (ps, ns) {
            (Some(p), Some(n)) if p > n => p,
            (Some(p), _) => p,
            (_, Some(n)) => n,
            _ => unreachable!(),
        };
        target.blendin = overlap_end - target.start;
    } else {
        target.blendin = 0.0;
    }
    if (pe.is_some() || ne.is_some()) && next_start.is_none_or(|s| !is_eqf(s, target.end)) {
        let overlap_start = match (pe, ne) {
            (Some(p), Some(n)) if p > n => p,
            (Some(p), _) => p,
            (_, Some(n)) => n,
            _ => unreachable!(),
        };
        target.blendout = target.end - overlap_start;
    } else {
        target.blendout = 0.0;
    }
}

/// Snap a transition strip to its neighbours; remove it if it no longer
/// fits. Returns false when the strip was removed.
fn nlastrip_validate_transition_start_end(strips: &mut Vec<NlaStrip>, index: usize) -> bool {
    if strips[index].strip_type != NLASTRIP_TYPE_TRANSITION {
        return true;
    }
    if index > 0 {
        strips[index].start = strips[index - 1].end;
    }
    if index + 1 < strips.len() {
        strips[index].end = strips[index + 1].start;
    }
    if strips[index].start >= strips[index].end || index == 0 || index + 1 >= strips.len() {
        strips.remove(index);
        return false;
    }
    true
}

/// Validate transitions, auto-blends and blend clamps across the stack.
pub fn nla_validate_state(adt: &mut AnimData) {
    for track_index in 0..adt.nla_tracks.len() {
        let mut strip_index = 0;
        while strip_index < adt.nla_tracks[track_index].strips.len() {
            if !nlastrip_validate_transition_start_end(
                &mut adt.nla_tracks[track_index].strips,
                strip_index,
            ) {
                continue;
            }
            nlastrip_validate_autoblends(&mut adt.nla_tracks, track_index, strip_index);
            nlastrip_recalculate_blend(&mut adt.nla_tracks[track_index].strips[strip_index]);
            strip_index += 1;
        }
    }
}

// ---- Action stash / push-down ----

pub const STASH_TRACK_NAME: &str = "[Action Stash]";

pub fn nla_action_slot_is_stashed(adt: &AnimData, act_id: u64, slot_handle: i32) -> bool {
    adt.nla_tracks
        .iter()
        .filter(|t| t.name.contains(STASH_TRACK_NAME))
        .flat_map(|t| t.strips.iter())
        .any(|s| {
            s.act.as_ref().is_some_and(|a| a.id == act_id)
                && s.action_slot_handle == slot_handle
        })
}

/// Stash the current action on a muted, protected track at the bottom
/// of the stash group.
pub fn nla_action_stash(adt: &mut AnimData, is_liboverride: bool) -> bool {
    let Some(act) = adt.action.clone() else { return false };
    if nla_action_slot_is_stashed(adt, act.id, adt.slot_handle) {
        return false;
    }
    let prev_stash = adt
        .nla_tracks
        .iter()
        .rev()
        .find(|t| t.name.contains(STASH_TRACK_NAME))
        .map(|t| t.id);
    let track_id = nlatrack_new_after(&mut adt.nla_tracks, prev_stash, is_liboverride);
    nlatrack_set_active(&mut adt.nla_tracks, Some(track_id));
    if prev_stash.is_none() {
        // First stash track goes to the very bottom of the stack.
        if let Some(pos) = adt.nla_tracks.iter().position(|t| t.id == track_id) {
            let track = adt.nla_tracks.remove(pos);
            adt.nla_tracks.insert(0, track);
        }
    }
    let taken: Vec<String> = adt
        .nla_tracks
        .iter()
        .filter(|t| t.id != track_id)
        .map(|t| t.name.clone())
        .collect();
    if let Some(track) = adt.nla_tracks.iter_mut().find(|t| t.id == track_id) {
        track.name = uniquename(STASH_TRACK_NAME, &taken);
    }
    let Some(mut strip) = nlastrip_new_for_slot(Some(&act), adt.slot_handle) else {
        return false;
    };
    strip.flag &= !(NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_ACTIVE);
    strip.flag |= NLASTRIP_FLAG_SYNC_LENGTH;
    let strip_id = strip.id;
    if let Some(track) = adt.nla_tracks.iter_mut().find(|t| t.id == track_id) {
        let _ = nlatrack_add_strip(track, strip, is_liboverride);
        track.flag |= NLATRACK_MUTED | NLATRACK_PROTECTED;
    }
    nlastrip_validate_name(adt, strip_id);
    true
}

/// Push the current action down onto the NLA stack and unassign it,
/// carrying the action blending settings onto the strip.
pub fn nla_action_pushdown(adt: &mut AnimData, is_liboverride: bool) {
    if adt.action.is_none() {
        return;
    }
    let Some(strip_id) = nlastack_add_strip(adt, is_liboverride) else { return };
    adt.action = None;
    let (blendmode, influence, extendmode) =
        (adt.act_blendmode, adt.act_influence, adt.act_extendmode);
    if let Some(strip) = adt.find_strip_mut(strip_id) {
        strip.blendmode = blendmode;
        strip.influence = influence;
        strip.extendmode = extendmode;
        if influence < 1.0 {
            strip.flag |= NLASTRIP_FLAG_USR_INFLUENCE;
            nlastrip_validate_fcurves(strip);
        }
    }
    nlastrip_set_active(adt, Some(strip_id));
}

// ---- Tweak mode ----

fn nla_tweakmode_find_active(tracks: &[NlaTrack]) -> (Option<u64>, Option<u64>) {
    let mut active_track = None;
    let mut active_strip = None;
    for track in tracks {
        if track.flag & NLATRACK_ACTIVE != 0 {
            active_track = Some(track.id);
            active_strip = nlastrip_find_active(track);
            break;
        }
    }
    if active_track.is_none() {
        for track in tracks.iter().rev() {
            if track.flag & NLATRACK_SELECTED != 0 {
                active_track = Some(track.id);
                active_strip = nlastrip_find_active(track);
                break;
            }
        }
    }
    if let Some(track_id) = active_track {
        if active_strip.is_none() {
            if let Some(track) = tracks.iter().find(|t| t.id == track_id) {
                active_strip = track
                    .strips
                    .iter()
                    .find(|s| s.flag & (NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_ACTIVE) != 0)
                    .map(|s| s.id);
            }
        }
    }
    (active_track, active_strip)
}

/// Enter tweak mode on the active strip's action.
pub fn nla_tweakmode_enter(adt: &mut AnimData) -> bool {
    if adt.nla_tracks.is_empty() {
        return false;
    }
    if adt.flag & ADT_NLA_EDIT_ON != 0 {
        return true;
    }
    let (active_track, active_strip) = nla_tweakmode_find_active(&adt.nla_tracks);
    let (Some(track_id), Some(strip_id)) = (active_track, active_strip) else {
        return false;
    };
    let Some(strip_action) = adt.find_strip(strip_id).and_then(|s| s.act.clone()) else {
        return false;
    };
    let strip_slot = adt.find_strip(strip_id).map_or(0, |s| s.action_slot_handle);
    for track in &mut adt.nla_tracks {
        for strip in &mut track.strips {
            if strip.act.as_ref().is_some_and(|a| a.id == strip_action.id) {
                strip.flag |= NLASTRIP_FLAG_TWEAKUSER;
            } else {
                strip.flag &= !NLASTRIP_FLAG_TWEAKUSER;
            }
        }
    }
    if let Some(strip) = adt.find_strip_mut(strip_id) {
        strip.flag &= !NLASTRIP_FLAG_TWEAKUSER;
    }
    let track_pos = adt.nla_tracks.iter().position(|t| t.id == track_id).unwrap_or(0);
    adt.nla_tracks[track_pos].flag |= NLATRACK_DISABLED;
    if adt.flag & ADT_NLA_EVAL_UPPER_TRACKS == 0 {
        for track in &mut adt.nla_tracks[track_pos + 1..] {
            track.flag |= NLATRACK_DISABLED;
        }
    }
    adt.tmpact = adt.action.take();
    adt.tmp_slot_handle = adt.slot_handle;
    adt.action = Some(strip_action);
    adt.slot_handle = strip_slot;
    adt.act_track_id = Some(track_id);
    adt.act_strip_id = Some(strip_id);
    adt.flag |= ADT_NLA_EDIT_ON;
    true
}

pub fn is_nla_in_tweakmode(adt: &AnimData) -> bool {
    adt.flag & ADT_NLA_EDIT_ON != 0
}

fn nla_tweakmode_exit_sync_strip_lengths(adt: &mut AnimData) {
    let Some(active_id) = adt.act_strip_id else { return };
    let Some(active) = adt.find_strip(active_id).cloned() else { return };
    let Some(act) = active.act.clone() else { return };
    // Prefer the live action's range when it is the tweaked one.
    let frame_range = adt
        .action
        .as_ref()
        .filter(|a| a.id == act.id)
        .map_or(act.frame_range, |a| a.frame_range);
    for track in &mut adt.nla_tracks {
        for index in 0..track.strips.len() {
            let strip = &track.strips[index];
            let sync = strip.flag & NLASTRIP_FLAG_SYNC_LENGTH != 0
                && strip.act.as_ref().is_some_and(|a| a.id == act.id);
            if sync {
                nlastrip_recalculate_bounds_sync_action(&mut track.strips, index, frame_range);
            }
        }
    }
}

pub fn nla_tweakmode_clear_flags(adt: &mut AnimData) {
    for track in &mut adt.nla_tracks {
        track.flag &= !NLATRACK_DISABLED;
        for strip in &mut track.strips {
            strip.flag &= !NLASTRIP_FLAG_TWEAKUSER;
        }
    }
    adt.flag &= !ADT_NLA_EDIT_ON;
}

fn nla_tweakmode_exit_nofollowptr(adt: &mut AnimData) {
    nla_tweakmode_clear_flags(adt);
    adt.action = adt.tmpact.take();
    adt.slot_handle = adt.tmp_slot_handle;
    adt.tmp_slot_handle = -1;
    adt.act_track_id = None;
    adt.act_strip_id = None;
}

/// Exit tweak mode without following pointers (blend-read path).
pub fn nla_tweakmode_exit_nofollowptr_pub(adt: &mut AnimData) {
    if is_nla_in_tweakmode(adt) {
        nla_tweakmode_exit_nofollowptr(adt);
    }
}

/// Exit tweak mode, syncing strip lengths first.
pub fn nla_tweakmode_exit(adt: &mut AnimData) {
    if !is_nla_in_tweakmode(adt) {
        return;
    }
    // A slot created while tweaking is assigned back to the strip.
    if let (Some(strip_id), true) = (adt.act_strip_id, adt.action.is_some()) {
        let slot = adt.slot_handle;
        if let Some(strip) = adt.find_strip_mut(strip_id) {
            if strip.action_slot_handle != slot {
                strip.action_slot_handle = slot;
            }
        }
    }
    nla_tweakmode_exit_sync_strip_lengths(adt);
    nla_tweakmode_exit_nofollowptr(adt);
}

/// Post-process after a library override is created: repair or leave
/// tweak mode so the active pointers match the (possibly new) stack.
pub fn nla_liboverride_post_process(adt: &mut AnimData) {
    let tweak = is_nla_in_tweakmode(adt);
    if adt.nla_tracks.is_empty() {
        if tweak {
            nla_tweakmode_exit(adt);
        }
        return;
    }
    if !tweak {
        return;
    }
    let (track, strip) = nla_tweakmode_find_active(&adt.nla_tracks);
    adt.act_track_id = track;
    adt.act_strip_id = strip;
    if track.is_none() || strip.is_none() {
        nla_tweakmode_exit(adt);
    }
}

// ---- Iteration / debug ----

/// Visit every strip (recursing into metas); false stops the walk.
pub fn foreach_strip_adt(adt: &mut AnimData, callback: &mut dyn FnMut(&mut NlaStrip) -> bool) -> bool {
    for track in &mut adt.nla_tracks {
        for strip in &mut track.strips {
            if !strip.visit(callback) {
                return false;
            }
        }
    }
    true
}

/// Human-readable dump of NLA flags (upstream prints to stdout).
pub fn nla_debug_print_flags(adt: Option<&AnimData>, owner_name: Option<&str>) -> String {
    let mut out = String::from("NLA state");
    if let Some(name) = owner_name {
        out.push_str(&format!(" for {name}"));
    }
    out.push('\n');
    let Some(adt) = adt else {
        out.push_str("  - ADT is nil!\n");
        return out;
    };
    let adt_flags = [
        (ADT_NLA_SOLO_TRACK, "SOLO_TRACK"),
        (ADT_NLA_EVAL_OFF, "EVAL_OFF"),
        (ADT_NLA_EDIT_ON, "EDIT_ON"),
        (ADT_NLA_EDIT_NOMAP, "EDIT_NOMAP"),
        (ADT_NLA_SKEYS_COLLAPSED, "SKEYS_COLLAPSED"),
        (ADT_NLA_EVAL_UPPER_TRACKS, "EVAL_UPPER_TRACKS"),
    ];
    let names: Vec<&str> = adt_flags
        .iter()
        .filter(|(bit, _)| adt.flag & bit != 0)
        .map(|(_, name)| *name)
        .collect();
    out.push_str(&format!(
        "  - ADT flags: {}\n",
        if names.is_empty() { "-".to_string() } else { names.join(" ") }
    ));
    if adt.nla_tracks.is_empty() {
        out.push_str("  - No tracks\n");
        return out;
    }
    let active_track = adt
        .act_track_id
        .and_then(|id| adt.nla_tracks.iter().find(|t| t.id == id));
    out.push_str(&format!(
        "  - Active track: {} (#{})\n",
        active_track.map_or("-nil-", |t| t.name.as_str()),
        active_track.map_or(0, |t| t.index)
    ));
    out.push_str(&format!(
        "  - Active strip: {}\n",
        adt.act_strip_id
            .and_then(|id| adt.find_strip(id))
            .map_or("-nil-", |s| s.name.as_str())
    ));
    let track_flags = [
        (NLATRACK_ACTIVE, "ACTIVE"),
        (NLATRACK_SELECTED, "SELECTED"),
        (NLATRACK_MUTED, "MUTED"),
        (NLATRACK_SOLO, "SOLO"),
        (NLATRACK_PROTECTED, "PROTECTED"),
        (NLATRACK_DISABLED, "DISABLED"),
        (NLATRACK_TEMPORARILY_ADDED, "TEMPORARILY_ADDED"),
        (NLATRACK_OVERRIDELIBRARY_LOCAL, "OVERRIDELIBRARY_LOCAL"),
    ];
    let strip_flags = [
        (NLASTRIP_FLAG_ACTIVE, "ACTIVE"),
        (NLASTRIP_FLAG_SELECT, "SELECT"),
        (NLASTRIP_FLAG_TWEAKUSER, "TWEAKUSER"),
        (NLASTRIP_FLAG_USR_INFLUENCE, "USR_INFLUENCE"),
        (NLASTRIP_FLAG_USR_TIME, "USR_TIME"),
        (NLASTRIP_FLAG_USR_TIME_CYCLIC, "USR_TIME_CYCLIC"),
        (NLASTRIP_FLAG_SYNC_LENGTH, "SYNC_LENGTH"),
        (NLASTRIP_FLAG_AUTO_BLENDS, "AUTO_BLENDS"),
        (NLASTRIP_FLAG_REVERSE, "REVERSE"),
        (NLASTRIP_FLAG_MUTED, "MUTED"),
        (NLASTRIP_FLAG_INVALID_LOCATION, "INVALID_LOCATION"),
        (NLASTRIP_FLAG_NO_TIME_MAP, "NO_TIME_MAP"),
        (NLASTRIP_FLAG_TEMP_META, "TEMP_META"),
        (NLASTRIP_FLAG_EDIT_TOUCHED, "EDIT_TOUCHED"),
    ];
    for track in &adt.nla_tracks {
        let names: Vec<&str> = track_flags
            .iter()
            .filter(|(bit, _)| track.flag & bit != 0)
            .map(|(_, name)| *name)
            .collect();
        out.push_str(&format!("  - Track #{} {}: {}\n", track.index, track.name, names.join(" ")));
        for strip in &track.strips {
            let names: Vec<&str> = strip_flags
                .iter()
                .filter(|(bit, _)| strip.flag & bit != 0)
                .map(|(_, name)| *name)
                .collect();
            out.push_str(&format!("    - Strip {}: {}\n", strip.name, names.join(" ")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(start: f32, end: f32) -> NlaStrip {
        NlaStrip::new_clip(start, end)
    }

    #[test]
    fn track_insert_head_tail_names() {
        let mut tracks = Vec::new();
        let b = nlatrack_new_tail(&mut tracks, false);
        let a = nlatrack_new_tail(&mut tracks, false);
        assert_eq!(tracks[0].id, b);
        assert_eq!(tracks[1].id, a);
        assert_ne!(tracks[0].name, tracks[1].name);
        let c = nlatrack_new_head(&mut tracks, false);
        assert_eq!(tracks[0].id, c);
        nlatrack_remove_and_free(&mut tracks, c);
        assert_eq!(tracks.len(), 2);
    }

    #[test]
    fn time_mapping_round_trip_and_repeat() {
        let mut strip = clip(10.0, 30.0);
        strip.actstart = 1.0;
        strip.actend = 11.0;
        strip.repeat = 2.0;
        assert_eq!(nlastrip_get_frame(&mut strip, 1.0, NLATIME_CONVERT_MAP), 10.0);
        assert_eq!(nlastrip_get_frame(&mut strip, 10.0, NLATIME_CONVERT_UNMAP), 1.0);
        // Second repeat evaluates back into the action range.
        assert_eq!(nlastrip_get_frame(&mut strip, 25.0, NLATIME_CONVERT_EVAL), 6.0);
        // Whole repeats: the strip end maps to the action end, no snap-back.
        assert_eq!(nlastrip_get_frame(&mut strip, 30.0, NLATIME_CONVERT_EVAL), 11.0);
        strip.flag |= NLASTRIP_FLAG_REVERSE;
        assert_eq!(nlastrip_get_frame(&mut strip, 30.0, NLATIME_CONVERT_EVAL), 1.0);
    }

    #[test]
    fn has_space_add_and_sort() {
        let mut strips = vec![clip(10.0, 20.0)];
        assert!(!nlastrips_add_strip(&mut strips, Some(clip(15.0, 25.0))));
        assert!(nlastrips_add_strip(&mut strips, Some(clip(0.0, 10.0))));
        assert_eq!(strips[0].start, 0.0);
        let mut unsorted = vec![clip(30.0, 40.0), clip(0.0, 5.0)];
        nlastrips_sort_strips(&mut unsorted);
        assert_eq!(unsorted[0].start, 0.0);
    }

    #[test]
    fn metas_round_trip_and_flush() {
        let mut a = clip(0.0, 10.0);
        a.flag |= NLASTRIP_FLAG_SELECT;
        let mut b = clip(10.0, 20.0);
        b.flag |= NLASTRIP_FLAG_SELECT;
        let mut strips = vec![a, b, clip(30.0, 40.0)];
        nlastrips_make_metas(&mut strips, false);
        assert_eq!(strips.len(), 2);
        assert_eq!(strips[0].strip_type, NLASTRIP_TYPE_META);
        assert_eq!(strips[0].strips.len(), 2);
        strips[0].start = 5.0;
        strips[0].end = 25.0;
        nlameta_flush_transforms(&mut strips[0]);
        assert_eq!(strips[0].strips[0].start, 5.0);
        assert_eq!(strips[0].strips[1].end, 25.0);
        nlastrips_clear_metas(&mut strips, false, false);
        assert_eq!(strips.len(), 3);
    }

    #[test]
    fn blend_and_bounds() {
        let mut strip = clip(1.0, 10.0);
        strip.blendin = 4.0;
        strip.blendout = 5.0;
        strip.end = 7.0;
        nlastrip_recalculate_blend(&mut strip);
        assert_eq!((strip.blendin, strip.blendout), (1.0, 5.0));

        let mut strips = vec![clip(0.0, 10.0), clip(10.0, 20.0)];
        strips[0].scale = 2.0;
        strips[0].actstart = 0.0;
        strips[0].actend = 10.0;
        nlastrip_recalculate_bounds(&mut strips, 0);
        assert_eq!(strips[0].end, 20.0);
        // Neighbour shifted out of the way by the overlap amount.
        assert_eq!(strips[1].start, 20.0);
    }

    #[test]
    fn stash_pushdown_and_tweak() {
        let act = ActionRef::new(42, "Walk", (1.0, 21.0));
        let mut adt = AnimData { action: Some(act), act_influence: 1.0, ..Default::default() };
        assert!(nla_action_stash(&mut adt, false));
        assert!(!nla_action_stash(&mut adt, false));
        assert_eq!(adt.nla_tracks[0].name, STASH_TRACK_NAME);
        assert!(adt.nla_tracks[0].flag & NLATRACK_MUTED != 0);

        nla_action_pushdown(&mut adt, false);
        assert!(adt.action.is_none());
        let strip_id = adt.nla_tracks.last().unwrap().strips[0].id;
        nlastrip_set_active(&mut adt, Some(strip_id));
        let track_id = adt.nla_tracks.last().unwrap().id;
        nlatrack_set_active(&mut adt.nla_tracks, Some(track_id));
        assert!(nla_tweakmode_enter(&mut adt));
        assert!(is_nla_in_tweakmode(&adt));
        assert_eq!(adt.action.as_ref().unwrap().id, 42);
        nla_tweakmode_exit(&mut adt);
        assert!(!is_nla_in_tweakmode(&adt));
        assert!(adt.action.is_none());
    }

    #[test]
    fn validate_state_removes_bad_transition() {
        let mut adt = AnimData::default();
        let mut track = nlatrack_new();
        track.strips = vec![clip(0.0, 10.0)];
        let mut transition = clip(10.0, 10.0);
        transition.strip_type = NLASTRIP_TYPE_TRANSITION;
        track.strips.push(transition);
        adt.nla_tracks.push(track);
        nla_validate_state(&mut adt);
        assert_eq!(adt.nla_tracks[0].strips.len(), 1);
    }

    #[test]
    fn solo_and_enabled() {
        let mut adt = AnimData::default();
        let t1 = nlatrack_new_tail(&mut adt.nla_tracks, false);
        let _t2 = nlatrack_new_tail(&mut adt.nla_tracks, false);
        nlatrack_solo_toggle(&mut adt, Some(t1));
        assert!(nlatrack_is_enabled(&adt, &adt.nla_tracks[0]));
        assert!(!nlatrack_is_enabled(&adt, &adt.nla_tracks[1]));
        nlatrack_solo_toggle(&mut adt, Some(t1));
        assert!(nlatrack_is_enabled(&adt, &adt.nla_tracks[1]));
    }
}
