//! Clip utilities: graph value iteration, deletion, view centring,
//! selection bounding boxes.
//! Original: `source/blender/editors/space_clip/clip_utils.cc` (602 lines).
//! STATUS: written-partial — omitted: RNA/ID deletion side-effects,
//! notifier dispatch, mask spline internals. Logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_utils.cc";
pub const ORIGINAL_LINES: u32 = 602;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h, DNA_tracking_types.h.
pub const SC_LOCK_SELECTION: i32 = 1 << 2;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: i32 = 1 << 15;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: i32 = 1 << 21;
pub const SC_MODE_TRACKING: i16 = 0;
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACK_HIDDEN: i32 = 1 << 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipValueSource { SpeedX = 0, SpeedY = 1, ReprojectionError = 2 }

pub fn clip_graph_value_visible(space_flag: i32, source: ClipValueSource) -> bool {
    match source {
        ClipValueSource::SpeedX | ClipValueSource::SpeedY => space_flag & SC_SHOW_GRAPH_TRACKS_MOTION != 0,
        ClipValueSource::ReprojectionError => space_flag & SC_SHOW_GRAPH_TRACKS_ERROR != 0,
    }
}

#[derive(Clone, Debug)]
pub struct Marker { pub frame: i32, pub pos: [f32; 2], pub flag: i32, pub bundle_error: f32 }
impl Marker { pub fn enabled(&self) -> bool { self.flag & MARKER_DISABLED == 0 } }
#[derive(Clone, Debug)]
pub struct Track {
    pub name: String, pub flag: i32, pub markers: Vec<Marker>,
    pub plane: bool, pub offset: [f32; 2],
}
impl Track {
    pub fn selected(&self) -> bool { self.flag & TRACK_SELECT != 0 }
    pub fn hidden(&self) -> bool { self.flag & TRACK_HIDDEN != 0 }
    pub fn marker_at(&self, frame: i32) -> Option<&Marker> { self.markers.iter().find(|m| m.frame == frame) }
}

/// One graph knot: (scene frame, value).
pub type Knot = (i32, f32);
#[derive(Clone, Debug, PartialEq)]
pub struct Segment { pub knots: Vec<Knot>, pub is_point: bool }

pub fn calculate_reprojection_error_at_marker(marker: &Marker) -> f32 {
    if marker.enabled() { marker.bundle_error.max(0.0) } else { 0.0 }
}

/// Speed values: per-frame delta between consecutive enabled markers,
/// normalised by frame gap; segments break on disabled markers.
pub fn clip_graph_tracking_values_iterate_track_speed_values(
    track: &Track, source: ClipValueSource, frame_offset: i32,
) -> Vec<Segment> {
    let axis = match source { ClipValueSource::SpeedY => 1, _ => 0 };
    let mut segments = Vec::new();
    let mut current: Vec<Knot> = Vec::new();
    let mut prev: Option<&Marker> = None;
    for m in &track.markers {
        if !m.enabled() {
            if !current.is_empty() { segments.push(Segment { knots: std::mem::take(&mut current), is_point: false }); }
            prev = None;
            continue;
        }
        if let Some(p) = prev {
            let gap = (m.frame - p.frame).max(1) as f32;
            let v = (m.pos[axis] - p.pos[axis]) / gap;
            current.push((m.frame + frame_offset, v));
        }
        prev = Some(m);
    }
    if !current.is_empty() {
        let is_point = current.len() == 1;
        segments.push(Segment { knots: current, is_point });
    }
    segments
}

pub fn clip_graph_tracking_values_iterate_track_reprojection_error_values(
    track: &Track, frame_offset: i32,
) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut current: Vec<Knot> = Vec::new();
    for m in &track.markers {
        if !m.enabled() || track.flag & TRACK_HAS_BUNDLE == 0 {
            if !current.is_empty() { segments.push(Segment { knots: std::mem::take(&mut current), is_point: false }); }
            continue;
        }
        current.push((m.frame + frame_offset, calculate_reprojection_error_at_marker(m)));
    }
    if !current.is_empty() {
        let is_point = current.len() == 1;
        segments.push(Segment { knots: current, is_point });
    }
    segments
}

pub fn clip_graph_tracking_values_iterate_track(
    track: &Track, source: ClipValueSource, frame_offset: i32,
) -> Vec<Segment> {
    match source {
        ClipValueSource::ReprojectionError =>
            clip_graph_tracking_values_iterate_track_reprojection_error_values(track, frame_offset),
        _ => clip_graph_tracking_values_iterate_track_speed_values(track, source, frame_offset),
    }
}

/// Iterate visible tracks honouring selected-only / include-hidden.
pub fn clip_graph_tracking_values_iterate(
    tracks: &[Track], source: ClipValueSource, selected_only: bool, include_hidden: bool, frame_offset: i32,
) -> Vec<(String, Vec<Segment>)> {
    tracks.iter()
        .filter(|t| (!selected_only || t.selected()) && (include_hidden || !t.hidden()))
        .map(|t| (t.name.clone(), clip_graph_tracking_values_iterate_track(t, source, frame_offset)))
        .collect()
}

/// Marker-level iteration (`clip_graph_tracking_iterate`).
pub fn clip_graph_tracking_iterate<'a>(
    tracks: &'a [Track], selected_only: bool, include_hidden: bool,
) -> Vec<(&'a str, &'a Marker)> {
    let mut out = Vec::new();
    for t in tracks {
        if (selected_only && !t.selected()) || (!include_hidden && t.hidden()) { continue; }
        for m in &t.markers { out.push((t.name.as_str(), m)); }
    }
    out
}

// --- Deletion (returns removed count / whether anything changed) ---
pub fn clip_delete_track(tracks: &mut Vec<Track>, name: &str) -> bool {
    let before = tracks.len();
    tracks.retain(|t| t.name != name || t.plane);
    tracks.len() != before
}
pub fn clip_delete_plane_track(tracks: &mut Vec<Track>, name: &str) -> bool {
    let before = tracks.len();
    tracks.retain(|t| t.name != name || !t.plane);
    tracks.len() != before
}
pub fn clip_delete_marker(track: &mut Track, frame: i32) -> bool {
    let before = track.markers.len();
    track.markers.retain(|m| m.frame != frame);
    track.markers.len() != before
}

// --- View centring / selection bounds ---
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: [f32; 2], pub max: [f32; 2] }
impl BoundBox {
    pub fn centre(&self) -> [f32; 2] {
        [(self.min[0] + self.max[0]) * 0.5, (self.min[1] + self.max[1]) * 0.5]
    }
    pub fn size(&self) -> [f32; 2] { [self.max[0] - self.min[0], self.max[1] - self.min[1]] }
    pub fn expand(&mut self, p: [f32; 2]) {
        self.min[0] = self.min[0].min(p[0]); self.min[1] = self.min[1].min(p[1]);
        self.max[0] = self.max[0].max(p[0]); self.max[1] = self.max[1].max(p[1]);
    }
}

pub fn selected_tracking_boundbox(tracks: &[Track], frame: i32) -> Option<BoundBox> {
    let mut bb: Option<BoundBox> = None;
    for t in tracks.iter().filter(|t| t.selected() && !t.hidden()) {
        if let Some(m) = t.marker_at(frame) {
            let p = [m.pos[0] + t.offset[0], m.pos[1] + t.offset[1]];
            match &mut bb {
                None => bb = Some(BoundBox { min: p, max: p }),
                Some(b) => b.expand(p),
            }
        }
    }
    bb
}
pub fn tracking_has_selection(tracks: &[Track]) -> bool {
    tracks.iter().any(|t| t.selected() && !t.hidden())
}
pub fn mask_has_selection(spline_point_selected: &[bool]) -> bool {
    spline_point_selected.iter().any(|s| *s)
}
pub fn selected_boundbox(
    mode: i16, tracks: &[Track], frame: i32, mask_points: &[[f32; 2]],
) -> Option<BoundBox> {
    if mode == SC_MODE_TRACKING {
        selected_tracking_boundbox(tracks, frame)
    } else {
        let mut bb: Option<BoundBox> = None;
        for p in mask_points {
            match &mut bb { None => bb = Some(BoundBox { min: *p, max: *p }), Some(b) => b.expand(*p) }
        }
        bb
    }
}

/// Offset so point (x,y) in clip space sits at region centre.
pub fn clip_view_offset_for_center_to_point(
    x: f32, y: f32, clip_size: [f32; 2], zoom: f32,
) -> [f32; 2] {
    [-(x - 0.5) * clip_size[0] * zoom, -(y - 0.5) * clip_size[1] * zoom]
}
pub fn clip_view_center_to_point(
    offset: &mut [f32; 2], x: f32, y: f32, clip_size: [f32; 2], zoom: f32,
) {
    *offset = clip_view_offset_for_center_to_point(x, y, clip_size, zoom);
}

/// Fit selection: returns (offset, zoom) or None when no selection.
pub fn clip_view_calculate_view_selection(
    bb: Option<BoundBox>, fit: bool, clip_size: [f32; 2], region: [f32; 2], current_zoom: f32,
) -> Option<([f32; 2], f32)> {
    let bb = bb?;
    let zoom = if fit {
        let size = bb.size();
        let zx = if size[0] > 0.0 { region[0] / (size[0] * clip_size[0]) } else { current_zoom };
        let zy = if size[1] > 0.0 { region[1] / (size[1] * clip_size[1]) } else { current_zoom };
        zx.min(zy).clamp(0.01, 100.0)
    } else { current_zoom };
    let c = bb.centre();
    Some((clip_view_offset_for_center_to_point(c[0], c[1], clip_size, zoom), zoom))
}

pub fn clip_view_has_locked_selection(space_flag: i32, tracks: &[Track]) -> bool {
    space_flag & SC_LOCK_SELECTION != 0 && tracking_has_selection(tracks)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn track() -> Track {
        Track { name: "T".into(), flag: TRACK_SELECT | TRACK_HAS_BUNDLE, plane: false, offset: [0.0, 0.0],
            markers: vec![
                Marker { frame: 1, pos: [0.1, 0.2], flag: 0, bundle_error: 0.5 },
                Marker { frame: 3, pos: [0.3, 0.2], flag: 0, bundle_error: 0.7 },
                Marker { frame: 4, pos: [0.3, 0.2], flag: MARKER_DISABLED, bundle_error: 9.0 },
            ] }
    }
    #[test] fn graph_values() {
        assert!(clip_graph_value_visible(SC_SHOW_GRAPH_TRACKS_MOTION, ClipValueSource::SpeedX));
        assert!(!clip_graph_value_visible(SC_SHOW_GRAPH_TRACKS_MOTION, ClipValueSource::ReprojectionError));
        let segs = clip_graph_tracking_values_iterate_track(&track(), ClipValueSource::SpeedX, 0);
        assert_eq!(segs[0].knots, vec![(3, 0.1)]);
        let err = clip_graph_tracking_values_iterate_track(&track(), ClipValueSource::ReprojectionError, 10);
        assert_eq!(err[0].knots.len(), 2);
        assert_eq!(err[0].knots[0].0, 11);
    }
    #[test] fn bounds_and_delete() {
        let mut tracks = vec![track()];
        let bb = selected_tracking_boundbox(&tracks, 1).unwrap();
        assert_eq!(bb.centre(), [0.1, 0.2]);
        assert!(clip_view_has_locked_selection(SC_LOCK_SELECTION, &tracks));
        assert!(clip_delete_marker(&mut tracks[0], 1));
        assert!(clip_delete_track(&mut tracks, "T"));
        assert!(tracks.is_empty());
    }
}
