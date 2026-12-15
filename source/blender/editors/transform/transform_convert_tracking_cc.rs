//! Rust equivalent of Blender `transform_convert_tracking.cc`: convert
//! selected movie-clip tracking markers / pattern & search corners / plane
//! track corners into transform data, flush results back (including the
//! alt-transform offset mode that moves all markers of a track), and cancel
//! by restoring marker flags. DNA structs are local stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_tracking.cc";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial: depsgraph tagging and clip-editor update reduced to returned update flags";

pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_INDIVIDUAL_SCALE: u32 = 1 << 4;
pub const SELECT: u32 = 1 << 0;
pub const TRACK_SELECT: u32 = 1 << 0;
pub const TRACK_LOCKED: u32 = 1 << 1;
pub const MARKER_DISABLED: u32 = 1 << 1;
pub const MARKER_TRACKED: u32 = 1 << 2;
pub const PLANE_MARKER_TRACKED: u32 = 1 << 0;
pub const T_ALT_TRANSFORM: u32 = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TrackArea {
    Point = 0,
    Pat = 1,
    Search = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TransDataTrackingMode {
    Tracks = 0,
    PlaneTracks = 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Translation,
    Rotation,
    Resize,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState {
    Running,
    Confirm,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Marker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub flag: u32,
    pub framenr: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub flag: u32,
    pub pat_flag: u32,
    pub search_flag: u32,
    pub offset: [f32; 2],
    pub markers: Vec<Marker>,
    pub view_selected: bool,
}
impl Track {
    pub fn marker_at(&mut self, framenr: i32) -> &mut Marker {
        if let Some(i) = self.markers.iter().position(|m| m.framenr == framenr) {
            return &mut self.markers[i];
        }
        // Ensure: interpolate-free fallback copies the nearest marker.
        let mut m = self
            .markers
            .iter()
            .min_by_key(|m| (m.framenr - framenr).abs())
            .copied()
            .unwrap_or_default();
        m.framenr = framenr;
        self.markers.push(m);
        self.markers.sort_by_key(|m| m.framenr);
        let i = self.markers.iter().position(|m| m.framenr == framenr).unwrap();
        &mut self.markers[i]
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PlaneMarker {
    pub corners: [[f32; 2]; 4],
    pub flag: u32,
    pub framenr: i32,
}
#[derive(Clone, Debug, Default)]
pub struct PlaneTrack {
    pub markers: Vec<PlaneMarker>,
    pub view_selected: bool,
}
impl PlaneTrack {
    pub fn marker_at(&mut self, framenr: i32) -> &mut PlaneMarker {
        if let Some(i) = self.markers.iter().position(|m| m.framenr == framenr) {
            return &mut self.markers[i];
        }
        let mut m = self.markers.first().copied().unwrap_or_default();
        m.framenr = framenr;
        self.markers.push(m);
        let i = self.markers.len() - 1;
        &mut self.markers[i]
    }
}

/// Where a transform element writes back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    TrackOffset { track: usize },
    MarkerPos { track: usize },
    PatternCorner { track: usize, corner: usize },
    SearchMin { track: usize },
    SearchMax { track: usize },
    PlaneCorner { plane_track: usize, corner: usize },
}

#[derive(Clone, Debug)]
pub struct TransDataTracking {
    pub mode: TransDataTrackingMode,
    pub flag: u32,
    pub area: TrackArea,
    pub has_relative: bool,
    pub soffset: [f32; 2],
    pub srelative: [f32; 2],
    pub offset: [f32; 2],
    /// Snapshot of all marker positions for alt-transform translation.
    pub smarkers: Option<Vec<[f32; 2]>>,
    pub framenr: i32,
    pub target: Target,
}
#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    /// Aspect-scaled working location (z = 0).
    pub loc: [f32; 3],
    pub iloc: [f32; 3],
    pub center: [f32; 3],
}
#[derive(Clone, Debug, Default)]
pub struct TrackingTransData {
    pub data: Vec<TransData>,
    pub custom: Vec<TransDataTracking>,
}

fn push_element(
    out: &mut TrackingTransData,
    counting_only: bool,
    count: &mut usize,
    marker_pos: [f32; 2],
    loc: [f32; 2],
    rel: Option<[f32; 2]>,
    off: Option<[f32; 2]>,
    aspect: [f32; 2],
    tdt: TransDataTracking,
) {
    if counting_only {
        *count += 1;
        return;
    }
    let anchor = tdt.area == TrackArea::Point && off.is_some();
    let mut td_loc = if anchor {
        let r = rel.unwrap_or([0.0; 2]);
        [r[0] * aspect[0], r[1] * aspect[1], 0.0]
    } else {
        [loc[0] * aspect[0], loc[1] * aspect[1], 0.0]
    };
    if let Some(r) = rel {
        if !anchor {
            td_loc[0] += r[0] * aspect[0];
            td_loc[1] += r[1] * aspect[1];
        }
    }
    out.data.push(TransData {
        flag: TD_SELECTED | TD_INDIVIDUAL_SCALE,
        loc: td_loc,
        iloc: td_loc,
        center: [marker_pos[0] * aspect[0], marker_pos[1] * aspect[1], 0.0],
    });
    out.custom.push(tdt);
}

fn base_tdt(mode: TransDataTrackingMode, flag: u32, framenr: i32, area: TrackArea, target: Target) -> TransDataTracking {
    TransDataTracking {
        mode,
        flag,
        area,
        has_relative: false,
        soffset: [0.0; 2],
        srelative: [0.0; 2],
        offset: [0.0; 2],
        smarkers: None,
        framenr,
        target,
    }
}

/// Build transform elements for one track (offset anchor, point, pattern
/// corners, search corners depending on selection flags). When
/// `counting_only`, only counts — the upstream two-pass pattern.
pub fn track_to_trans_data(
    track_idx: usize,
    track: &mut Track,
    framenr: i32,
    aspect: [f32; 2],
    out: &mut TrackingTransData,
    counting_only: bool,
) -> usize {
    let mut count = 0usize;
    let marker = *track.marker_at(framenr);
    let offset = track.offset;
    // Anchor element for the track offset (relative to marker pos).
    {
        let mut tdt = base_tdt(TransDataTrackingMode::Tracks, marker.flag, marker.framenr, TrackArea::Point, Target::TrackOffset { track: track_idx });
        tdt.has_relative = true;
        tdt.srelative = marker.pos;
        tdt.soffset = offset;
        tdt.offset = offset;
        push_element(out, counting_only, &mut count, marker.pos, offset, Some(marker.pos), Some(offset), aspect, tdt);
    }
    if track.flag & SELECT != 0 {
        let tdt = base_tdt(TransDataTrackingMode::Tracks, marker.flag, marker.framenr, TrackArea::Point, Target::MarkerPos { track: track_idx });
        push_element(out, counting_only, &mut count, marker.pos, marker.pos, None, None, aspect, tdt);
    }
    if track.pat_flag & SELECT != 0 {
        for (a, corner) in marker.pattern_corners.iter().enumerate() {
            let loc = [marker.pos[0] + corner[0], marker.pos[1] + corner[1]];
            let mut tdt = base_tdt(TransDataTrackingMode::Tracks, marker.flag, marker.framenr, TrackArea::Pat, Target::PatternCorner { track: track_idx, corner: a });
            tdt.has_relative = true;
            tdt.srelative = marker.pos;
            push_element(out, counting_only, &mut count, marker.pos, loc, Some(marker.pos), None, aspect, tdt);
        }
    }
    if track.search_flag & SELECT != 0 {
        for (loc, target) in [
            (marker.search_min, Target::SearchMin { track: track_idx }),
            (marker.search_max, Target::SearchMax { track: track_idx }),
        ] {
            let abs = [marker.pos[0] + loc[0], marker.pos[1] + loc[1]];
            let mut tdt = base_tdt(TransDataTrackingMode::Tracks, marker.flag, marker.framenr, TrackArea::Search, target);
            tdt.has_relative = true;
            tdt.srelative = marker.pos;
            push_element(out, counting_only, &mut count, marker.pos, abs, Some(marker.pos), None, aspect, tdt);
        }
    }
    if !counting_only {
        let m = track.marker_at(framenr);
        m.flag &= !(MARKER_DISABLED | MARKER_TRACKED);
    }
    count
}

pub fn track_to_trans_data_if_needed(
    track_idx: usize,
    track: &mut Track,
    framenr: i32,
    aspect: [f32; 2],
    out: &mut TrackingTransData,
    counting_only: bool,
) -> usize {
    if !track.view_selected || track.flag & TRACK_LOCKED != 0 {
        return 0;
    }
    track_to_trans_data(track_idx, track, framenr, aspect, out, counting_only)
}

pub fn plane_track_to_trans_data(
    plane_idx: usize,
    plane_track: &mut PlaneTrack,
    framenr: i32,
    aspect: [f32; 2],
    out: &mut TrackingTransData,
    counting_only: bool,
) -> usize {
    let mut count = 0usize;
    let marker = *plane_track.marker_at(framenr);
    for (i, corner) in marker.corners.iter().enumerate() {
        let tdt = base_tdt(
            TransDataTrackingMode::PlaneTracks,
            marker.flag,
            marker.framenr,
            TrackArea::Point,
            Target::PlaneCorner { plane_track: plane_idx, corner: i },
        );
        // Plane corners: center is the corner itself.
        if counting_only {
            count += 1;
        } else {
            let loc = [corner[0] * aspect[0], corner[1] * aspect[1], 0.0];
            out.data.push(TransData { flag: TD_SELECTED, loc, iloc: loc, center: loc });
            out.custom.push(tdt);
        }
    }
    if !counting_only {
        plane_track.marker_at(framenr).flag &= !PLANE_MARKER_TRACKED;
    }
    count
}

pub fn plane_track_to_trans_data_if_needed(
    plane_idx: usize,
    plane_track: &mut PlaneTrack,
    framenr: i32,
    aspect: [f32; 2],
    out: &mut TrackingTransData,
    counting_only: bool,
) -> usize {
    if !plane_track.view_selected {
        return 0;
    }
    plane_track_to_trans_data(plane_idx, plane_track, framenr, aspect, out, counting_only)
}

/// Two-pass creation over all tracks/plane tracks; empty when clip has no
/// size or nothing is selected.
pub fn create_trans_tracking_data(
    tracks: &mut [Track],
    plane_tracks: &mut [PlaneTrack],
    framenr: i32,
    aspect: [f32; 2],
    clip_size: [i32; 2],
) -> TrackingTransData {
    let mut out = TrackingTransData::default();
    if clip_size[0] == 0 || clip_size[1] == 0 {
        return out;
    }
    let mut total = 0usize;
    for (i, track) in tracks.iter_mut().enumerate() {
        total += track_to_trans_data_if_needed(i, track, framenr, aspect, &mut out, true);
    }
    for (i, pt) in plane_tracks.iter_mut().enumerate() {
        total += plane_track_to_trans_data_if_needed(i, pt, framenr, aspect, &mut out, true);
    }
    if total == 0 {
        return out;
    }
    out.data.reserve(total);
    out.custom.reserve(total);
    for (i, track) in tracks.iter_mut().enumerate() {
        track_to_trans_data_if_needed(i, track, framenr, aspect, &mut out, false);
    }
    for (i, pt) in plane_tracks.iter_mut().enumerate() {
        plane_track_to_trans_data_if_needed(i, pt, framenr, aspect, &mut out, false);
    }
    out
}

pub fn trans_data_tracking_free(out: &mut TrackingTransData) {
    for tdt in out.custom.iter_mut() {
        tdt.smarkers = None;
    }
    out.data.clear();
    out.custom.clear();
}

/// Cancel: restore saved marker/plane-marker flags.
pub fn cancel_trans_tracking(out: &TrackingTransData, tracks: &mut [Track], plane_tracks: &mut [PlaneTrack]) {
    for tdt in &out.custom {
        match tdt.target {
            Target::PlaneCorner { plane_track, .. } => {
                if let Some(pt) = plane_tracks.get_mut(plane_track) {
                    if let Some(m) = pt.markers.iter_mut().find(|m| m.framenr == tdt.framenr) {
                        m.flag = tdt.flag;
                    }
                }
            }
            Target::TrackOffset { track }
            | Target::MarkerPos { track }
            | Target::PatternCorner { track, .. }
            | Target::SearchMin { track }
            | Target::SearchMax { track } => {
                if let Some(tr) = tracks.get_mut(track) {
                    if let Some(m) = tr.markers.iter_mut().find(|m| m.framenr == tdt.framenr) {
                        m.flag = tdt.flag;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateFlags {
    pub clip_changed: bool,
    pub recalc: bool,
}

/// Flush working locations back into tracks/plane tracks. Rotation of the
/// search area is ignored; alt-transform translation moves every marker of
/// the track and negates the offset, alt resize skips pattern corners.
pub fn flush_trans_tracking(
    out: &mut TrackingTransData,
    tracks: &mut [Track],
    plane_tracks: &mut [PlaneTrack],
    aspect: [f32; 2],
    mode: TfmMode,
    state: TransState,
    flag: u32,
) -> UpdateFlags {
    if state == TransState::Cancel {
        cancel_trans_tracking(out, tracks, plane_tracks);
        return UpdateFlags { clip_changed: true, recalc: false };
    }
    let alt = flag & T_ALT_TRANSFORM != 0;
    for i in 0..out.data.len() {
        let td = out.data[i];
        let tdt = &mut out.custom[i];
        if mode == TfmMode::Rotation && tdt.area == TrackArea::Search {
            continue;
        }
        let loc2d = [td.loc[0] / aspect[0], td.loc[1] / aspect[1]];
        if alt && mode == TfmMode::Resize && tdt.area == TrackArea::Pat {
            continue;
        }
        if alt && mode == TfmMode::Translation && tdt.area == TrackArea::Point && tdt.has_relative {
            if let Target::TrackOffset { track } = tdt.target {
                if tdt.smarkers.is_none() {
                    tdt.smarkers = Some(tracks[track].markers.iter().map(|m| m.pos).collect());
                }
                let d = [loc2d[0] - tdt.soffset[0] - tdt.srelative[0], loc2d[1] - tdt.soffset[1] - tdt.srelative[1]];
                let d2 = [loc2d[0] - tdt.srelative[0], loc2d[1] - tdt.srelative[1]];
                let snapshot = tdt.smarkers.clone().unwrap();
                for (m, s) in tracks[track].markers.iter_mut().zip(snapshot.iter()) {
                    m.pos = [s[0] + d2[0], s[1] + d2[1]];
                }
                tracks[track].offset = [-d[0], -d[1]];
                continue;
            }
        }
        let mut value = loc2d;
        if tdt.has_relative && tdt.area != TrackArea::Point {
            value = [value[0] - tdt.srelative[0], value[1] - tdt.srelative[1]];
        }
        match tdt.target {
            Target::TrackOffset { track } => {
                if tdt.has_relative {
                    tracks[track].offset = [value[0] - tdt.srelative[0], value[1] - tdt.srelative[1]];
                } else {
                    tracks[track].offset = value;
                }
            }
            Target::MarkerPos { track } => {
                let framenr = tdt.framenr;
                tracks[track].marker_at(framenr).pos = value;
            }
            Target::PatternCorner { track, corner } => {
                let framenr = tdt.framenr;
                tracks[track].marker_at(framenr).pattern_corners[corner] = value;
            }
            Target::SearchMin { track } => {
                let framenr = tdt.framenr;
                tracks[track].marker_at(framenr).search_min = value;
            }
            Target::SearchMax { track } => {
                let framenr = tdt.framenr;
                tracks[track].marker_at(framenr).search_max = value;
            }
            Target::PlaneCorner { plane_track, corner } => {
                let framenr = tdt.framenr;
                plane_tracks[plane_track].marker_at(framenr).corners[corner] = value;
            }
        }
    }
    UpdateFlags { clip_changed: true, recalc: true }
}

pub fn recalc_data_tracking(state: TransState) -> UpdateFlags {
    UpdateFlags { clip_changed: state != TransState::Cancel, recalc: true }
}
pub fn special_aftertrans_update_movieclip() -> UpdateFlags {
    UpdateFlags { clip_changed: true, recalc: true }
}

/// Convert-type table entry for tracking.
pub struct TransConvertTypeInfo {
    pub has_create: bool,
    pub has_flush: bool,
    pub has_recalc: bool,
    pub has_special_aftertrans: bool,
}
pub const TRANS_CONVERT_TRACKING: TransConvertTypeInfo = TransConvertTypeInfo {
    has_create: true,
    has_flush: true,
    has_recalc: true,
    has_special_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_track() -> Track {
        Track {
            flag: SELECT,
            pat_flag: SELECT,
            search_flag: 0,
            offset: [0.01, 0.02],
            markers: vec![Marker {
                pos: [0.5, 0.5],
                pattern_corners: [[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]],
                flag: MARKER_TRACKED,
                framenr: 1,
                ..Default::default()
            }],
            view_selected: true,
        }
    }
    #[test]
    fn create_counts_anchor_point_and_corners() {
        let mut tracks = vec![sample_track()];
        let mut planes: Vec<PlaneTrack> = Vec::new();
        let out = create_trans_tracking_data(&mut tracks, &mut planes, 1, [1.0, 1.0], [1920, 1080]);
        assert_eq!(out.data.len(), 1 + 1 + 4);
        assert_eq!(tracks[0].markers[0].flag & MARKER_TRACKED, 0);
    }
    #[test]
    fn locked_track_skipped_and_empty_clip() {
        let mut tracks = vec![sample_track()];
        tracks[0].flag |= TRACK_LOCKED;
        let out = create_trans_tracking_data(&mut tracks, &mut [], 1, [1.0, 1.0], [0, 0]);
        assert!(out.data.is_empty());
        let out = create_trans_tracking_data(&mut tracks, &mut [], 1, [1.0, 1.0], [100, 100]);
        assert!(out.data.is_empty());
    }
    #[test]
    fn flush_marker_pos_and_cancel_restores_flag() {
        let mut tracks = vec![sample_track()];
        let mut out = create_trans_tracking_data(&mut tracks, &mut [], 1, [2.0, 1.0], [100, 100]);
        // Element 1 is the marker point; move it in aspect space.
        out.data[1].loc = [1.2, 0.6, 0.0];
        flush_trans_tracking(&mut out, &mut tracks, &mut [], [2.0, 1.0], TfmMode::Translation, TransState::Confirm, 0);
        assert!((tracks[0].markers[0].pos[0] - 0.6).abs() < 1e-6);
        assert!((tracks[0].markers[0].pos[1] - 0.6).abs() < 1e-6);
        cancel_trans_tracking(&out, &mut tracks, &mut []);
        assert_eq!(tracks[0].markers[0].flag & MARKER_TRACKED, MARKER_TRACKED);
    }
}
