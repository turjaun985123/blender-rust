//! Automatic movie-clip tracking context: converts DNA markers to
//! libmv markers, steps all trackable tracks one frame at a time
//! (forward or backward), and synchronises results back into DNA
//! tracks, inserting disabled markers at segment ends.
//!
//! Flag values verified against DNA_tracking_types.h.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_auto.cc";
pub const ORIGINAL_LINES: u32 = 903;
pub const STATUS: &str = "written-partial: libmv autotrack/region tracker and movie-clip image accessor/cache injected as traits; parallel step replaced by sequential loop; plane-track motion update reduced to callback list";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_DISABLE_RED: i32 = 1 << 2;
pub const TRACK_DISABLE_GREEN: i32 = 1 << 3;
pub const TRACK_DISABLE_BLUE: i32 = 1 << 4;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_MATCH_KEYFRAME: i32 = 0;
pub const TRACK_MATCH_PREVIOUS_FRAME: i32 = 1;
pub const PLANE_TRACK_AUTOKEY: i32 = 1 << 3;
pub const SELECT: i32 = 1;

pub mod libmv {
    pub const MARKER_SOURCE_MANUAL: i32 = 0;
    pub const MARKER_SOURCE_TRACKED: i32 = 1;
    pub const MARKER_STATUS_UNKNOWN: i32 = 0;
    pub const MARKER_MODEL_TYPE_POINT: i32 = 0;
    pub const MARKER_CHANNEL_R: i32 = 1 << 0;
    pub const MARKER_CHANNEL_G: i32 = 1 << 1;
    pub const MARKER_CHANNEL_B: i32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovieTrackingMarker {
    pub framenr: i32,
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub flag: i32,
}

#[derive(Clone, Debug)]
pub struct MovieTrackingTrack {
    pub name: String,
    pub markers: Vec<MovieTrackingMarker>,
    pub flag: i32,
    /// Selection flag (SELECT bit in DNA `flag` of track's `flag` field
    /// is stored separately upstream; modelled as bool + SELECT const).
    pub selected: bool,
    pub pattern_match: i32,
    pub margin: i32,
}
impl MovieTrackingTrack {
    /// Marker at or before frame (BKE_tracking_marker_get semantics:
    /// nearest marker not after the requested frame, else first).
    pub fn marker_get(&self, frame: i32) -> Option<&MovieTrackingMarker> {
        if self.markers.is_empty() {
            return None;
        }
        let mut best = &self.markers[0];
        for m in &self.markers {
            if m.framenr <= frame && m.framenr >= best.framenr {
                best = m;
            }
        }
        Some(best)
    }
    pub fn marker_get_exact(&self, frame: i32) -> Option<&MovieTrackingMarker> {
        self.markers.iter().find(|m| m.framenr == frame)
    }
    /// Insert keeping markers sorted by frame, replacing same frame.
    pub fn marker_insert(&mut self, marker: MovieTrackingMarker) {
        match self.markers.iter().position(|m| m.framenr >= marker.framenr) {
            Some(i) if self.markers[i].framenr == marker.framenr => {
                self.markers[i] = marker;
            }
            Some(i) => self.markers.insert(i, marker),
            None => self.markers.push(marker),
        }
    }
    /// Keyframed marker: last manual (non-tracked) marker at or before
    /// frame when tracking forward; mirrored when backwards.
    pub fn keyframed_marker(&self, frame: i32, backwards: bool) -> Option<&MovieTrackingMarker> {
        let manual = self
            .markers
            .iter()
            .filter(|m| m.flag & MARKER_TRACKED == 0);
        if backwards {
            manual
                .filter(|m| m.framenr >= frame)
                .min_by_key(|m| m.framenr)
                .or_else(|| self.marker_get(frame))
        } else {
            manual
                .filter(|m| m.framenr <= frame)
                .max_by_key(|m| m.framenr)
                .or_else(|| self.marker_get(frame))
        }
    }
}

/// Insert a disabled copy of `marker` one frame beyond it in the
/// tracking direction (tracking_marker_insert_disabled).
pub fn tracking_marker_insert_disabled(
    track: &mut MovieTrackingTrack,
    marker: &MovieTrackingMarker,
    backwards: bool,
) {
    let mut disabled = *marker;
    disabled.framenr += if backwards { -1 } else { 1 };
    disabled.flag |= MARKER_DISABLED;
    // Don't overwrite an existing enabled marker at that frame.
    if let Some(existing) = track.marker_get_exact(disabled.framenr) {
        if existing.flag & MARKER_DISABLED == 0 {
            return;
        }
    }
    track.marker_insert(disabled);
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LibmvMarker {
    pub clip: i32,
    pub frame: i32,
    pub track: i32,
    pub center: [f32; 2],
    pub patch: [[f32; 2]; 4],
    pub search_region_min: [f32; 2],
    pub search_region_max: [f32; 2],
    pub weight: f32,
    pub source: i32,
    pub status: i32,
    pub model_type: i32,
    pub model_id: i32,
    pub reference_clip: i32,
    pub reference_frame: i32,
    pub disabled_channels: i32,
}

// --- Coordinate conversion (half-pixel offset between conventions) ---

pub fn normalized_to_libmv_frame(normalized: [f32; 2], dims: [i32; 2]) -> [f32; 2] {
    [
        normalized[0] * dims[0] as f32 - 0.5,
        normalized[1] * dims[1] as f32 - 0.5,
    ]
}
pub fn normalized_relative_to_libmv_frame(
    normalized: [f32; 2],
    origin: [f32; 2],
    dims: [i32; 2],
) -> [f32; 2] {
    [
        (normalized[0] + origin[0]) * dims[0] as f32 - 0.5,
        (normalized[1] + origin[1]) * dims[1] as f32 - 0.5,
    ]
}
pub fn libmv_frame_to_normalized(frame: [f32; 2], dims: [i32; 2]) -> [f32; 2] {
    [
        (frame[0] + 0.5) / dims[0] as f32,
        (frame[1] + 0.5) / dims[1] as f32,
    ]
}
pub fn libmv_frame_to_normalized_relative(
    frame: [f32; 2],
    origin: [f32; 2],
    dims: [i32; 2],
) -> [f32; 2] {
    [
        (frame[0] - origin[0]) / dims[0] as f32,
        (frame[1] - origin[1]) / dims[1] as f32,
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn dna_marker_to_libmv_marker(
    track: &MovieTrackingTrack,
    marker: &MovieTrackingMarker,
    clip: i32,
    track_index: i32,
    frame_width: i32,
    frame_height: i32,
    backwards: bool,
) -> LibmvMarker {
    let dims = [frame_width, frame_height];
    let mut out = LibmvMarker {
        clip,
        frame: marker.framenr,
        track: track_index,
        center: normalized_to_libmv_frame(marker.pos, dims),
        weight: 1.0,
        source: if marker.flag & MARKER_TRACKED != 0 {
            libmv::MARKER_SOURCE_TRACKED
        } else {
            libmv::MARKER_SOURCE_MANUAL
        },
        status: libmv::MARKER_STATUS_UNKNOWN,
        model_type: libmv::MARKER_MODEL_TYPE_POINT,
        model_id: 0,
        reference_clip: clip,
        ..Default::default()
    };
    for i in 0..4 {
        out.patch[i] =
            normalized_relative_to_libmv_frame(marker.pattern_corners[i], marker.pos, dims);
    }
    out.search_region_min =
        normalized_relative_to_libmv_frame(marker.search_min, marker.pos, dims);
    out.search_region_max =
        normalized_relative_to_libmv_frame(marker.search_max, marker.pos, dims);
    out.reference_frame = if track.pattern_match == TRACK_MATCH_KEYFRAME {
        track
            .keyframed_marker(marker.framenr, backwards)
            .map(|m| m.framenr)
            .unwrap_or(marker.framenr)
    } else if backwards {
        marker.framenr - 1
    } else {
        marker.framenr
    };
    out.disabled_channels = (if track.flag & TRACK_DISABLE_RED != 0 {
        libmv::MARKER_CHANNEL_R
    } else {
        0
    }) | (if track.flag & TRACK_DISABLE_GREEN != 0 {
        libmv::MARKER_CHANNEL_G
    } else {
        0
    }) | (if track.flag & TRACK_DISABLE_BLUE != 0 {
        libmv::MARKER_CHANNEL_B
    } else {
        0
    });
    out
}

pub fn libmv_marker_to_dna_marker(
    m: &LibmvMarker,
    frame_width: i32,
    frame_height: i32,
) -> MovieTrackingMarker {
    let dims = [frame_width, frame_height];
    let mut marker = MovieTrackingMarker {
        framenr: m.frame,
        pos: libmv_frame_to_normalized(m.center, dims),
        flag: 0,
        ..Default::default()
    };
    for i in 0..4 {
        marker.pattern_corners[i] =
            libmv_frame_to_normalized_relative(m.patch[i], m.center, dims);
    }
    marker.search_min =
        libmv_frame_to_normalized_relative(m.search_region_min, m.center, dims);
    marker.search_max =
        libmv_frame_to_normalized_relative(m.search_region_max, m.center, dims);
    if m.source == libmv::MARKER_SOURCE_TRACKED {
        marker.flag |= MARKER_TRACKED;
    }
    marker
}

/// False when the marker patch crosses the allowed frame margin.
pub fn tracking_check_marker_margin(
    m: &LibmvMarker,
    margin: i32,
    frame_width: i32,
    frame_height: i32,
) -> bool {
    let mut patch_min = [f32::MAX; 2];
    let mut patch_max = [f32::MIN; 2];
    for p in &m.patch {
        for i in 0..2 {
            patch_min[i] = patch_min[i].min(p[i]);
            patch_max[i] = patch_max[i].max(p[i]);
        }
    }
    let margin_left = (m.center[0] - patch_min[0]).max(margin as f32);
    let margin_top = (patch_max[1] - m.center[1]).max(margin as f32);
    let margin_right = (patch_max[0] - m.center[0]).max(margin as f32);
    let margin_bottom = (m.center[1] - patch_min[1]).max(margin as f32);
    !(m.center[0] < margin_left
        || m.center[0] > frame_width as f32 - margin_right
        || m.center[1] < margin_bottom
        || m.center[1] > frame_height as f32 - margin_top)
}

// --- Context ---

#[derive(Clone, Copy, Debug, Default)]
pub struct TrackRegionOptions {
    pub use_brute: bool,
    pub minimum_correlation: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TrackRegionResult {
    pub correlation: f32,
}

/// libmv autotrack surface.
pub trait AutoTracker {
    fn set_markers(&mut self, markers: &[LibmvMarker]);
    fn add_marker(&mut self, marker: &LibmvMarker);
    fn get_marker(&self, clip: i32, frame: i32, track: i32) -> Option<LibmvMarker>;
    /// Track `marker` (frame already advanced) in place; true on success.
    fn track_marker(
        &mut self,
        options: &TrackRegionOptions,
        marker: &mut LibmvMarker,
    ) -> (bool, TrackRegionResult);
}

#[derive(Clone, Debug)]
pub struct AutoTrackClip {
    pub width: i32,
    pub height: i32,
    /// Scene frame -> clip frame offset (remap functions upstream).
    pub frame_offset: i32,
}
impl AutoTrackClip {
    pub fn remap_scene_to_clip(&self, scene_frame: i32) -> i32 {
        scene_frame + self.frame_offset
    }
    pub fn remap_clip_to_scene(&self, clip_frame: i32) -> i32 {
        clip_frame - self.frame_offset
    }
}

#[derive(Clone, Debug)]
pub struct AutoTrackTrack {
    pub clip_index: usize,
    pub track_index: usize, // index into context tracks vec
    pub options: TrackRegionOptions,
    pub is_trackable: bool,
}

#[derive(Clone, Debug)]
pub struct AutoTrackTrackingResult {
    pub success: bool,
    pub libmv_marker: LibmvMarker,
    pub result: TrackRegionResult,
}

pub struct AutoTrackContext<T> {
    pub start_scene_frame: i32,
    pub is_backwards: bool,
    pub clips: Vec<AutoTrackClip>,
    pub tracks: Vec<MovieTrackingTrack>,
    pub all_autotrack_tracks: Vec<AutoTrackTrack>,
    pub autotrack: T,
    pub autotrack_markers: Vec<LibmvMarker>,
    pub results_to_sync: Vec<AutoTrackTrackingResult>,
    pub synchronized_scene_frame: i32,
    /// Keyframe image buffers pinned at start (ids; released on free).
    pub referenced_image_buffers: Vec<usize>,
    pub plane_tracks_to_update: Vec<usize>,
}

pub fn autotrack_is_marker_usable(marker: &MovieTrackingMarker) -> bool {
    marker.flag & MARKER_DISABLED == 0
}

impl<T: AutoTracker> AutoTrackContext<T> {
    pub fn new(
        clip: AutoTrackClip,
        tracks: Vec<MovieTrackingTrack>,
        start_scene_frame: i32,
        is_backwards: bool,
        mut autotrack: T,
        configure_options: impl Fn(&MovieTrackingTrack, bool) -> TrackRegionOptions,
    ) -> Self {
        let clip_frame = clip.remap_scene_to_clip(start_scene_frame);
        let mut all = Vec::with_capacity(tracks.len());
        for (i, track) in tracks.iter().enumerate() {
            let is_trackable = track.selected
                && track.flag & (TRACK_LOCKED | TRACK_HIDDEN) == 0
                && track
                    .marker_get(clip_frame)
                    .map(autotrack_is_marker_usable)
                    .unwrap_or(false);
            all.push(AutoTrackTrack {
                clip_index: 0,
                track_index: i,
                options: configure_options(track, is_backwards),
                is_trackable,
            });
        }
        // Seed libmv with every usable marker of every track.
        let mut seed = Vec::new();
        for (i, track) in tracks.iter().enumerate() {
            for marker in &track.markers {
                if autotrack_is_marker_usable(marker) {
                    seed.push(dna_marker_to_libmv_marker(
                        track,
                        marker,
                        0,
                        i as i32,
                        clip.width,
                        clip.height,
                        is_backwards,
                    ));
                }
            }
        }
        autotrack.set_markers(&seed);
        // Current markers for trackable tracks.
        let mut markers = Vec::new();
        for at in &all {
            if !at.is_trackable {
                continue;
            }
            let track = &tracks[at.track_index];
            if let Some(marker) = track.marker_get(clip_frame) {
                markers.push(dna_marker_to_libmv_marker(
                    track,
                    marker,
                    0,
                    at.track_index as i32,
                    clip.width,
                    clip.height,
                    is_backwards,
                ));
            }
        }
        Self {
            start_scene_frame,
            is_backwards,
            clips: vec![clip],
            tracks,
            all_autotrack_tracks: all,
            autotrack,
            autotrack_markers: markers,
            results_to_sync: Vec::new(),
            synchronized_scene_frame: start_scene_frame,
            referenced_image_buffers: Vec::new(),
            plane_tracks_to_update: Vec::new(),
        }
    }

    pub fn count_all_usable_markers(&self) -> usize {
        self.tracks
            .iter()
            .flat_map(|t| t.markers.iter())
            .filter(|m| autotrack_is_marker_usable(m))
            .count()
    }
    pub fn count_trackable_markers(&self) -> usize {
        self.all_autotrack_tracks
            .iter()
            .filter(|t| t.is_trackable)
            .count()
    }

    /// Pin keyframe image buffers. `acquire` stands in for
    /// BKE_movieclip_get_ibuf + IB_PERSISTENT flagging.
    pub fn start(&mut self, mut acquire: impl FnMut(i32, i32) -> usize) {
        self.referenced_image_buffers.clear();
        for marker in &self.autotrack_markers {
            let track = &self.tracks[marker.track as usize];
            if track.pattern_match != TRACK_MATCH_KEYFRAME {
                continue;
            }
            let clip = &self.clips[marker.clip as usize];
            let scene_frame = clip.remap_clip_to_scene(marker.reference_frame);
            let id = acquire(marker.clip, scene_frame);
            self.referenced_image_buffers.push(id);
        }
    }

    fn step_one(&mut self, marker_index: usize) -> Option<AutoTrackTrackingResult> {
        let current = self.autotrack_markers[marker_index];
        let frame_delta = if self.is_backwards { -1 } else { 1 };
        let clip = &self.clips[current.clip as usize];
        let at = &self.all_autotrack_tracks[current.track as usize];
        let track = &self.tracks[at.track_index];
        if !tracking_check_marker_margin(&current, track.margin, clip.width, clip.height) {
            return None;
        }
        let new_frame = current.frame + frame_delta;
        let mut marker = current;
        marker.frame = new_frame;
        if track.pattern_match == TRACK_MATCH_KEYFRAME {
            marker.reference_frame = current.reference_frame;
            let _reference = self.autotrack.get_marker(
                current.clip,
                marker.reference_frame,
                current.track,
            );
        } else {
            debug_assert_eq!(track.pattern_match, TRACK_MATCH_PREVIOUS_FRAME);
            marker.reference_frame = current.frame;
        }
        let options = at.options;
        let (success, result) = self.autotrack.track_marker(&options, &mut marker);
        if !success {
            // Restore input position at the new frame.
            marker = current;
            marker.frame = new_frame;
        }
        Some(AutoTrackTrackingResult {
            success,
            libmv_marker: marker,
            result,
        })
    }

    /// One tracking step for all current markers. False when nothing
    /// left to track.
    pub fn step(&mut self) -> bool {
        if self.autotrack_markers.is_empty() {
            return false;
        }
        let mut results = Vec::new();
        for i in 0..self.autotrack_markers.len() {
            if let Some(r) = self.step_one(i) {
                results.push(r);
            }
        }
        self.autotrack_markers.clear();
        for r in &results {
            if r.success {
                self.autotrack.add_marker(&r.libmv_marker);
                self.autotrack_markers.push(r.libmv_marker);
            }
        }
        self.results_to_sync.extend(results);
        true
    }

    /// Copy pending results into DNA tracks.
    pub fn sync(&mut self) {
        let frame_delta = if self.is_backwards { -1 } else { 1 };
        let results = std::mem::take(&mut self.results_to_sync);
        for result in results {
            let m = result.libmv_marker;
            let clip = self.clips[m.clip as usize].clone();
            let start_clip_frame = clip.remap_scene_to_clip(self.start_scene_frame);
            let first_result_frame = start_clip_frame + frame_delta;
            let mut marker = libmv_marker_to_dna_marker(&m, clip.width, clip.height);
            if !result.success {
                marker.flag |= MARKER_DISABLED;
            }
            let track = &mut self.tracks[m.track as usize];
            track.marker_insert(marker);
            tracking_marker_insert_disabled(track, &marker, self.is_backwards);
            if marker.framenr == first_result_frame {
                if let Some(prev) = track
                    .marker_get_exact(marker.framenr - frame_delta)
                    .copied()
                {
                    tracking_marker_insert_disabled(track, &prev, !self.is_backwards);
                }
            }
            let scene_frame = clip.remap_clip_to_scene(marker.framenr);
            if self.is_backwards {
                self.synchronized_scene_frame =
                    self.synchronized_scene_frame.min(scene_frame);
            } else {
                self.synchronized_scene_frame =
                    self.synchronized_scene_frame.max(scene_frame);
            }
        }
    }

    pub fn sync_user_frame(&self) -> i32 {
        self.synchronized_scene_frame
    }

    /// Plane tracks (not autokeyed) containing a tracked point track
    /// need motion recomputed from the start frame; returns their ids.
    pub fn finish(
        &mut self,
        plane_tracks: &[(i32, Vec<usize>)], // (flag, point track indices)
    ) -> Vec<usize> {
        let mut updated = Vec::new();
        for (pi, (flag, point_tracks)) in plane_tracks.iter().enumerate() {
            if flag & PLANE_TRACK_AUTOKEY != 0 {
                continue;
            }
            let hit = point_tracks.iter().any(|&ti| {
                self.all_autotrack_tracks
                    .get(ti)
                    .map(|at| at.is_trackable)
                    .unwrap_or(false)
            });
            if hit {
                updated.push(pi);
            }
        }
        self.plane_tracks_to_update = updated.clone();
        updated
    }

    pub fn free(&mut self, mut release: impl FnMut(usize)) {
        for id in self.referenced_image_buffers.drain(..) {
            release(id);
        }
        self.autotrack_markers.clear();
        self.results_to_sync.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct ShiftTracker {
        markers: Vec<LibmvMarker>,
    }
    impl AutoTracker for ShiftTracker {
        fn set_markers(&mut self, markers: &[LibmvMarker]) {
            self.markers = markers.to_vec();
        }
        fn add_marker(&mut self, marker: &LibmvMarker) {
            self.markers.push(*marker);
        }
        fn get_marker(&self, clip: i32, frame: i32, track: i32) -> Option<LibmvMarker> {
            self.markers
                .iter()
                .find(|m| m.clip == clip && m.frame == frame && m.track == track)
                .copied()
        }
        fn track_marker(
            &mut self,
            _o: &TrackRegionOptions,
            marker: &mut LibmvMarker,
        ) -> (bool, TrackRegionResult) {
            marker.center[0] += 10.0;
            for p in marker.patch.iter_mut() {
                p[0] += 10.0;
            }
            marker.source = libmv::MARKER_SOURCE_TRACKED;
            (true, TrackRegionResult { correlation: 0.99 })
        }
    }

    fn track() -> MovieTrackingTrack {
        MovieTrackingTrack {
            name: "T".into(),
            markers: vec![MovieTrackingMarker {
                framenr: 1,
                pos: [0.5, 0.5],
                pattern_corners: [[-0.05, -0.05], [0.05, -0.05], [0.05, 0.05], [-0.05, 0.05]],
                search_min: [-0.1, -0.1],
                search_max: [0.1, 0.1],
                flag: 0,
            }],
            flag: 0,
            selected: true,
            pattern_match: TRACK_MATCH_PREVIOUS_FRAME,
            margin: 0,
        }
    }

    #[test]
    fn coordinate_round_trip() {
        let dims = [1920, 1080];
        let f = normalized_to_libmv_frame([0.5, 0.5], dims);
        assert_eq!(f, [959.5, 539.5]);
        assert_eq!(libmv_frame_to_normalized(f, dims), [0.5, 0.5]);
        let t = track();
        let lm = dna_marker_to_libmv_marker(&t, &t.markers[0], 0, 0, 1920, 1080, false);
        let back = libmv_marker_to_dna_marker(&lm, 1920, 1080);
        assert!((back.pos[0] - 0.5).abs() < 1e-6);
        assert!((back.pattern_corners[2][0] - 0.05).abs() < 1e-6);
    }

    #[test]
    fn step_and_sync() {
        let clip = AutoTrackClip {
            width: 1920,
            height: 1080,
            frame_offset: 0,
        };
        let mut ctx = AutoTrackContext::new(
            clip,
            vec![track()],
            1,
            false,
            ShiftTracker::default(),
            |_, _| TrackRegionOptions::default(),
        );
        assert_eq!(ctx.count_trackable_markers(), 1);
        assert!(ctx.step());
        ctx.sync();
        let markers = &ctx.tracks[0].markers;
        // frame 0 disabled (before first), 1 manual, 2 tracked, 3 disabled
        let frames: Vec<i32> = markers.iter().map(|m| m.framenr).collect();
        assert_eq!(frames, vec![0, 1, 2, 3]);
        assert!(markers[2].flag & MARKER_TRACKED != 0);
        assert!(markers[3].flag & MARKER_DISABLED != 0);
        assert!(markers[2].pos[0] > 0.5);
        assert_eq!(ctx.sync_user_frame(), 2);
    }

    #[test]
    fn margin_rejects_edge_marker() {
        let mut t = track();
        t.markers[0].pos = [0.001, 0.5];
        let lm = dna_marker_to_libmv_marker(&t, &t.markers[0], 0, 0, 1920, 1080, false);
        assert!(!tracking_check_marker_margin(&lm, 0, 1920, 1080));
    }
}
