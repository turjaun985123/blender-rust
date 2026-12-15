//! Rust port of `source/blender/editors/space_clip/tracking_ops_intern.hh` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_intern.hh";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

//! Shared picking declarations for clip tracking operators.
pub const SC_SHOW_MARKER_PATTERN: i32 = 1 << 0;
pub const SC_SHOW_MARKER_SEARCH: i32 = 1 << 1;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrackArea { #[default] None = 0, Point = 1, Pat = 2, Search = 4 }
#[derive(Clone, Copy, Debug, Default)]
pub struct TrackPickOptions { pub selected_only: bool, pub unlocked_only: bool, pub enabled_only: bool }
pub fn ed_tracking_pick_options_defaults() -> TrackPickOptions { TrackPickOptions::default() }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrackPickAreaDetail { #[default] None, Position, Size, Offset, TiltSize, Edge }
/// Picks reference tracks by index into the caller's list (stand-in for pointers).
#[derive(Clone, Copy, Debug)]
pub struct PointTrackPick { pub track: Option<usize>, pub marker_frame: Option<i32>,
    pub area: TrackArea, pub area_detail: TrackPickAreaDetail,
    pub corner_index: i32, pub distance_px_squared: f32 }
impl Default for PointTrackPick { fn default() -> Self { Self { track: None, marker_frame: None,
    area: TrackArea::None, area_detail: TrackPickAreaDetail::None, corner_index: -1,
    distance_px_squared: f32::MAX } } }
#[derive(Clone, Copy, Debug)]
pub struct PlaneTrackPick { pub plane_track: Option<usize>, pub marker_frame: Option<i32>,
    pub corner_index: i32, pub distance_px_squared: f32 }
impl Default for PlaneTrackPick { fn default() -> Self { Self { plane_track: None,
    marker_frame: None, corner_index: -1, distance_px_squared: f32::MAX } } }
#[derive(Clone, Copy, Debug, Default)]
pub struct TrackingPick { pub point_track_pick: PointTrackPick, pub plane_track_pick: PlaneTrackPick }
pub fn ed_tracking_point_track_pick_empty(p: &PointTrackPick) -> bool { p.track.is_none() }
pub fn ed_tracking_plane_track_pick_empty(p: &PlaneTrackPick) -> bool { p.plane_track.is_none() }
pub fn ed_tracking_pick_empty(p: &TrackingPick) -> bool {
    ed_tracking_point_track_pick_empty(&p.point_track_pick)
        && ed_tracking_plane_track_pick_empty(&p.plane_track_pick) }
/// A point pick slides only when its area is currently shown in the space.
pub fn ed_tracking_point_track_pick_can_slide(space_flag: i32, p: &PointTrackPick) -> bool {
    if p.track.is_none() { return false; }
    match p.area {
        TrackArea::Point => true,
        TrackArea::Pat => space_flag & SC_SHOW_MARKER_PATTERN != 0,
        TrackArea::Search => space_flag & SC_SHOW_MARKER_SEARCH != 0,
        TrackArea::None => false,
    }
}
pub fn ed_tracking_plane_track_pick_can_slide(p: &PlaneTrackPick) -> bool { p.plane_track.is_some() }
pub fn ed_tracking_pick_can_slide(space_flag: i32, p: &TrackingPick) -> bool {
    ed_tracking_point_track_pick_can_slide(space_flag, &p.point_track_pick)
        || ed_tracking_plane_track_pick_can_slide(&p.plane_track_pick) }
/// Choose the nearer of a point/plane pick; ties prefer the point track,
/// and the loser is cleared so at most one pick holds a track.
pub fn ed_tracking_pick_closest(point: PointTrackPick, plane: PlaneTrackPick) -> TrackingPick {
    if point.track.is_some()
        && (plane.plane_track.is_none() || point.distance_px_squared <= plane.distance_px_squared) {
        TrackingPick { point_track_pick: point, plane_track_pick: PlaneTrackPick::default() }
    } else if plane.plane_track.is_some() {
        TrackingPick { point_track_pick: PointTrackPick::default(), plane_track_pick: plane }
    } else { TrackingPick::default() }
}
pub fn ed_tracking_deselect_all_tracks(selected: &mut [bool]) { selected.iter_mut().for_each(|s| *s = false); }
pub fn ed_tracking_deselect_all_plane_tracks(selected: &mut [bool]) { ed_tracking_deselect_all_tracks(selected); }
/// Operator entry points implemented in sibling files (declared here upstream).
pub const DECLARED_UTILS: &[&str] = &["clip_tracking_clear_invisible_track_selection",
    "clip_tracking_show_cursor", "clip_tracking_hide_cursor",
    "ed_tracking_pick_point_track", "ed_tracking_pick_plane_track", "ed_tracking_pick_closest"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn closest_prefers_point_on_tie() {
        let pt = PointTrackPick { track: Some(0), distance_px_squared: 4.0, ..Default::default() };
        let pl = PlaneTrackPick { plane_track: Some(1), distance_px_squared: 4.0, ..Default::default() };
        let p = ed_tracking_pick_closest(pt, pl);
        assert!(p.point_track_pick.track.is_some() && p.plane_track_pick.plane_track.is_none());
        assert!(!ed_tracking_pick_empty(&p));
    }
    #[test] fn slide_needs_visible_area() {
        let p = PointTrackPick { track: Some(0), area: TrackArea::Pat, ..Default::default() };
        assert!(!ed_tracking_point_track_pick_can_slide(0, &p));
        assert!(ed_tracking_point_track_pick_can_slide(SC_SHOW_MARKER_PATTERN, &p));
    }
}
