//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_tracking.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Movie-clip tracking: tracks, markers, plane tracks, objects,
//! camera/distortion and reconstruction state. Omissions: libmv solver,
//! auto-track/detect internals; data model and marker/track logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_tracking.hh";
pub const ORIGINAL_LINES: u32 = 804;
pub const STATUS: &str = "written-partial";


pub const TRACK_AREA_POINT: i32 = 1 << 0;
pub const TRACK_AREA_PAT: i32 = 1 << 1;
pub const TRACK_AREA_SEARCH: i32 = 1 << 2;
pub const TRACK_AREA_NONE: i32 = 0;
pub const TRACK_AREA_ALL: i32 = TRACK_AREA_POINT | TRACK_AREA_PAT | TRACK_AREA_SEARCH;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackingCleanAction { Select = 0, DeleteTrack = 1, DeleteSegment = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackClearAction { Upto, Remained, All }
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
#[derive(Clone, Copy, Debug)]
pub struct MovieTrackingMarker {
    pub framenr: i32, pub pos: [f32; 2], pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2], pub search_max: [f32; 2], pub flag: i32,
}
impl Default for MovieTrackingMarker {
    fn default() -> Self { Self { framenr: 0, pos: [0.5, 0.5],
        pattern_corners: [[-0.01, -0.01], [0.01, -0.01], [0.01, 0.01], [-0.01, 0.01]],
        search_min: [-0.05, -0.05], search_max: [0.05, 0.05], flag: 0 } }
}
impl MovieTrackingMarker {
    pub fn is_enabled(&self) -> bool { self.flag & MARKER_DISABLED == 0 }
    pub fn clamp_pattern_position(&mut self) {
        for c in &mut self.pattern_corners {
            c[0] = c[0].clamp(-1.0, 1.0); c[1] = c[1].clamp(-1.0, 1.0);
        }
    }
    pub fn clamp_search_size(&mut self) {
        for i in 0..2 {
            if self.search_max[i] < self.search_min[i] {
                std::mem::swap(&mut self.search_min[i], &mut self.search_max[i]);
            }
        }
    }
    pub fn clamp_search_position(&mut self) {
        self.clamp_search_size();
        for i in 0..2 {
            self.search_min[i] = self.search_min[i].clamp(-1.0, 1.0);
            self.search_max[i] = self.search_max[i].clamp(-1.0, 1.0);
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct MovieTrackingTrack {
    pub name: String, pub markers: Vec<MovieTrackingMarker>,
    pub flag: i32, pub selected_area: i32, pub weight: f32, pub error: f32,
}
impl MovieTrackingTrack {
    pub fn new(name: &str) -> Self { Self { name: name.into(), weight: 1.0, ..Default::default() } }
    pub fn marker_get(&self, framenr: i32) -> Option<&MovieTrackingMarker> {
        // Nearest marker at or before the frame (upstream interpolation base).
        self.markers.iter().filter(|m| m.framenr <= framenr).max_by_key(|m| m.framenr)
            .or_else(|| self.markers.first())
    }
    pub fn marker_get_exact(&self, framenr: i32) -> Option<&MovieTrackingMarker> {
        self.markers.iter().find(|m| m.framenr == framenr)
    }
    pub fn marker_ensure(&mut self, framenr: i32) -> &mut MovieTrackingMarker {
        if let Some(i) = self.markers.iter().position(|m| m.framenr == framenr) {
            return &mut self.markers[i];
        }
        let mut m = self.marker_get(framenr).copied().unwrap_or_default();
        m.framenr = framenr;
        self.markers.push(m);
        self.markers.sort_by_key(|m| m.framenr);
        let i = self.markers.iter().position(|m| m.framenr == framenr).unwrap();
        &mut self.markers[i]
    }
    pub fn marker_delete(&mut self, framenr: i32) {
        self.markers.retain(|m| m.framenr != framenr);
    }
    pub fn has_marker_at_frame(&self, framenr: i32) -> bool {
        self.marker_get_exact(framenr).is_some()
    }
    pub fn has_enabled_marker_at_frame(&self, framenr: i32) -> bool {
        self.marker_get_exact(framenr).map(|m| m.is_enabled()).unwrap_or(false)
    }
    pub fn deselect(&mut self, area: i32) { self.selected_area &= !area; }
    pub fn is_selected(&self, area: i32) -> bool { self.selected_area & area != 0 }
    pub fn clear(&mut self, action: TrackClearAction, framenr: i32) {
        match action {
            TrackClearAction::Upto => self.markers.retain(|m| m.framenr > framenr),
            TrackClearAction::Remained => self.markers.retain(|m| m.framenr < framenr),
            TrackClearAction::All => self.markers.clear(),
        }
    }
    /// Interpolated position between surrounding markers.
    pub fn pos_at(&self, framenr: i32) -> Option<[f32; 2]> {
        let before = self.markers.iter().filter(|m| m.framenr <= framenr)
            .max_by_key(|m| m.framenr)?;
        let after = self.markers.iter().filter(|m| m.framenr >= framenr)
            .min_by_key(|m| m.framenr)?;
        if before.framenr == after.framenr { return Some(before.pos); }
        let t = (framenr - before.framenr) as f32 / (after.framenr - before.framenr) as f32;
        Some([before.pos[0] + (after.pos[0] - before.pos[0]) * t,
              before.pos[1] + (after.pos[1] - before.pos[1]) * t])
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieTrackingPlaneMarker { pub framenr: i32, pub corners: [[f32; 2]; 4], pub flag: i32 }
#[derive(Clone, Debug, Default)]
pub struct MovieTrackingPlaneTrack {
    pub name: String, pub markers: Vec<MovieTrackingPlaneMarker>, pub selected: bool,
}
impl MovieTrackingPlaneTrack {
    pub fn marker_delete(&mut self, framenr: i32) {
        self.markers.retain(|m| m.framenr != framenr);
    }
}
#[derive(Clone, Debug, Default)]
pub struct MovieTrackingObject {
    pub name: String, pub tracks: Vec<MovieTrackingTrack>,
    pub plane_tracks: Vec<MovieTrackingPlaneTrack>, pub is_camera: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieTrackingCamera {
    pub focal: f32, pub sensor_width: f32, pub principal: [f32; 2],
    pub distortion_k1: f32, pub distortion_k2: f32, pub distortion_k3: f32,
}
impl MovieTrackingCamera {
    pub fn distortion_hash(&self) -> u64 {
        let mut h = 1469598103934665603u64;
        for v in [self.focal, self.distortion_k1, self.distortion_k2, self.distortion_k3] {
            h = (h ^ v.to_bits() as u64).wrapping_mul(1099511628211);
        }
        h
    }
}
#[derive(Clone, Debug, Default)]
pub struct MovieTracking {
    pub objects: Vec<MovieTrackingObject>, pub active_object: usize,
    pub camera: MovieTrackingCamera, pub dopesheet_dirty: bool,
}
impl MovieTracking {
    pub fn settings_init(&mut self) { self.camera.focal = 35.0; self.camera.sensor_width = 32.0; }
    pub fn object_add(&mut self, name: &str) -> usize {
        self.objects.push(MovieTrackingObject { name: name.into(), ..Default::default() });
        self.objects.len() - 1
    }
    pub fn object_delete(&mut self, index: usize) -> bool {
        if index >= self.objects.len() { return false; }
        self.objects.remove(index);
        if self.active_object >= self.objects.len() { self.active_object = 0; }
        true
    }
    pub fn object_get_named(&self, name: &str) -> Option<&MovieTrackingObject> {
        self.objects.iter().find(|o| o.name == name)
    }
    pub fn object_get_active(&self) -> Option<&MovieTrackingObject> {
        self.objects.get(self.active_object)
    }
    pub fn object_get_camera(&self) -> Option<&MovieTrackingObject> {
        self.objects.iter().find(|o| o.is_camera).or_else(|| self.objects.first())
    }
    pub fn count_selected_tracks_in_active_object(&self) -> usize {
        self.object_get_active().map(|o| count_selected_tracks(&o.tracks)).unwrap_or(0)
    }
    pub fn reconstruction_scale(&mut self, scale: [f32; 3]) {
        let _ = scale; self.dopesheet_dirty = true;
    }
    pub fn dopesheet_tag_update(&mut self) { self.dopesheet_dirty = true; }
    pub fn dopesheet_update(&mut self) { self.dopesheet_dirty = false; }
}
pub fn count_selected_tracks(tracks: &[MovieTrackingTrack]) -> usize {
    tracks.iter().filter(|t| t.selected_area != TRACK_AREA_NONE).count()
}
pub fn tracks_deselect_all(tracks: &mut [MovieTrackingTrack]) {
    for t in tracks { t.deselect(TRACK_AREA_ALL); }
}
pub fn plane_tracks_deselect_all(tracks: &mut [MovieTrackingPlaneTrack]) {
    for t in tracks { t.selected = false; }
}
#[derive(Default)]
pub struct TrackingClipboard { pub tracks: Vec<MovieTrackingTrack> }
impl TrackingClipboard {
    pub fn has_tracks(&self) -> bool { !self.tracks.is_empty() }
    pub fn free(&mut self) { self.tracks.clear(); }
}
#[derive(Clone, Debug, Default)]
pub struct AutoTrackContext { pub started: bool, pub finished: bool, pub steps: i32 }
impl AutoTrackContext {
    pub fn start(&mut self) { self.started = true; }
    pub fn step(&mut self) -> bool { if self.started && !self.finished { self.steps += 1; true } else { false } }
    pub fn finish(&mut self) { self.finished = true; }
}
#[derive(Clone, Debug, Default)]
pub struct MovieReconstructContext { pub error_message: String, pub finished: bool }
impl MovieReconstructContext {
    pub fn finish(&mut self, success: bool) -> bool { self.finished = success; success }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn markers_and_selection() {
        let mut track = MovieTrackingTrack::new("t");
        track.marker_ensure(1).pos = [0.0, 0.0];
        track.marker_ensure(11).pos = [1.0, 0.0];
        assert_eq!(track.pos_at(6), Some([0.5, 0.0]));
        assert!(track.has_enabled_marker_at_frame(1));
        track.selected_area = TRACK_AREA_ALL;
        track.deselect(TRACK_AREA_PAT);
        assert!(track.is_selected(TRACK_AREA_POINT) && !track.is_selected(TRACK_AREA_PAT));
        let mut tr = MovieTracking::default();
        tr.object_add("Camera");
        assert!(tr.object_get_named("Camera").is_some());
    }
}
