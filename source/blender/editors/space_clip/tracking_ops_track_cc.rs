//! Rust port of `source/blender/editors/space_clip/tracking_ops_track.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_track.cc";
pub const ORIGINAL_LINES: u32 = 488;
pub const STATUS: &str = "written-partial: pattern-matching tracker (libmv) is external; job/direction/marker bookkeeping and refine validation ported";

// DNA_tracking_types.h, verified.
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const OPERATORS: &[(&str, &str)] = &[("CLIP_OT_track_markers", "Track Markers"),
    ("CLIP_OT_refine_markers", "Refine Markers")];
#[derive(Clone, Copy, Debug)]
pub struct Marker { pub frame: i32, pub pos: [f32; 2], pub flag: i32 }
#[derive(Clone, Debug)]
pub struct Track { pub name: String, pub flag: i32, pub markers: Vec<Marker> }
impl Track {
    pub fn marker_at(&self, frame: i32) -> Option<&Marker> { self.markers.iter().find(|m| m.frame == frame) }
    pub fn upsert(&mut self, m: Marker) {
        if let Some(e) = self.markers.iter_mut().find(|e| e.frame == m.frame) { *e = m; }
        else { self.markers.push(m); self.markers.sort_by_key(|m| m.frame); } }
}
#[derive(Clone, Copy, Debug)]
pub struct TrackProps { pub backwards: bool, pub sequence: bool }
impl Default for TrackProps { fn default() -> Self { Self { backwards: false, sequence: false } } }
/// Frames visited: single step, or to the clip end/start for sequence mode.
pub fn track_markers_check_direction(props: &TrackProps, frame: i32, frame_start: i32, frame_end: i32)
    -> Vec<i32> {
    if props.backwards {
        if props.sequence { (frame_start..frame).rev().collect() } else if frame > frame_start { vec![frame - 1] } else { vec![] }
    } else if props.sequence { ((frame + 1)..=frame_end).collect() }
    else if frame < frame_end { vec![frame + 1] } else { vec![] }
}
/// Only selected, unlocked tracks with an enabled marker at the start frame track.
pub fn track_count_markers(tracks: &[Track], frame: i32) -> usize {
    tracks.iter().filter(|t| t.flag & TRACK_SELECT != 0 && t.flag & TRACK_LOCKED == 0
        && t.marker_at(frame).is_some_and(|m| m.flag & MARKER_DISABLED == 0)).count() }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState { Initialized, Running, Finished, Cancelled, Freed }
#[derive(Debug)]
pub struct TrackMarkersJob { pub state: JobState, pub frames: Vec<i32>, pub done: usize,
    pub backwards: bool, pub stop: bool }
impl TrackMarkersJob {
    pub fn track_markers_initjob(frames: Vec<i32>, backwards: bool) -> Self {
        Self { state: JobState::Initialized, frames, done: 0, backwards, stop: false } }
    pub fn track_markers_testbreak(&self) -> bool { self.stop }
    pub fn track_markers_startjob(&mut self) { self.state = JobState::Running; }
    pub fn progress(&self) -> f32 { if self.frames.is_empty() { 1.0 }
        else { self.done as f32 / self.frames.len() as f32 } }
    /// Advance one frame, applying the externally tracked positions for it.
    pub fn track_markers_updatejob(&mut self, tracks: &mut [Track],
        results: &[(usize, Marker)]) -> bool {
        if self.track_markers_testbreak() { self.state = JobState::Cancelled; return false; }
        for (i, m) in results { if let Some(t) = tracks.get_mut(*i) { t.upsert(*m); } }
        self.done += 1;
        if self.done >= self.frames.len() { self.state = JobState::Finished; false } else { true }
    }
    pub fn track_markers_endjob(&mut self) { if self.state == JobState::Running { self.state = JobState::Finished; } }
    pub fn track_markers_freejob(&mut self) { self.state = JobState::Freed; }
}
/// Exec without a job (single-frame, non-sequence): returns frames to track.
pub fn track_markers_exec(props: &TrackProps, frame: i32, start: i32, end: i32, tracks: &[Track])
    -> Result<Vec<i32>, &'static str> {
    if track_count_markers(tracks, frame) == 0 { return Err("No selected tracks to track"); }
    Ok(track_markers_check_direction(props, frame, start, end))
}
/// Refine re-positions selected markers at the frame; locked/disabled skip.
pub fn refine_marker_exec(tracks: &mut [Track], frame: i32, refined: &[(usize, [f32; 2])]) -> usize {
    let mut n = 0;
    for (i, pos) in refined {
        if let Some(t) = tracks.get_mut(*i) {
            if t.flag & TRACK_SELECT == 0 || t.flag & TRACK_LOCKED != 0 { continue; }
            if let Some(m) = t.markers.iter_mut().find(|m| m.frame == frame) {
                if m.flag & MARKER_DISABLED == 0 { m.pos = *pos; m.flag |= MARKER_TRACKED; n += 1; }
            }
        }
    } n
}
#[cfg(test)]
mod tests { use super::*;
    fn track(sel: bool) -> Track { Track { name: "t".into(),
        flag: if sel { TRACK_SELECT } else { 0 },
        markers: vec![Marker { frame: 10, pos: [0.5, 0.5], flag: 0 }] } }
    #[test] fn direction_and_job() {
        let seq = TrackProps { backwards: true, sequence: true };
        assert_eq!(track_markers_check_direction(&seq, 10, 1, 20), (1..10).rev().collect::<Vec<_>>());
        assert_eq!(track_markers_check_direction(&TrackProps::default(), 10, 1, 20), vec![11]);
        let mut ts = vec![track(true), track(false)];
        assert_eq!(track_count_markers(&ts, 10), 1);
        let mut job = TrackMarkersJob::track_markers_initjob(vec![11], false);
        job.track_markers_startjob();
        assert!(!job.track_markers_updatejob(&mut ts,
            &[(0, Marker { frame: 11, pos: [0.6, 0.5], flag: MARKER_TRACKED })]));
        assert_eq!(job.state, JobState::Finished);
        assert_eq!(refine_marker_exec(&mut ts, 11, &[(0, [0.61, 0.5]), (1, [0.0, 0.0])]), 1);
    }
}
