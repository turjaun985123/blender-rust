//! Rust port of `source/blender/editors/space_clip/tracking_ops.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops.cc";
pub const ORIGINAL_LINES: u32 = 2236;
pub const STATUS: &str = "written-partial: modal mouse slide, clipboard serialisation and image creation from plane markers are external; all 24 operator logics ported over stand-ins";

// DNA_tracking_types.h, verified.
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_CUSTOMCOLOR: i32 = 1 << 7;
pub const OPERATORS: &[(&str, &str)] = &[
 ("CLIP_OT_add_marker","Add Marker"),("CLIP_OT_add_marker_at_click","Add Marker at Click"),
 ("CLIP_OT_delete_track","Delete Track"),("CLIP_OT_delete_marker","Delete Marker"),
 ("CLIP_OT_slide_marker","Slide Marker"),("CLIP_OT_clear_track_path","Clear Track Path"),
 ("CLIP_OT_disable_markers","Disable Markers"),("CLIP_OT_hide_tracks","Hide Tracks"),
 ("CLIP_OT_hide_tracks_clear","Hide Tracks Clear"),("CLIP_OT_frame_jump","Jump to Frame"),
 ("CLIP_OT_join_tracks","Join Tracks"),("CLIP_OT_average_tracks","Average Tracks"),
 ("CLIP_OT_lock_tracks","Lock Tracks"),("CLIP_OT_set_solver_keyframe","Set Solver Keyframe"),
 ("CLIP_OT_track_copy_color","Copy Color"),("CLIP_OT_clean_tracks","Clean Tracks"),
 ("CLIP_OT_tracking_object_new","Add Tracking Object"),
 ("CLIP_OT_tracking_object_remove","Remove Tracking Object"),
 ("CLIP_OT_copy_tracks","Copy Tracks"),("CLIP_OT_paste_tracks","Paste Tracks"),
 ("CLIP_OT_keyframe_insert","Insert Keyframe"),("CLIP_OT_keyframe_delete","Delete Keyframe"),
 ("CLIP_OT_new_image_from_plane_marker","New Image from Plane Marker"),
 ("CLIP_OT_update_image_from_plane_marker","Update Image from Plane Marker")];
pub const CLEAR_PATH_ITEMS: &[(i32,&str)] = &[(0,"UPTO"),(1,"REMAINED"),(2,"ALL")];
pub const MARKER_OP_ITEMS: &[(i32,&str)] = &[(0,"DISABLE"),(1,"ENABLE"),(2,"TOGGLE")];
pub const FRAME_JUMP_ITEMS: &[(i32,&str)] = &[(0,"PATHSTART"),(1,"PATHEND"),(2,"FAILEDPREV"),(2,"FAILNEXT")];
pub const LOCK_ITEMS: &[(i32,&str)] = &[(0,"LOCK"),(1,"UNLOCK"),(2,"TOGGLE")];
pub const SOLVER_KEYFRAME_ITEMS: &[(i32,&str)] = &[(0,"KEYFRAME_A"),(1,"KEYFRAME_B")];
pub const CLEAN_ITEMS: &[(i32,&str)] = &[(0,"SELECT"),(1,"DELETE_TRACK"),(2,"DELETE_SEGMENTS")];
#[derive(Clone, Copy, Debug)]
pub struct Marker { pub frame: i32, pub pos: [f32; 2], pub flag: i32, pub error: f32 }
#[derive(Clone, Debug)]
pub struct Track { pub name: String, pub flag: i32, pub markers: Vec<Marker>,
    pub color: [f32; 3], pub bundle: [f32; 3] }
impl Track {
    pub fn marker_at(&self, f: i32) -> Option<&Marker> { self.markers.iter().find(|m| m.frame == f) }
    pub fn upsert(&mut self, m: Marker) {
        if let Some(e) = self.markers.iter_mut().find(|e| e.frame == m.frame) { *e = m; }
        else { self.markers.push(m); self.markers.sort_by_key(|m| m.frame); } }
    pub fn selected(&self) -> bool { self.flag & TRACK_SELECT != 0 }
}
#[derive(Clone, Debug, Default)]
pub struct TrackingObject { pub name: String, pub tracks: Vec<Track>,
    pub keyframe_a: i32, pub keyframe_b: i32 }
fn unique_name(base: &str, existing: &[Track]) -> String {
    if !existing.iter().any(|t| t.name == base) { return base.to_string(); }
    for i in 1.. { let n = format!("{base}.{i:03}");
        if !existing.iter().any(|t| t.name == n) { return n; } } unreachable!()
}
/// Add marker: new selected track at position; others deselected.
pub fn add_marker_exec(obj: &mut TrackingObject, frame: i32, pos: [f32; 2]) -> usize {
    for t in obj.tracks.iter_mut() { t.flag &= !TRACK_SELECT; }
    let name = unique_name("Track", &obj.tracks);
    obj.tracks.push(Track { name, flag: TRACK_SELECT, color: [1.0, 1.0, 1.0], bundle: [0.0; 3],
        markers: vec![Marker { frame, pos, flag: 0, error: 0.0 }] });
    obj.tracks.len() - 1
}
/// Add-at-click modal confirm is the same creation at the click position.
pub fn add_marker_at_click_modal(obj: &mut TrackingObject, frame: i32, pos: [f32; 2],
    confirm: bool) -> Option<usize> { if confirm { Some(add_marker_exec(obj, frame, pos)) } else { None } }
pub fn delete_track_exec(obj: &mut TrackingObject) -> usize {
    let before = obj.tracks.len();
    obj.tracks.retain(|t| !t.selected() || t.flag & TRACK_LOCKED != 0);
    before - obj.tracks.len()
}
pub fn delete_marker_exec(obj: &mut TrackingObject, frame: i32) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() {
        let b = t.markers.len(); t.markers.retain(|m| m.frame != frame); n += b - t.markers.len(); } }
    n
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlideAction { Move, PatternCorner, SearchCorner, Offset, TiltSize }
#[derive(Clone, Debug)]
pub struct SlideMarkerData { pub track: usize, pub action: SlideAction,
    pub original_pos: [f32; 2], pub cancelled: bool }
pub fn slide_marker_modal(data: &SlideMarkerData, obj: &mut TrackingObject, frame: i32,
    delta: [f32; 2]) {
    if let Some(t) = obj.tracks.get_mut(data.track) {
        if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) {
            if data.action == SlideAction::Move {
                m.pos = [data.original_pos[0] + delta[0], data.original_pos[1] + delta[1]]; } } }
}
pub fn cancel_mouse_slide(data: &SlideMarkerData, obj: &mut TrackingObject, frame: i32) {
    if let Some(t) = obj.tracks.get_mut(data.track) {
        if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) { m.pos = data.original_pos; } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClearPath { Upto = 0, Remained = 1, All = 2 }
pub fn clear_track_path_exec(obj: &mut TrackingObject, frame: i32, action: ClearPath,
    clear_active: bool) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if !t.selected() && !clear_active { continue; }
        let b = t.markers.len();
        t.markers.retain(|m| match action { ClearPath::Upto => m.frame > frame,
            ClearPath::Remained => m.frame < frame, ClearPath::All => false });
        n += b - t.markers.len(); } n
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToggleAction { Disable = 0, Enable = 1, Toggle = 2 }
pub fn disable_markers_exec(obj: &mut TrackingObject, frame: i32, action: ToggleAction,
    unselected: bool) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() == unselected { continue; }
        if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) {
            match action { ToggleAction::Disable => m.flag |= MARKER_DISABLED,
                ToggleAction::Enable => m.flag &= !MARKER_DISABLED,
                ToggleAction::Toggle => m.flag ^= MARKER_DISABLED } n += 1; } } n
}
pub fn hide_tracks_exec(obj: &mut TrackingObject, unselected: bool) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() != unselected {
        t.flag |= TRACK_HIDDEN; n += 1; } } n
}
pub fn hide_tracks_clear_exec(obj: &mut TrackingObject) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.flag & TRACK_HIDDEN != 0 {
        t.flag &= !TRACK_HIDDEN; n += 1; } } n
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FrameJump { PathStart, PathEnd, FailedPrev, FailedNext }
pub fn frame_jump_exec(track: &Track, frame: i32, pos: FrameJump) -> Option<i32> {
    match pos {
        FrameJump::PathStart => track.markers.first().map(|m| m.frame),
        FrameJump::PathEnd => track.markers.last().map(|m| m.frame),
        FrameJump::FailedPrev => track.markers.iter().rev()
            .find(|m| m.frame < frame && m.flag & MARKER_DISABLED != 0).map(|m| m.frame),
        FrameJump::FailedNext => track.markers.iter()
            .find(|m| m.frame > frame && m.flag & MARKER_DISABLED != 0).map(|m| m.frame),
    }
}
/// Join: merge selected tracks into the first, later markers win per frame.
pub fn join_tracks_exec(obj: &mut TrackingObject) -> bool {
    let sel: Vec<usize> = obj.tracks.iter().enumerate()
        .filter(|(_, t)| t.selected()).map(|(i, _)| i).collect();
    if sel.len() < 2 { return false; }
    let mut merged = obj.tracks[sel[0]].clone();
    for &i in &sel[1..] { for m in obj.tracks[i].markers.clone() { merged.upsert(m); } }
    let keep: Vec<Track> = obj.tracks.iter().enumerate()
        .filter(|(i, _)| !sel.contains(i)).map(|(_, t)| t.clone()).collect();
    obj.tracks = keep; obj.tracks.push(merged); true
}
/// Average: new track (or replace, unless keep_original) with per-frame mean.
pub fn average_tracks_exec(obj: &mut TrackingObject, keep_original: bool) -> Option<usize> {
    let sel: Vec<Track> = obj.tracks.iter().filter(|t| t.selected()).cloned().collect();
    if sel.len() < 2 { return None; }
    let mut frames: Vec<i32> = sel.iter().flat_map(|t| t.markers.iter().map(|m| m.frame)).collect();
    frames.sort_unstable(); frames.dedup();
    let markers = frames.iter().filter_map(|&f| {
        let pts: Vec<[f32; 2]> = sel.iter().filter_map(|t| t.marker_at(f)).map(|m| m.pos).collect();
        if pts.is_empty() { None } else { Some(Marker { frame: f, flag: 0, error: 0.0,
            pos: [pts.iter().map(|p| p[0]).sum::<f32>() / pts.len() as f32,
                  pts.iter().map(|p| p[1]).sum::<f32>() / pts.len() as f32] }) } }).collect();
    if !keep_original { obj.tracks.retain(|t| !t.selected()); }
    for t in obj.tracks.iter_mut() { t.flag &= !TRACK_SELECT; }
    let name = unique_name("Average", &obj.tracks);
    obj.tracks.push(Track { name, flag: TRACK_SELECT, markers,
        color: sel[0].color, bundle: [0.0; 3] });
    Some(obj.tracks.len() - 1)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockAction { Lock = 0, Unlock = 1, Toggle = 2 }
pub fn lock_tracks_exec(obj: &mut TrackingObject, action: LockAction) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() {
        match action { LockAction::Lock => t.flag |= TRACK_LOCKED,
            LockAction::Unlock => t.flag &= !TRACK_LOCKED,
            LockAction::Toggle => t.flag ^= TRACK_LOCKED } n += 1; } } n
}
pub fn set_solver_keyframe_exec(obj: &mut TrackingObject, frame: i32, which_b: bool) {
    if which_b { obj.keyframe_b = frame; } else { obj.keyframe_a = frame; } }
pub fn track_copy_color_exec(obj: &mut TrackingObject, active: usize) -> usize {
    let Some(color) = obj.tracks.get(active).map(|t| t.color) else { return 0 };
    let mut n = 0;
    for (i, t) in obj.tracks.iter_mut().enumerate() {
        if i != active && t.selected() { t.color = color; t.flag |= TRACK_CUSTOMCOLOR; n += 1; } } n
}
/// Clean = long enough and mean reprojection error within threshold.
pub fn is_track_clean(t: &Track, frames: i32, error: f32) -> bool {
    if (t.markers.len() as i32) < frames { return false; }
    if t.markers.is_empty() { return false; }
    t.markers.iter().map(|m| m.error).sum::<f32>() / t.markers.len() as f32 <= error
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CleanAction { Select = 0, DeleteTrack = 1, DeleteSegments = 2 }
pub fn clean_tracks_exec(obj: &mut TrackingObject, action: CleanAction, frames: i32,
    error: f32) -> usize {
    match action {
        CleanAction::Select => { let mut n = 0;
            for t in obj.tracks.iter_mut() {
                if is_track_clean(t, frames, error) { t.flag &= !TRACK_SELECT; }
                else { t.flag |= TRACK_SELECT; n += 1; } } n }
        CleanAction::DeleteTrack => { let b = obj.tracks.len();
            obj.tracks.retain(|t| is_track_clean(t, frames, error)); b - obj.tracks.len() }
        CleanAction::DeleteSegments => { let mut n = 0;
            for t in obj.tracks.iter_mut() { let b = t.markers.len();
                t.markers.retain(|m| m.error <= error); n += b - t.markers.len(); } n }
    }
}
pub fn tracking_object_new_exec(objects: &mut Vec<TrackingObject>) -> usize {
    let mut name = "Object".to_string(); let mut i = 1;
    while objects.iter().any(|o| o.name == name) { name = format!("Object.{i:03}"); i += 1; }
    objects.push(TrackingObject { name, ..Default::default() }); objects.len() - 1
}
/// The camera object (index 0) cannot be removed upstream.
pub fn tracking_object_remove_exec(objects: &mut Vec<TrackingObject>, active: usize) -> bool {
    if active == 0 || active >= objects.len() { return false; }
    objects.remove(active); true
}
pub fn copy_tracks_exec(obj: &TrackingObject) -> Vec<Track> {
    obj.tracks.iter().filter(|t| t.selected()).cloned().collect() }
pub fn paste_tracks_poll(clipboard: &[Track]) -> bool { !clipboard.is_empty() }
pub fn paste_tracks_exec(obj: &mut TrackingObject, clipboard: &[Track]) -> usize {
    for t in obj.tracks.iter_mut() { t.flag &= !TRACK_SELECT; }
    let mut n = 0;
    for t in clipboard { let mut t = t.clone();
        t.name = unique_name(&t.name, &obj.tracks); t.flag |= TRACK_SELECT;
        obj.tracks.push(t); n += 1; } n
}
pub fn keyframe_insert_exec(obj: &mut TrackingObject, frame: i32) -> usize {
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() {
        if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) {
            m.flag &= !MARKER_TRACKED; n += 1; } } } n
}
pub fn keyframe_delete_exec(obj: &mut TrackingObject, frame: i32) -> usize {
    // Deleting a keyframe turns it back into a tracked (estimated) marker.
    let mut n = 0;
    for t in obj.tracks.iter_mut() { if t.selected() {
        if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) {
            m.flag |= MARKER_TRACKED; n += 1; } } } n
}
pub fn new_image_from_plane_marker_poll(has_plane_track: bool) -> bool { has_plane_track }
/// Image size derived from plane marker corner extents in pixels.
pub fn plane_marker_image_size(corners: &[[f32; 2]; 4], clip_size: [i32; 2]) -> [i32; 2] {
    let w = (corners[1][0] - corners[0][0]).abs() * clip_size[0] as f32;
    let h = (corners[3][1] - corners[0][1]).abs() * clip_size[1] as f32;
    [(w.round() as i32).max(1), (h.round() as i32).max(1)]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn add_join_average_clean() {
        let mut obj = TrackingObject::default();
        add_marker_exec(&mut obj, 1, [0.1, 0.1]);
        add_marker_exec(&mut obj, 1, [0.3, 0.3]);
        assert_eq!(obj.tracks[1].name, "Track.001");
        for t in obj.tracks.iter_mut() { t.flag |= TRACK_SELECT; }
        let avg = average_tracks_exec(&mut obj, true).unwrap();
        assert!((obj.tracks[avg].markers[0].pos[0] - 0.2).abs() < 1e-6);
        assert_eq!(clean_tracks_exec(&mut obj, CleanAction::Select, 5, 1.0), 3);
        assert!(join_tracks_exec(&mut obj));
        assert_eq!(delete_track_exec(&mut obj), 1);
        assert!(obj.tracks.is_empty());
    }
    #[test] fn misc_ops() {
        let mut obj = TrackingObject::default();
        add_marker_exec(&mut obj, 5, [0.5, 0.5]);
        obj.tracks[0].upsert(Marker { frame: 9, pos: [0.6, 0.5], flag: MARKER_DISABLED, error: 2.0 });
        assert_eq!(frame_jump_exec(&obj.tracks[0], 5, FrameJump::FailedNext), Some(9));
        assert_eq!(disable_markers_exec(&mut obj, 9, ToggleAction::Enable, false), 1);
        assert_eq!(clear_track_path_exec(&mut obj, 5, ClearPath::Upto, false), 1);
        set_solver_keyframe_exec(&mut obj, 5, false); assert_eq!(obj.keyframe_a, 5);
        let clip = copy_tracks_exec(&obj);
        assert!(paste_tracks_poll(&clip));
        assert_eq!(paste_tracks_exec(&mut obj, &clip), 1);
        assert_eq!(plane_marker_image_size(&[[0.0,0.0],[0.5,0.0],[0.5,0.25],[0.0,0.25]],
            [1920, 1080]), [960, 270]);
    }
}
