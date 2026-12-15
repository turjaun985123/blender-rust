//! Rust port of `source/blender/editors/space_clip/tracking_ops_utils.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_utils.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

// DNA_space_enums.h / DNA_tracking_types.h values, verified.
pub const SC_SHOW_MARKER_PATTERN: i32 = 1 << 0;
pub const SC_SHOW_MARKER_SEARCH: i32 = 1 << 1;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_SELECT: i32 = 1 << 0;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrackArea { None = 0, Point = 1, Pat = 2, Search = 4 }
impl TrackArea { pub fn bits(self) -> i32 { self as i32 } }
#[derive(Clone, Debug, Default)]
pub struct Track { pub flag: i32, pub pat_sel: bool, pub search_sel: bool, pub point_sel: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cursor { None, Default }
#[derive(Default, Debug)]
pub struct Window { pub cursor: Option<Cursor> }
/// Clear selection bits belonging to areas the space does not show,
/// skipping hidden tracks (they keep their selection untouched).
pub fn clip_tracking_clear_invisible_track_selection(space_flag: i32, tracks: &mut [Track]) {
    let mut hidden = 0;
    if space_flag & SC_SHOW_MARKER_PATTERN == 0 { hidden |= TrackArea::Pat.bits(); }
    if space_flag & SC_SHOW_MARKER_SEARCH == 0 { hidden |= TrackArea::Search.bits(); }
    if hidden == 0 { return; }
    for t in tracks.iter_mut() {
        if t.flag & TRACK_HIDDEN == 0 {
            if hidden & TrackArea::Pat.bits() != 0 { t.pat_sel = false; }
            if hidden & TrackArea::Search.bits() != 0 { t.search_sel = false; }
            if !t.pat_sel && !t.search_sel && !t.point_sel { t.flag &= !TRACK_SELECT; }
        }
    }
}
pub fn clip_tracking_hide_cursor(win: &mut Window) { win.cursor = Some(Cursor::None); }
pub fn clip_tracking_show_cursor(win: &mut Window) { win.cursor = Some(Cursor::Default); }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn hidden_areas_cleared_visible_kept() {
        let mut ts = vec![Track{flag:TRACK_SELECT,pat_sel:true,search_sel:true,point_sel:false},
                          Track{flag:TRACK_SELECT|TRACK_HIDDEN,pat_sel:true,search_sel:false,point_sel:false}];
        clip_tracking_clear_invisible_track_selection(SC_SHOW_MARKER_SEARCH, &mut ts);
        assert!(!ts[0].pat_sel && ts[0].search_sel && ts[0].flag & TRACK_SELECT != 0);
        assert!(ts[1].pat_sel);
        clip_tracking_clear_invisible_track_selection(0, &mut ts);
        assert_eq!(ts[0].flag & TRACK_SELECT, 0);
    }
    #[test] fn cursor_round_trip() { let mut w = Window::default();
        clip_tracking_hide_cursor(&mut w); assert_eq!(w.cursor, Some(Cursor::None));
        clip_tracking_show_cursor(&mut w); assert_eq!(w.cursor, Some(Cursor::Default)); }
}
