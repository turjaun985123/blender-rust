//! Core movie-tracking data operations: tracks, markers, plane
//! tracks, tracking objects, reconstruction cameras, lens
//! distortion, pattern/search image extraction, and the dopesheet.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking.cc";
pub const ORIGINAL_LINES: u32 = 3475;
pub const STATUS: &str =
    "written-partial: libmv distortion replaced by local model equations with iterative \
     inversion; ImBuf/MovieClip/Object/RNA replaced by plain buffers and path strings; \
     grease-pencil mask rasterization from stroke polygons";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACK_DISABLE_RED: i32 = 1 << 2;
pub const TRACK_DISABLE_GREEN: i32 = 1 << 3;
pub const TRACK_DISABLE_BLUE: i32 = 1 << 4;
pub const TRACK_HIDDEN: i32 = 1 << 5;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const TRACK_CUSTOMCOLOR: i32 = 1 << 7;
pub const TRACK_USE_2D_STAB: i32 = 1 << 8;
pub const TRACK_PREVIEW_GRAYSCALE: i32 = 1 << 9;
pub const TRACK_DOPE_SEL: i32 = 1 << 10;
pub const TRACK_PREVIEW_ALPHA: i32 = 1 << 11;
pub const TRACK_USE_2D_STAB_ROT: i32 = 1 << 12;
pub const TRACK_ALGORITHM_FLAG_USE_BRUTE: i32 = 1 << 0;
pub const TRACKING_OBJECT_CAMERA: i32 = 1 << 0;
pub const PLANE_MARKER_DISABLED: i32 = 1 << 0;
pub const PLANE_MARKER_TRACKED: i32 = 1 << 1;
pub const PLANE_TRACK_SELECT: i32 = 1 << 0;
pub const PLANE_TRACK_HIDDEN: i32 = 1 << 1;
pub const PLANE_TRACK_LOCKED: i32 = 1 << 2;
pub const PLANE_TRACK_AUTOKEY: i32 = 1 << 3;
pub const TRACKING_2D_STABILIZATION: i32 = 1 << 0;
pub const TRACKING_SHOW_STAB_TRACKS: i32 = 1 << 5;
pub const TRACKING_FILTER_BILINEAR: i32 = 1;
pub const TRACKING_DOPE_SORT_NAME: i16 = 0;
pub const TRACKING_DOPE_SORT_LONGEST: i16 = 1;
pub const TRACKING_DOPE_SORT_TOTAL: i16 = 2;
pub const TRACKING_DOPE_SORT_AVERAGE_ERROR: i16 = 3;
pub const TRACKING_DOPE_SORT_START: i16 = 4;
pub const TRACKING_DOPE_SORT_END: i16 = 5;
pub const TRACKING_DOPE_SORT_INVERSE: i16 = 1 << 0;
pub const TRACKING_DOPE_SELECTED_ONLY: i16 = 1 << 1;
pub const TRACKING_DOPE_SHOW_HIDDEN: i16 = 1 << 2;
pub const TRACKING_COVERAGE_BAD: i32 = 0;
pub const TRACKING_COVERAGE_ACCEPTABLE: i32 = 1;
pub const TRACKING_COVERAGE_OK: i32 = 2;
pub const CAMERA_UNITS_PX: i16 = 0;
pub const CAMERA_UNITS_MM: i16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TrackArea {
    None = 0,
    Point = 1 << 0,
    Pattern = 1 << 1,
    Search = 1 << 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackClearAction {
    Remained,
    UpTo,
    All,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i16)]
pub enum DistortionModel {
    #[default]
    Polynomial = 0,
    Division = 1,
    Nuke = 2,
    Brown = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub name: String,
    pub offset: [f32; 2],
    pub markers: Vec<Marker>,
    pub bundle_pos: [f32; 3],
    pub error: f32,
    pub flag: i32,
    pub pat_flag: i32,
    pub search_flag: i32,
    pub color: [f32; 3],
    pub frames_limit: i16,
    pub margin: i16,
    pub pattern_match: i16,
    pub motion_model: i16,
    pub algorithm_flag: i32,
    pub minimum_correlation: f32,
    pub weight: f32,
    pub weight_stab: f32,
    /// Mask strokes in unified frame coordinates.
    pub mask_strokes: Vec<Vec<[f32; 2]>>,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            name: String::new(),
            offset: [0.0; 2],
            markers: Vec::new(),
            bundle_pos: [0.0; 3],
            error: 0.0,
            flag: 0,
            pat_flag: 0,
            search_flag: 0,
            color: [0.0; 3],
            frames_limit: 0,
            margin: 0,
            pattern_match: 0,
            motion_model: 0,
            algorithm_flag: 0,
            minimum_correlation: 0.0,
            weight: 0.0,
            weight_stab: 0.0,
            mask_strokes: Vec::new(),
        }
    }
}

impl Track {
    pub fn is_selected(&self) -> bool {
        self.flag & TRACK_SELECT != 0
            || self.pat_flag & TRACK_SELECT != 0
            || self.search_flag & TRACK_SELECT != 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneMarker {
    pub corners: [[f32; 2]; 4],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PlaneTrack {
    pub name: String,
    pub point_track_indices: Vec<usize>,
    pub markers: Vec<PlaneMarker>,
    pub flag: i32,
    pub image_opacity: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ReconstructedCamera {
    pub framenr: i32,
    pub error: f32,
    pub mat: [[f32; 4]; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Reconstruction {
    pub flag: i32,
    pub error: f32,
    pub last_camera: usize,
    pub cameras: Vec<ReconstructedCamera>,
}

#[derive(Clone, Debug, Default)]
pub struct TrackingObject {
    pub name: String,
    pub flag: i32,
    pub scale: f32,
    pub tracks: Vec<Track>,
    pub plane_tracks: Vec<PlaneTrack>,
    pub active_track: Option<usize>,
    pub active_plane_track: Option<usize>,
    pub reconstruction: Reconstruction,
    pub keyframe1: i32,
    pub keyframe2: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub default_motion_model: i16,
    pub default_algorithm_flag: i32,
    pub default_minimum_correlation: f32,
    pub default_pattern_size: i16,
    pub default_search_size: i16,
    pub default_frames_limit: i16,
    pub default_margin: i16,
    pub default_pattern_match: i16,
    pub default_flag: i32,
    pub default_weight: f32,
    pub motion_flag: i32,
    pub speed: i16,
    pub reconstruction_flag: i32,
    pub refine_camera_intrinsics: i32,
    pub dist: f32,
    pub clean_frames: i32,
    pub clean_action: i32,
    pub clean_error: f32,
    pub object_distance: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_motion_model: 0,
            default_algorithm_flag: 0,
            default_minimum_correlation: 0.0,
            default_pattern_size: 0,
            default_search_size: 0,
            default_frames_limit: 0,
            default_margin: 0,
            default_pattern_match: 0,
            default_flag: 0,
            default_weight: 0.0,
            motion_flag: 0,
            speed: 0,
            reconstruction_flag: 0,
            refine_camera_intrinsics: 0,
            dist: 0.0,
            clean_frames: 0,
            clean_action: 0,
            clean_error: 0.0,
            object_distance: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub distortion_model: DistortionModel,
    pub sensor_width: f32,
    pub pixel_aspect: f32,
    pub focal: f32,
    pub units: i16,
    pub principal_point: [f32; 2],
    pub k1: f32,
    pub k2: f32,
    pub k3: f32,
    pub division_k1: f32,
    pub division_k2: f32,
    pub nuke_k1: f32,
    pub nuke_k2: f32,
    pub nuke_p1: f32,
    pub nuke_p2: f32,
    pub brown_k1: f32,
    pub brown_k2: f32,
    pub brown_k3: f32,
    pub brown_k4: f32,
    pub brown_p1: f32,
    pub brown_p2: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            distortion_model: DistortionModel::Polynomial,
            sensor_width: 0.0,
            pixel_aspect: 0.0,
            focal: 0.0,
            units: CAMERA_UNITS_PX,
            principal_point: [0.0; 2],
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            division_k1: 0.0,
            division_k2: 0.0,
            nuke_k1: 0.0,
            nuke_k2: 0.0,
            nuke_p1: 0.0,
            nuke_p2: 0.0,
            brown_k1: 0.0,
            brown_k2: 0.0,
            brown_k3: 0.0,
            brown_k4: 0.0,
            brown_p1: 0.0,
            brown_p2: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stabilization {
    pub flag: i32,
    pub maxscale: f32,
    pub anchor_frame: i32,
    pub target_pos: [f32; 2],
    pub target_rot: f32,
    pub scale: f32,
    pub locinf: f32,
    pub scaleinf: f32,
    pub rotinf: f32,
    pub filter: i32,
}

#[derive(Clone, Debug, Default)]
pub struct DopesheetChannel {
    pub track_index: usize,
    pub object_index: usize,
    pub name: String,
    /// Flattened [start, end) segment pairs.
    pub segments: Vec<i32>,
    pub max_segment: i32,
    pub total_frames: i32,
    pub first_not_disabled_marker_framenr: i32,
    pub last_not_disabled_marker_framenr: i32,
    pub error: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CoverageSegment {
    pub coverage: i32,
    pub start_frame: i32,
    pub end_frame: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Dopesheet {
    pub ok: bool,
    pub sort_method: i16,
    pub flag: i16,
    pub coverage_segments: Vec<CoverageSegment>,
    pub channels: Vec<DopesheetChannel>,
}

#[derive(Clone, Debug, Default)]
pub struct Tracking {
    pub settings: Settings,
    pub camera: Camera,
    pub stabilization: Stabilization,
    pub objects: Vec<TrackingObject>,
    pub objectnr: usize,
    pub stats_message: Option<String>,
    pub dopesheet: Dopesheet,
}

/* ------------------------------------------------------------------ */
/* Copy / free (ownership makes free a drop; copy is deep)             */
/* ------------------------------------------------------------------ */

/// Remaps point-track indices when plane tracks are copied into a
/// list whose point tracks were reordered/filtered.
pub struct TrackingCopyContext {
    pub track_index_map: Vec<Option<usize>>,
}

impl TrackingCopyContext {
    pub fn new() -> Self {
        Self { track_index_map: Vec::new() }
    }
}

impl Default for TrackingCopyContext {
    fn default() -> Self {
        Self::new()
    }
}

pub fn tracking_copy(dst: &mut Tracking, src: &Tracking) {
    *dst = src.clone();
}

pub fn tracking_free(tracking: &mut Tracking) {
    *tracking = Tracking::default();
}

pub fn tracking_settings_init(tracking: &mut Tracking) {
    tracking.camera.sensor_width = 35.0;
    tracking.camera.pixel_aspect = 1.0;
    tracking.camera.units = CAMERA_UNITS_MM;

    tracking.settings.default_motion_model = 0;
    tracking.settings.default_minimum_correlation = 0.75;
    tracking.settings.default_pattern_size = 21;
    tracking.settings.default_search_size = 71;
    tracking.settings.default_algorithm_flag |= TRACK_ALGORITHM_FLAG_USE_BRUTE;
    tracking.settings.default_weight = 1.0;
    tracking.settings.dist = 1.0;
    tracking.settings.object_distance = 1.0;
    tracking.settings.refine_camera_intrinsics = 0;

    tracking.stabilization.scaleinf = 1.0;
    tracking.stabilization.locinf = 1.0;
    tracking.stabilization.rotinf = 1.0;
    tracking.stabilization.anchor_frame = 1;
    tracking.stabilization.target_pos = [0.0, 0.0];
    tracking.stabilization.target_rot = 0.0;
    tracking.stabilization.scale = 1.0;
    tracking.stabilization.maxscale = 2.0;
    tracking.stabilization.filter = TRACKING_FILTER_BILINEAR;
    tracking.stabilization.flag |= TRACKING_SHOW_STAB_TRACKS;

    tracking.dopesheet.sort_method = TRACKING_DOPE_SORT_AVERAGE_ERROR;
    tracking.dopesheet.flag |= TRACKING_DOPE_SORT_INVERSE;

    tracking_object_add(tracking, "Camera");
}

/* ------------------------------------------------------------------ */
/* Matrices / projection                                               */
/* ------------------------------------------------------------------ */

pub type Mat4 = [[f32; 4]; 4];

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f64; 8]; 4];
    for col in 0..4 {
        for row in 0..4 {
            a[row][col] = m[col][row] as f64;
        }
        a[col][4 + col] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for k in 0..8 {
            a[col][k] *= inv;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for k in 0..8 {
                        a[row][k] -= factor * a[col][k];
                    }
                }
            }
        }
    }
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = a[row][4 + col] as f32;
        }
    }
    Some(out)
}

fn perspective_m4(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
    let mut m = [[0.0f32; 4]; 4];
    m[0][0] = 2.0 * near / (right - left);
    m[1][1] = 2.0 * near / (top - bottom);
    m[2][0] = (right + left) / (right - left);
    m[2][1] = (top + bottom) / (top - bottom);
    m[2][2] = -(far + near) / (far - near);
    m[2][3] = -1.0;
    m[3][2] = -2.0 * far * near / (far - near);
    m
}

pub fn principal_point_normalized_to_pixel(
    normalized: [f32; 2],
    width: i32,
    height: i32,
) -> [f32; 2] {
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    [cx + normalized[0] * cx, cy + normalized[1] * cy]
}

pub fn principal_point_pixel_to_normalized(pixel: [f32; 2], width: i32, height: i32) -> [f32; 2] {
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    [(pixel[0] - cx) / cx, (pixel[1] - cy) / cy]
}

pub fn tracking_camera_shift_get(tracking: &Tracking, winx: i32, winy: i32) -> (f32, f32) {
    let principal_px =
        principal_point_normalized_to_pixel(tracking.camera.principal_point, winx, winy);
    let winside = winx.min(winy) as f32;
    (
        (principal_px[0] - winx as f32 / 2.0) / winside,
        (principal_px[1] - winy as f32 / 2.0) / winside,
    )
}

/// Values a scene camera would take from the tracking camera.
#[derive(Clone, Copy, Debug)]
pub struct BlenderCameraSettings {
    pub sensor_x: f32,
    pub lens: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub render_width: i32,
    pub render_height: i32,
    pub pixel_aspect_x: f32,
    pub pixel_aspect_y: f32,
}

pub fn tracking_camera_to_blender(
    tracking: &Tracking,
    width: i32,
    height: i32,
) -> BlenderCameraSettings {
    let (shiftx, shifty) = tracking_camera_shift_get(tracking, width, height);
    BlenderCameraSettings {
        sensor_x: tracking.camera.sensor_width,
        lens: tracking.camera.focal * tracking.camera.sensor_width / width as f32,
        shiftx,
        shifty,
        render_width: width,
        render_height: height,
        pixel_aspect_x: tracking.camera.pixel_aspect,
        pixel_aspect_y: 1.0,
    }
}

pub fn tracking_get_projection_matrix(
    tracking: &Tracking,
    tracking_object: &TrackingObject,
    framenr: i32,
    winx: i32,
    winy: i32,
) -> Mat4 {
    let lens = tracking.camera.focal * tracking.camera.sensor_width / winx as f32;
    let ycor = 1.0 / tracking.camera.pixel_aspect;
    let (shiftx, shifty) = tracking_camera_shift_get(tracking, winx, winy);
    let winside = winx.min(winy) as f32;
    let (clipsta, clipend) = (0.1f32, 1000.0f32);
    let viewfac = if winx >= winy {
        lens * winx as f32 / tracking.camera.sensor_width
    } else {
        ycor * lens * winy as f32 / tracking.camera.sensor_width
    };
    let pixsize = clipsta / viewfac;
    let left = (-0.5 * winx as f32 + shiftx * winside) * pixsize;
    let right = (0.5 * winx as f32 + shiftx * winside) * pixsize;
    let bottom = (-0.5 * ycor * winy as f32 + shifty * winside) * pixsize;
    let top = (0.5 * ycor * winy as f32 + shifty * winside) * pixsize;
    let winmat = perspective_m4(left, right, bottom, top, clipsta, clipend);
    match tracking_camera_get_reconstructed(tracking_object, framenr) {
        Some(camera) => match mat4_invert(&camera.mat) {
            Some(imat) => mat4_mul(&winmat, &imat),
            None => winmat,
        },
        None => winmat,
    }
}

/* ------------------------------------------------------------------ */
/* Clipboard                                                           */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default)]
pub struct TrackingClipboard {
    pub tracks: Vec<Track>,
}

impl TrackingClipboard {
    pub fn free(&mut self) {
        self.tracks.clear();
    }
    pub fn copy_tracks(&mut self, tracks: &[Track]) {
        self.tracks = tracks.to_vec();
    }
    pub fn has_tracks(&self) -> bool {
        !self.tracks.is_empty()
    }
    /// Paste duplicates with uniquified names; returns their indices.
    pub fn paste_tracks(&self, tracksbase: &mut Vec<Track>) -> Vec<usize> {
        let mut indices = Vec::new();
        for track in &self.tracks {
            let mut copy = tracking_track_duplicate(track);
            copy.name = unique_name(tracksbase, None, &copy.name.clone());
            tracksbase.push(copy);
            indices.push(tracksbase.len() - 1);
        }
        indices
    }
}

pub fn unique_name(tracks: &[Track], skip: Option<usize>, base: &str) -> String {
    let taken = |candidate: &str| {
        tracks.iter().enumerate().any(|(i, t)| Some(i) != skip && t.name == candidate)
    };
    if !taken(base) {
        return base.to_string();
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}.{suffix:03}");
        if !taken(&candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

pub fn unique_plane_name(tracks: &[PlaneTrack], skip: Option<usize>, base: &str) -> String {
    let taken = |candidate: &str| {
        tracks.iter().enumerate().any(|(i, t)| Some(i) != skip && t.name == candidate)
    };
    if !taken(base) {
        return base.to_string();
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}.{suffix:03}");
        if !taken(&candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

/* ------------------------------------------------------------------ */
/* Point tracks                                                        */
/* ------------------------------------------------------------------ */

pub fn tracking_track_add_empty(
    settings: &Settings,
    tracksbase: &mut Vec<Track>,
) -> usize {
    let track = Track {
        name: "Track".to_string(),
        motion_model: settings.default_motion_model,
        minimum_correlation: settings.default_minimum_correlation,
        margin: settings.default_margin,
        pattern_match: settings.default_pattern_match,
        frames_limit: settings.default_frames_limit,
        flag: settings.default_flag,
        algorithm_flag: settings.default_algorithm_flag,
        weight: settings.default_weight,
        weight_stab: settings.default_weight,
        ..Track::default()
    };
    tracksbase.push(track);
    let index = tracksbase.len() - 1;
    tracking_track_unique_name(tracksbase, index);
    index
}

#[allow(clippy::too_many_arguments)]
pub fn tracking_track_add(
    settings: &Settings,
    tracksbase: &mut Vec<Track>,
    x: f32,
    y: f32,
    framenr: i32,
    width: i32,
    height: i32,
) -> usize {
    let index = tracking_track_add_empty(settings, tracksbase);
    let half_pattern = settings.default_pattern_size as f32 / 2.0;
    let half_search = settings.default_search_size as f32 / 2.0;
    let pattern_size = [half_pattern / width as f32, half_pattern / height as f32];
    let search_size = [half_search / width as f32, half_search / height as f32];
    let marker = Marker {
        pos: [x, y],
        pattern_corners: [
            [-pattern_size[0], -pattern_size[1]],
            [pattern_size[0], -pattern_size[1]],
            [pattern_size[0], pattern_size[1]],
            [-pattern_size[0], pattern_size[1]],
        ],
        search_min: [-search_size[0], -search_size[1]],
        search_max: search_size,
        framenr,
        flag: 0,
    };
    tracking_marker_insert(&mut tracksbase[index], marker);
    index
}

pub fn tracking_track_duplicate(track: &Track) -> Track {
    let mut copy = track.clone();
    copy.flag &= !TRACK_USE_2D_STAB;
    copy.flag &= !TRACK_USE_2D_STAB_ROT;
    copy
}

pub fn tracking_track_unique_name(tracksbase: &mut [Track], index: usize) {
    let name = unique_name(tracksbase, Some(index), &tracksbase[index].name.clone());
    tracksbase[index].name = name;
}

pub fn tracking_track_first_last_frame_get(track: &Track) -> Option<(i32, i32)> {
    match (track.markers.first(), track.markers.last()) {
        (Some(first), Some(last)) => Some((first.framenr, last.framenr)),
        _ => None,
    }
}

pub fn tracking_tracks_first_last_frame_minmax(tracks: &[&Track]) -> (i32, i32) {
    let mut first = i32::MAX;
    let mut last = i32::MIN;
    for track in tracks {
        if let Some((f, l)) = tracking_track_first_last_frame_get(track) {
            first = first.min(f);
            last = last.max(l);
        }
    }
    (first, last)
}

pub fn tracking_count_selected_tracks_in_list(tracks: &[Track]) -> usize {
    tracks.iter().filter(|t| t.is_selected()).count()
}

pub fn tracking_object_get_active(tracking: &Tracking) -> Option<&TrackingObject> {
    tracking.objects.get(tracking.objectnr)
}

pub fn tracking_count_selected_tracks_in_active_object(tracking: &Tracking) -> usize {
    tracking_object_get_active(tracking)
        .map(|o| tracking_count_selected_tracks_in_list(&o.tracks))
        .unwrap_or(0)
}

pub fn tracking_selected_tracks_in_active_object(tracking: &Tracking) -> Vec<usize> {
    tracking_object_get_active(tracking)
        .map(|o| {
            o.tracks
                .iter()
                .enumerate()
                .filter(|(_, t)| t.is_selected())
                .map(|(i, _)| i)
                .collect()
        })
        .unwrap_or_default()
}

fn area_includes(area: TrackArea, part: TrackArea) -> bool {
    area as i32 & part as i32 != 0
}

pub fn tracking_track_flag_set(track: &mut Track, area: TrackArea, flag: i32) {
    if area == TrackArea::None {
        return;
    }
    if area_includes(area, TrackArea::Point) {
        track.flag |= flag;
    }
    if area_includes(area, TrackArea::Pattern) {
        track.pat_flag |= flag;
    }
    if area_includes(area, TrackArea::Search) {
        track.search_flag |= flag;
    }
}

pub fn tracking_track_flag_clear(track: &mut Track, area: TrackArea, flag: i32) {
    if area == TrackArea::None {
        return;
    }
    if area_includes(area, TrackArea::Point) {
        track.flag &= !flag;
    }
    if area_includes(area, TrackArea::Pattern) {
        track.pat_flag &= !flag;
    }
    if area_includes(area, TrackArea::Search) {
        track.search_flag &= !flag;
    }
}

pub fn tracking_track_has_marker_at_frame(track: &Track, framenr: i32) -> bool {
    tracking_marker_get_exact(track, framenr).is_some()
}

pub fn tracking_track_has_enabled_marker_at_frame(track: &Track, framenr: i32) -> bool {
    tracking_marker_get_exact(track, framenr)
        .map_or(false, |m| m.flag & MARKER_DISABLED == 0)
}

fn marker_insert_disabled(track: &mut Track, ref_marker: &Marker, before: bool, overwrite: bool) {
    let mut marker_new = *ref_marker;
    marker_new.flag &= !MARKER_TRACKED;
    marker_new.flag |= MARKER_DISABLED;
    marker_new.framenr += if before { -1 } else { 1 };
    if overwrite || !tracking_track_has_marker_at_frame(track, marker_new.framenr) {
        tracking_marker_insert(track, marker_new);
    }
}

pub fn tracking_track_path_clear(track: &mut Track, ref_frame: i32, action: TrackClearAction) {
    match action {
        TrackClearAction::Remained => {
            if let Some(pos) = (1..track.markers.len())
                .find(|&a| track.markers[a].framenr > ref_frame)
            {
                track.markers.truncate(pos);
            }
            if let Some(last) = track.markers.last().copied() {
                marker_insert_disabled(track, &last, false, true);
            }
        }
        TrackClearAction::UpTo => {
            if let Some(pos) =
                (0..track.markers.len()).rev().find(|&a| track.markers[a].framenr <= ref_frame)
            {
                track.markers.drain(..pos);
            }
            if let Some(first) = track.markers.first().copied() {
                marker_insert_disabled(track, &first, true, true);
            }
        }
        TrackClearAction::All => {
            if let Some(marker) = tracking_marker_get(track, ref_frame).copied() {
                track.markers.clear();
                tracking_marker_insert(track, marker);
                marker_insert_disabled(track, &marker, true, true);
                marker_insert_disabled(track, &marker, false, true);
            }
        }
    }
}

/// Merge `src` markers into `dst`; overlapping enabled runs blend
/// from one track to the other across the overlap.
pub fn tracking_tracks_join(dst_track: &mut Track, src_track: &Track) {
    let src = &src_track.markers;
    let dst = &dst_track.markers;
    let mut markers: Vec<Marker> = Vec::with_capacity(src.len() + dst.len());
    let (mut a, mut b) = (0usize, 0usize);
    while a < src.len() || b < dst.len() {
        if b >= dst.len() {
            markers.push(src[a]);
            a += 1;
        } else if a >= src.len() {
            markers.push(dst[b]);
            b += 1;
        } else if src[a].framenr < dst[b].framenr {
            markers.push(src[a]);
            a += 1;
        } else if src[a].framenr > dst[b].framenr {
            markers.push(dst[b]);
            b += 1;
        } else {
            let frame = src[a].framenr;
            if src[a].flag & MARKER_DISABLED == 0 && dst[b].flag & MARKER_DISABLED == 0 {
                let inverse = b == 0
                    || dst[b - 1].flag & MARKER_DISABLED != 0
                    || dst[b - 1].framenr != frame - 1;
                let mut len = 0usize;
                while a + len < src.len()
                    && b + len < dst.len()
                    && src[a + len].flag & MARKER_DISABLED == 0
                    && dst[b + len].flag & MARKER_DISABLED == 0
                    && src[a + len].framenr == frame + len as i32
                    && dst[b + len].framenr == frame + len as i32
                {
                    len += 1;
                }
                for j in 0..len {
                    let mut fac = if len > 1 {
                        j as f32 / (len - 1) as f32
                    } else {
                        0.5
                    };
                    if inverse {
                        fac = 1.0 - fac;
                    }
                    let mut marker = dst[b + j];
                    marker.pos = [
                        dst[b + j].pos[0] + (src[a + j].pos[0] - dst[b + j].pos[0]) * fac,
                        dst[b + j].pos[1] + (src[a + j].pos[1] - dst[b + j].pos[1]) * fac,
                    ];
                    markers.push(marker);
                }
                a += len;
                b += len;
            } else if src[a].flag & MARKER_DISABLED == 0 {
                markers.push(src[a]);
                a += 1;
                b += 1;
            } else {
                markers.push(dst[b]);
                a += 1;
                b += 1;
            }
        }
    }
    dst_track.markers = markers;
}

fn accumulate_marker(dst: &mut Marker, src: &Marker) -> bool {
    if src.flag & MARKER_DISABLED != 0 {
        return false;
    }
    dst.pos[0] += src.pos[0];
    dst.pos[1] += src.pos[1];
    for corner in 0..4 {
        dst.pattern_corners[corner][0] += src.pattern_corners[corner][0];
        dst.pattern_corners[corner][1] += src.pattern_corners[corner][1];
    }
    dst.search_min[0] += src.search_min[0];
    dst.search_min[1] += src.search_min[1];
    dst.search_max[0] += src.search_max[0];
    dst.search_max[1] += src.search_max[1];
    true
}

fn multiply_marker(marker: &mut Marker, multiplier: f32) {
    marker.pos = [marker.pos[0] * multiplier, marker.pos[1] * multiplier];
    for corner in marker.pattern_corners.iter_mut() {
        corner[0] *= multiplier;
        corner[1] *= multiplier;
    }
    marker.search_min = [
        marker.search_min[0] * multiplier,
        marker.search_min[1] * multiplier,
    ];
    marker.search_max = [
        marker.search_max[0] * multiplier,
        marker.search_max[1] * multiplier,
    ];
}

/// Average several tracks frame by frame into `dst_track` markers.
pub fn tracking_tracks_average(dst_track: &mut Track, src_tracks: &[&Track]) {
    let mut frames: Vec<i32> = Vec::new();
    for track in src_tracks {
        for marker in &track.markers {
            if !frames.contains(&marker.framenr) {
                frames.push(marker.framenr);
            }
        }
    }
    frames.sort_unstable();
    let mut markers = Vec::new();
    for frame in frames {
        let mut accumulated = Marker { framenr: frame, ..Marker::default() };
        let mut count = 0usize;
        for track in src_tracks {
            if let Some(marker) = tracking_marker_get_exact(track, frame) {
                if accumulate_marker(&mut accumulated, marker) {
                    count += 1;
                }
            }
        }
        if count > 0 {
            multiply_marker(&mut accumulated, 1.0 / count as f32);
            markers.push(accumulated);
        }
    }
    dst_track.markers = markers;
}

pub fn tracking_track_get_for_selection_index(
    tracks: &[Track],
    selection_index: usize,
) -> Option<usize> {
    tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.is_selected())
        .nth(selection_index)
        .map(|(i, _)| i)
}

/* ------------------------------------------------------------------ */
/* Mask / weight / selection                                           */
/* ------------------------------------------------------------------ */

fn point_in_polygon(points: &[[f32; 2]], x: f32, y: f32) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut count = 0usize;
    let mut prev = points.len() - 1;
    for i in 0..points.len() {
        if (points[i][1] < y && points[prev][1] >= y)
            || (points[prev][1] < y && points[i][1] >= y)
        {
            let fac = (y - points[i][1]) / (points[prev][1] - points[i][1]);
            if points[i][0] + fac * (points[prev][0] - points[i][0]) < x {
                count += 1;
            }
        }
        prev = i;
    }
    count % 2 == 1
}

/// Rasterize the track mask over a pixel region relative to the
/// marker center; 1.0 inside a stroke, 0.0 outside.
pub fn tracking_track_get_mask_for_region(
    frame_width: i32,
    frame_height: i32,
    region_min: [f32; 2],
    region_max: [f32; 2],
    track: &Track,
    marker: &Marker,
) -> Vec<f32> {
    let width = (region_max[0] - region_min[0]).ceil() as i32;
    let height = (region_max[1] - region_min[1]).ceil() as i32;
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let mut mask = vec![0.0f32; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let u = marker.pos[0] + (region_min[0] + x as f32 + 0.5) / frame_width as f32;
            let v = marker.pos[1] + (region_min[1] + y as f32 + 0.5) / frame_height as f32;
            if track.mask_strokes.iter().any(|s| point_in_polygon(s, u, v)) {
                mask[(y * width + x) as usize] = 1.0;
            }
        }
    }
    mask
}

pub fn tracking_track_get_mask(
    frame_width: i32,
    frame_height: i32,
    track: &Track,
    marker: &Marker,
) -> Vec<f32> {
    let region_min = [
        marker.search_min[0] * frame_width as f32,
        marker.search_min[1] * frame_height as f32,
    ];
    let region_max = [
        marker.search_max[0] * frame_width as f32,
        marker.search_max[1] * frame_height as f32,
    ];
    tracking_track_get_mask_for_region(
        frame_width,
        frame_height,
        region_min,
        region_max,
        track,
        marker,
    )
}

/// Track weight at a marker, with animated override when supplied.
pub fn tracking_track_get_weight_for_marker<F>(
    track: &Track,
    marker: &Marker,
    animated_weight: Option<F>,
) -> f32
where
    F: Fn(i32) -> f32,
{
    match animated_weight {
        Some(f) => f(marker.framenr),
        None => track.weight,
    }
}

pub fn tracking_track_select(tracksbase: &mut [Track], index: usize, area: TrackArea) {
    tracking_track_flag_set(&mut tracksbase[index], area, TRACK_SELECT);
}

pub fn tracking_track_deselect(track: &mut Track, area: TrackArea) {
    tracking_track_flag_clear(track, area, TRACK_SELECT);
}

pub fn tracking_tracks_deselect_all(tracksbase: &mut [Track]) {
    for track in tracksbase.iter_mut() {
        track.flag &= !TRACK_SELECT;
        track.pat_flag &= !TRACK_SELECT;
        track.search_flag &= !TRACK_SELECT;
    }
}

/* ------------------------------------------------------------------ */
/* Markers                                                             */
/* ------------------------------------------------------------------ */

pub fn tracking_marker_insert(track: &mut Track, marker: Marker) -> usize {
    match track.markers.binary_search_by_key(&marker.framenr, |m| m.framenr) {
        Ok(i) => {
            track.markers[i] = marker;
            i
        }
        Err(i) => {
            track.markers.insert(i, marker);
            i
        }
    }
}

pub fn tracking_marker_delete(track: &mut Track, framenr: i32) {
    if let Some(pos) = track.markers.iter().position(|m| m.framenr == framenr) {
        track.markers.remove(pos);
    }
}

pub fn tracking_marker_pattern_minmax(marker: &Marker) -> ([f32; 2], [f32; 2]) {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for corner in marker.pattern_corners {
        for axis in 0..2 {
            min[axis] = min[axis].min(corner[axis]);
            max[axis] = max[axis].max(corner[axis]);
        }
    }
    (min, max)
}

pub fn tracking_marker_clamp_pattern_position(marker: &mut Marker) {
    let (pat_min, pat_max) = tracking_marker_pattern_minmax(marker);
    for axis in 0..2 {
        if pat_min[axis] < marker.search_min[axis] {
            let shift = marker.search_min[axis] - pat_min[axis];
            for corner in marker.pattern_corners.iter_mut() {
                corner[axis] += shift;
            }
        }
        if pat_max[axis] > marker.search_max[axis] {
            let shift = pat_max[axis] - marker.search_max[axis];
            for corner in marker.pattern_corners.iter_mut() {
                corner[axis] -= shift;
            }
        }
    }
}

pub fn tracking_marker_clamp_search_size(marker: &mut Marker) {
    let (pat_min, pat_max) = tracking_marker_pattern_minmax(marker);
    for axis in 0..2 {
        marker.search_min[axis] = pat_min[axis].min(marker.search_min[axis]);
        marker.search_max[axis] = pat_max[axis].max(marker.search_max[axis]);
    }
}

pub fn tracking_marker_clamp_search_position(marker: &mut Marker) {
    let (pat_min, pat_max) = tracking_marker_pattern_minmax(marker);
    let dim = [
        marker.search_max[0] - marker.search_min[0],
        marker.search_max[1] - marker.search_min[1],
    ];
    for axis in 0..2 {
        if marker.search_min[axis] > pat_min[axis] {
            marker.search_min[axis] = pat_min[axis];
            marker.search_max[axis] = marker.search_min[axis] + dim[axis];
        }
        if marker.search_max[axis] < pat_max[axis] {
            marker.search_max[axis] = pat_max[axis];
            marker.search_min[axis] = marker.search_max[axis] - dim[axis];
        }
    }
}

/// Closest marker; between frames, the one at or before the frame.
pub fn tracking_marker_get(track: &Track, framenr: i32) -> Option<&Marker> {
    if track.markers.is_empty() {
        return None;
    }
    let idx = match track.markers.binary_search_by_key(&framenr, |m| m.framenr) {
        Ok(i) => i,
        Err(0) => 0,
        Err(i) if i >= track.markers.len() => track.markers.len() - 1,
        Err(i) => i - 1,
    };
    Some(&track.markers[idx])
}

pub fn tracking_marker_get_exact(track: &Track, framenr: i32) -> Option<&Marker> {
    tracking_marker_get(track, framenr).filter(|m| m.framenr == framenr)
}

pub fn tracking_marker_ensure(track: &mut Track, framenr: i32) -> usize {
    if let Some(marker) = tracking_marker_get(track, framenr).copied() {
        if marker.framenr != framenr {
            let mut marker_new = marker;
            marker_new.framenr = framenr;
            return tracking_marker_insert(track, marker_new);
        }
        return track.markers.iter().position(|m| m.framenr == framenr).unwrap();
    }
    0
}

fn usable_marker_for_interpolation(
    track: &Track,
    start_index: usize,
    direction: isize,
) -> Option<&Marker> {
    let mut i = start_index as isize;
    while i >= 0 && (i as usize) < track.markers.len() {
        let marker = &track.markers[i as usize];
        if marker.flag & MARKER_DISABLED == 0 {
            return Some(marker);
        }
        i += direction;
    }
    None
}

pub fn tracking_marker_get_interpolated(track: &Track, framenr: i32) -> Option<Marker> {
    let closest = tracking_marker_get(track, framenr)?;
    if closest.framenr == framenr && closest.flag & MARKER_DISABLED == 0 {
        return Some(*closest);
    }
    let closest_index = track.markers.iter().position(|m| m.framenr == closest.framenr)?;
    let left = usable_marker_for_interpolation(track, closest_index, -1)?;
    let right = usable_marker_for_interpolation(track, closest_index + 1, 1)?;
    if left.framenr == right.framenr {
        return Some(*left);
    }
    let factor = (framenr - left.framenr) as f32 / (right.framenr - left.framenr) as f32;
    let lerp2 = |a: [f32; 2], b: [f32; 2]| {
        [a[0] + (b[0] - a[0]) * factor, a[1] + (b[1] - a[1]) * factor]
    };
    let mut out = Marker {
        pos: lerp2(left.pos, right.pos),
        search_min: lerp2(left.search_min, right.search_min),
        search_max: lerp2(left.search_max, right.search_max),
        framenr,
        flag: 0,
        ..Marker::default()
    };
    for i in 0..4 {
        out.pattern_corners[i] = lerp2(left.pattern_corners[i], right.pattern_corners[i]);
    }
    if framenr == left.framenr {
        out.flag = left.flag;
    } else if framenr == right.framenr {
        out.flag = right.flag;
    }
    Some(out)
}

pub fn tracking_marker_get_subframe_position(track: &Track, framenr: f32) -> [f32; 2] {
    let Some(marker) = tracking_marker_get(track, framenr as i32) else {
        return track.offset;
    };
    let index = track.markers.iter().position(|m| m.framenr == marker.framenr).unwrap();
    let mut pos = marker.pos;
    if index + 1 < track.markers.len() {
        let next = &track.markers[index + 1];
        if next.framenr == marker.framenr + 1 {
            let fac = (framenr - framenr as i32 as f32) / (next.framenr - marker.framenr) as f32;
            pos = [
                marker.pos[0] + (next.pos[0] - marker.pos[0]) * fac,
                marker.pos[1] + (next.pos[1] - marker.pos[1]) * fac,
            ];
        }
    }
    [pos[0] + track.offset[0], pos[1] + track.offset[1]]
}

/* ------------------------------------------------------------------ */
/* Plane tracks                                                        */
/* ------------------------------------------------------------------ */

pub fn tracking_plane_track_add(
    plane_tracks_base: &mut Vec<PlaneTrack>,
    tracks: &[Track],
    selected_track_indices: &[usize],
    framenr: i32,
) -> usize {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for &index in selected_track_indices {
        if let Some(marker) = tracks.get(index).and_then(|t| tracking_marker_get(t, framenr)) {
            for axis in 0..2 {
                min[axis] = min[axis].min(marker.pos[axis]);
                max[axis] = max[axis].max(marker.pos[axis]);
            }
        }
    }
    if !min[0].is_finite() {
        min = [0.25, 0.25];
        max = [0.75, 0.75];
    }
    let plane_marker = PlaneMarker {
        corners: [
            [min[0], min[1]],
            [max[0], min[1]],
            [max[0], max[1]],
            [min[0], max[1]],
        ],
        framenr,
        flag: 0,
    };
    let mut plane_track = PlaneTrack {
        name: "Plane Track".to_string(),
        point_track_indices: selected_track_indices.to_vec(),
        markers: vec![plane_marker],
        flag: 0,
        image_opacity: 1.0,
    };
    plane_track.name = unique_plane_name(plane_tracks_base, None, &plane_track.name.clone());
    plane_tracks_base.push(plane_track);
    plane_tracks_base.len() - 1
}

pub fn tracking_plane_track_unique_name(plane_tracks_base: &mut [PlaneTrack], index: usize) {
    let name = unique_plane_name(
        plane_tracks_base,
        Some(index),
        &plane_tracks_base[index].name.clone(),
    );
    plane_tracks_base[index].name = name;
}

pub fn tracking_plane_tracks_deselect_all(plane_tracks_base: &mut [PlaneTrack]) {
    for plane_track in plane_tracks_base.iter_mut() {
        plane_track.flag &= !PLANE_TRACK_SELECT;
    }
}

pub fn tracking_plane_track_has_point_track(plane_track: &PlaneTrack, track_index: usize) -> bool {
    plane_track.point_track_indices.contains(&track_index)
}

pub fn tracking_plane_track_remove_point_track(
    plane_track: &mut PlaneTrack,
    track_index: usize,
) -> bool {
    if let Some(pos) = plane_track
        .point_track_indices
        .iter()
        .position(|&i| i == track_index)
    {
        plane_track.point_track_indices.remove(pos);
        true
    } else {
        false
    }
}

pub fn tracking_plane_tracks_remove_point_track(tracking: &mut Tracking, track_index: usize) {
    for object in tracking.objects.iter_mut() {
        for plane_track in object.plane_tracks.iter_mut() {
            tracking_plane_track_remove_point_track(plane_track, track_index);
        }
    }
}

pub fn tracking_plane_track_replace_point_track(
    plane_track: &mut PlaneTrack,
    old_index: usize,
    new_index: usize,
) {
    for index in plane_track.point_track_indices.iter_mut() {
        if *index == old_index {
            *index = new_index;
        }
    }
}

pub fn tracking_plane_tracks_replace_point_track(
    tracking: &mut Tracking,
    old_index: usize,
    new_index: usize,
) {
    for object in tracking.objects.iter_mut() {
        for plane_track in object.plane_tracks.iter_mut() {
            tracking_plane_track_replace_point_track(plane_track, old_index, new_index);
        }
    }
}

pub fn tracking_plane_marker_insert(plane_track: &mut PlaneTrack, marker: PlaneMarker) -> usize {
    match plane_track.markers.binary_search_by_key(&marker.framenr, |m| m.framenr) {
        Ok(i) => {
            plane_track.markers[i] = marker;
            i
        }
        Err(i) => {
            plane_track.markers.insert(i, marker);
            i
        }
    }
}

pub fn tracking_plane_marker_delete(plane_track: &mut PlaneTrack, framenr: i32) {
    if let Some(pos) = plane_track.markers.iter().position(|m| m.framenr == framenr) {
        plane_track.markers.remove(pos);
    }
}

pub fn tracking_plane_marker_get(plane_track: &PlaneTrack, framenr: i32) -> Option<&PlaneMarker> {
    if plane_track.markers.is_empty() {
        return None;
    }
    let idx = match plane_track.markers.binary_search_by_key(&framenr, |m| m.framenr) {
        Ok(i) => i,
        Err(0) => 0,
        Err(i) if i >= plane_track.markers.len() => plane_track.markers.len() - 1,
        Err(i) => i - 1,
    };
    Some(&plane_track.markers[idx])
}

pub fn tracking_plane_marker_get_exact(
    plane_track: &PlaneTrack,
    framenr: i32,
) -> Option<&PlaneMarker> {
    tracking_plane_marker_get(plane_track, framenr).filter(|m| m.framenr == framenr)
}

pub fn tracking_plane_marker_ensure(plane_track: &mut PlaneTrack, framenr: i32) -> usize {
    if let Some(marker) = tracking_plane_marker_get(plane_track, framenr).copied() {
        if marker.framenr != framenr {
            let mut marker_new = marker;
            marker_new.framenr = framenr;
            return tracking_plane_marker_insert(plane_track, marker_new);
        }
        return plane_track.markers.iter().position(|m| m.framenr == framenr).unwrap();
    }
    0
}

pub fn tracking_plane_marker_get_subframe_corners(
    plane_track: &PlaneTrack,
    framenr: f32,
) -> [[f32; 2]; 4] {
    let Some(marker) = tracking_plane_marker_get(plane_track, framenr as i32) else {
        return [[0.0; 2]; 4];
    };
    let index = plane_track.markers.iter().position(|m| m.framenr == marker.framenr).unwrap();
    let mut corners = marker.corners;
    if index + 1 < plane_track.markers.len() {
        let next = &plane_track.markers[index + 1];
        if next.framenr == marker.framenr + 1 {
            let fac = (framenr - framenr as i32 as f32) / (next.framenr - marker.framenr) as f32;
            for i in 0..4 {
                for axis in 0..2 {
                    corners[i][axis] += (next.corners[i][axis] - corners[i][axis]) * fac;
                }
            }
        }
    }
    corners
}

/* ------------------------------------------------------------------ */
/* Tracking objects                                                    */
/* ------------------------------------------------------------------ */

pub fn tracking_object_add(tracking: &mut Tracking, name: &str) -> usize {
    let mut object = TrackingObject {
        name: name.to_string(),
        scale: 1.0,
        ..TrackingObject::default()
    };
    if tracking.objects.is_empty() {
        object.flag |= TRACKING_OBJECT_CAMERA;
    }
    tracking.objects.push(object);
    let index = tracking.objects.len() - 1;
    tracking_object_unique_name(tracking, index);
    index
}

pub fn tracking_object_delete(tracking: &mut Tracking, object_index: usize) -> bool {
    if object_index >= tracking.objects.len() {
        return false;
    }
    // The camera object cannot be deleted while others remain.
    if tracking.objects[object_index].flag & TRACKING_OBJECT_CAMERA != 0
        && tracking.objects.len() > 1
    {
        return false;
    }
    tracking.objects.remove(object_index);
    if tracking.objectnr >= tracking.objects.len() && tracking.objectnr > 0 {
        tracking.objectnr -= 1;
    }
    true
}

pub fn tracking_object_unique_name(tracking: &mut Tracking, index: usize) {
    let base = tracking.objects[index].name.clone();
    let taken = |candidate: &str, tracking: &Tracking| {
        tracking
            .objects
            .iter()
            .enumerate()
            .any(|(i, o)| i != index && o.name == candidate)
    };
    if !taken(&base, tracking) {
        return;
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}.{suffix:03}");
        if !taken(&candidate, tracking) {
            tracking.objects[index].name = candidate;
            return;
        }
        suffix += 1;
    }
}

pub fn tracking_object_get_named<'a>(
    tracking: &'a Tracking,
    name: &str,
) -> Option<&'a TrackingObject> {
    tracking.objects.iter().find(|o| o.name == name)
}

pub fn tracking_object_get_camera(tracking: &Tracking) -> Option<&TrackingObject> {
    tracking
        .objects
        .iter()
        .find(|o| o.flag & TRACKING_OBJECT_CAMERA != 0)
        .or_else(|| tracking.objects.first())
}

pub fn tracking_object_find_track_with_name(
    object: &TrackingObject,
    name: &str,
) -> Option<usize> {
    object.tracks.iter().position(|t| t.name == name)
}

pub fn tracking_object_find_plane_track_with_name(
    object: &TrackingObject,
    name: &str,
) -> Option<usize> {
    object.plane_tracks.iter().position(|t| t.name == name)
}

pub fn tracking_find_object_for_track(
    tracking: &Tracking,
    track_name: &str,
) -> Option<usize> {
    tracking
        .objects
        .iter()
        .position(|o| o.tracks.iter().any(|t| t.name == track_name))
}

pub fn tracking_find_object_for_plane_track(
    tracking: &Tracking,
    plane_track_name: &str,
) -> Option<usize> {
    tracking
        .objects
        .iter()
        .position(|o| o.plane_tracks.iter().any(|t| t.name == plane_track_name))
}

/* ------------------------------------------------------------------ */
/* Reconstructed cameras                                               */
/* ------------------------------------------------------------------ */

fn reconstructed_camera_index_get(
    reconstruction: &Reconstruction,
    framenr: i32,
    nearest: bool,
) -> Option<usize> {
    let cameras = &reconstruction.cameras;
    if cameras.is_empty() {
        return None;
    }
    if framenr < cameras[0].framenr {
        return if nearest { Some(0) } else { None };
    }
    if framenr > cameras[cameras.len() - 1].framenr {
        return if nearest { Some(cameras.len() - 1) } else { None };
    }
    match cameras.binary_search_by_key(&framenr, |c| c.framenr) {
        Ok(i) => Some(i),
        Err(i) => {
            if nearest {
                Some(i - 1)
            } else {
                None
            }
        }
    }
}

pub fn tracking_camera_get_reconstructed(
    object: &TrackingObject,
    framenr: i32,
) -> Option<&ReconstructedCamera> {
    let index = reconstructed_camera_index_get(&object.reconstruction, framenr, false)?;
    Some(&object.reconstruction.cameras[index])
}

fn reconstructed_camera_scale_set(object: &TrackingObject, mat: &mut Mat4) {
    if object.flag & TRACKING_OBJECT_CAMERA == 0 && object.scale != 0.0 {
        let mut smat = mat4_identity();
        let inv = 1.0 / object.scale;
        smat[0][0] = inv;
        smat[1][1] = inv;
        smat[2][2] = inv;
        *mat = mat4_mul(mat, &smat);
    }
}

pub fn tracking_camera_get_reconstructed_interpolate(
    object: &TrackingObject,
    framenr: f32,
) -> Mat4 {
    let cameras = &object.reconstruction.cameras;
    let Some(index) =
        reconstructed_camera_index_get(&object.reconstruction, framenr as i32, true)
    else {
        return mat4_identity();
    };
    let mut mat = if index + 1 < cameras.len() && cameras[index].framenr as f32 != framenr {
        let t = (framenr - cameras[index].framenr as f32)
            / (cameras[index + 1].framenr - cameras[index].framenr) as f32;
        let mut blended = [[0.0f32; 4]; 4];
        for col in 0..4 {
            for row in 0..4 {
                blended[col][row] = cameras[index].mat[col][row]
                    + (cameras[index + 1].mat[col][row] - cameras[index].mat[col][row]) * t;
            }
        }
        blended
    } else {
        cameras[index].mat
    };
    reconstructed_camera_scale_set(object, &mut mat);
    mat
}

pub fn tracking_camera_principal_point_pixel_get(
    tracking: &Tracking,
    frame_width: i32,
    frame_height: i32,
) -> [f32; 2] {
    principal_point_normalized_to_pixel(
        tracking.camera.principal_point,
        frame_width,
        frame_height,
    )
}

pub fn tracking_camera_principal_point_pixel_set(
    tracking: &mut Tracking,
    principal_point_pixel: [f32; 2],
    frame_width: i32,
    frame_height: i32,
) {
    tracking.camera.principal_point =
        principal_point_pixel_to_normalized(principal_point_pixel, frame_width, frame_height);
}

pub fn tracking_camera_distortion_equal(a: &Camera, b: &Camera) -> bool {
    if a.pixel_aspect != b.pixel_aspect
        || a.focal != b.focal
        || a.principal_point != b.principal_point
        || a.distortion_model != b.distortion_model
    {
        return false;
    }
    match a.distortion_model {
        DistortionModel::Polynomial => a.k1 == b.k1 && a.k2 == b.k2 && a.k3 == b.k3,
        DistortionModel::Division => {
            a.division_k1 == b.division_k1 && a.division_k2 == b.division_k2
        }
        DistortionModel::Nuke => {
            a.nuke_k1 == b.nuke_k1
                && a.nuke_k2 == b.nuke_k2
                && a.nuke_p1 == b.nuke_p1
                && a.nuke_p2 == b.nuke_p2
        }
        DistortionModel::Brown => {
            a.brown_k1 == b.brown_k1
                && a.brown_k2 == b.brown_k2
                && a.brown_k3 == b.brown_k3
                && a.brown_k4 == b.brown_k4
                && a.brown_p1 == b.brown_p1
                && a.brown_p2 == b.brown_p2
        }
    }
}

pub fn tracking_camera_distortion_hash(camera: &Camera) -> u64 {
    let mut hasher = DefaultHasher::new();
    (camera.distortion_model as i16).hash(&mut hasher);
    camera.pixel_aspect.to_bits().hash(&mut hasher);
    camera.focal.to_bits().hash(&mut hasher);
    for v in camera.principal_point {
        v.to_bits().hash(&mut hasher);
    }
    let coefficients: &[f32] = match camera.distortion_model {
        DistortionModel::Polynomial => &[camera.k1, camera.k2, camera.k3],
        DistortionModel::Division => &[camera.division_k1, camera.division_k2],
        DistortionModel::Nuke => &[camera.nuke_k1, camera.nuke_k2, camera.nuke_p1, camera.nuke_p2],
        DistortionModel::Brown => &[
            camera.brown_k1,
            camera.brown_k2,
            camera.brown_k3,
            camera.brown_k4,
            camera.brown_p1,
            camera.brown_p2,
        ],
    };
    for v in coefficients {
        v.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

/* ------------------------------------------------------------------ */
/* Distortion                                                          */
/* ------------------------------------------------------------------ */

/// Lens distortion state for one calibration size.
#[derive(Clone, Copy, Debug)]
pub struct MovieDistortion {
    pub camera: Camera,
    pub principal_px: [f32; 2],
    pub calibration_width: i32,
    pub calibration_height: i32,
}

pub fn tracking_distortion_new(
    tracking: &Tracking,
    calibration_width: i32,
    calibration_height: i32,
) -> MovieDistortion {
    MovieDistortion {
        camera: tracking.camera,
        principal_px: principal_point_normalized_to_pixel(
            tracking.camera.principal_point,
            calibration_width,
            calibration_height,
        ),
        calibration_width,
        calibration_height,
    }
}

pub fn tracking_distortion_update(
    distortion: &mut MovieDistortion,
    tracking: &Tracking,
    calibration_width: i32,
    calibration_height: i32,
) {
    *distortion = tracking_distortion_new(tracking, calibration_width, calibration_height);
}

pub fn tracking_distortion_copy(distortion: &MovieDistortion) -> MovieDistortion {
    *distortion
}

/// Normalized camera coordinates for a pixel point.
fn pixel_to_normalized(distortion: &MovieDistortion, px: [f32; 2]) -> [f64; 2] {
    let focal = distortion.camera.focal.max(1e-6) as f64;
    [
        (px[0] as f64 - distortion.principal_px[0] as f64) / focal,
        (px[1] as f64 - distortion.principal_px[1] as f64)
            / (focal / distortion.camera.pixel_aspect.max(1e-6) as f64),
    ]
}

fn normalized_to_pixel(distortion: &MovieDistortion, n: [f64; 2]) -> [f32; 2] {
    let focal = distortion.camera.focal.max(1e-6) as f64;
    [
        (n[0] * focal + distortion.principal_px[0] as f64) as f32,
        (n[1] * focal / distortion.camera.pixel_aspect.max(1e-6) as f64
            + distortion.principal_px[1] as f64) as f32,
    ]
}

/// Forward distortion in normalized coordinates, per model.
fn distort_normalized(camera: &Camera, p: [f64; 2]) -> [f64; 2] {
    let r2 = p[0] * p[0] + p[1] * p[1];
    match camera.distortion_model {
        DistortionModel::Polynomial => {
            let factor = 1.0
                + camera.k1 as f64 * r2
                + camera.k2 as f64 * r2 * r2
                + camera.k3 as f64 * r2 * r2 * r2;
            [p[0] * factor, p[1] * factor]
        }
        DistortionModel::Division => {
            let denom = 1.0 + camera.division_k1 as f64 * r2 + camera.division_k2 as f64 * r2 * r2;
            [p[0] / denom, p[1] / denom]
        }
        DistortionModel::Nuke => {
            // Nuke model: radial term plus decentering terms.
            let radial = 1.0 + camera.nuke_k1 as f64 * r2 + camera.nuke_k2 as f64 * r2 * r2;
            let dx = camera.nuke_p1 as f64 * (r2 + 2.0 * p[0] * p[0])
                + 2.0 * camera.nuke_p2 as f64 * p[0] * p[1];
            let dy = camera.nuke_p2 as f64 * (r2 + 2.0 * p[1] * p[1])
                + 2.0 * camera.nuke_p1 as f64 * p[0] * p[1];
            [p[0] * radial + dx, p[1] * radial + dy]
        }
        DistortionModel::Brown => {
            let r4 = r2 * r2;
            let radial = (1.0
                + camera.brown_k1 as f64 * r2
                + camera.brown_k2 as f64 * r4
                + camera.brown_k3 as f64 * r4 * r2)
                / (1.0 + camera.brown_k4 as f64 * r2);
            let dx = 2.0 * camera.brown_p1 as f64 * p[0] * p[1]
                + camera.brown_p2 as f64 * (r2 + 2.0 * p[0] * p[0]);
            let dy = camera.brown_p1 as f64 * (r2 + 2.0 * p[1] * p[1])
                + 2.0 * camera.brown_p2 as f64 * p[0] * p[1];
            [p[0] * radial + dx, p[1] * radial + dy]
        }
    }
}

/// Invert forward distortion by fixed-point iteration.
fn undistort_normalized(camera: &Camera, distorted: [f64; 2]) -> [f64; 2] {
    let mut guess = distorted;
    for _ in 0..50 {
        let mapped = distort_normalized(camera, guess);
        let delta = [distorted[0] - mapped[0], distorted[1] - mapped[1]];
        guess[0] += delta[0];
        guess[1] += delta[1];
        if delta[0].abs() < 1e-12 && delta[1].abs() < 1e-12 {
            break;
        }
    }
    guess
}

/// Distort a point given in unified (0..1) frame coordinates.
pub fn tracking_distortion_distort_v2(
    distortion: &MovieDistortion,
    width: i32,
    height: i32,
    point: [f32; 2],
) -> [f32; 2] {
    let px = [point[0] * width as f32, point[1] * height as f32];
    let n = pixel_to_normalized(distortion, px);
    let d = distort_normalized(&distortion.camera, n);
    let out_px = normalized_to_pixel(distortion, d);
    [out_px[0] / width as f32, out_px[1] / height as f32]
}

pub fn tracking_distortion_undistort_v2(
    distortion: &MovieDistortion,
    width: i32,
    height: i32,
    point: [f32; 2],
) -> [f32; 2] {
    let px = [point[0] * width as f32, point[1] * height as f32];
    let n = pixel_to_normalized(distortion, px);
    let u = undistort_normalized(&distortion.camera, n);
    let out_px = normalized_to_pixel(distortion, u);
    [out_px[0] / width as f32, out_px[1] / height as f32]
}

pub fn tracking_distort_v2(
    tracking: &Tracking,
    width: i32,
    height: i32,
    point: [f32; 2],
) -> [f32; 2] {
    let distortion = tracking_distortion_new(tracking, width, height);
    tracking_distortion_distort_v2(&distortion, width, height, point)
}

pub fn tracking_undistort_v2(
    tracking: &Tracking,
    width: i32,
    height: i32,
    point: [f32; 2],
) -> [f32; 2] {
    let distortion = tracking_distortion_new(tracking, width, height);
    tracking_distortion_undistort_v2(&distortion, width, height, point)
}

/* ------------------------------------------------------------------ */
/* Image buffers                                                       */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub struct FloatImage {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub buffer: Vec<f32>,
}

impl FloatImage {
    pub fn new(width: i32, height: i32, channels: i32) -> Self {
        Self {
            width,
            height,
            channels,
            buffer: vec![0.0; (width.max(0) * height.max(0) * channels.max(0)) as usize],
        }
    }
    fn sample_bilinear(&self, x: f32, y: f32) -> Vec<f32> {
        let channels = self.channels.max(1) as usize;
        let mut out = vec![0.0f32; channels];
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        for (dx, dy, w) in [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ] {
            let sx = x0 + dx;
            let sy = y0 + dy;
            if sx >= 0 && sy >= 0 && sx < self.width && sy < self.height {
                let i = ((sy * self.width + sx) as usize) * channels;
                for c in 0..channels {
                    out[c] += self.buffer[i + c] * w;
                }
            }
        }
        out
    }
}

/// Warp a whole frame through distortion (`undistort` selects the
/// direction): each output pixel samples the input at the mapped
/// position.
pub fn tracking_distortion_exec(
    distortion: &MovieDistortion,
    input: &FloatImage,
    undistort: bool,
) -> FloatImage {
    let mut out = FloatImage::new(input.width, input.height, input.channels);
    let channels = input.channels.max(1) as usize;
    for y in 0..input.height {
        for x in 0..input.width {
            let unified = [
                (x as f32 + 0.5) / input.width as f32,
                (y as f32 + 0.5) / input.height as f32,
            ];
            // To undistort the image, sample where the distorted
            // version of this output point lives, and vice versa.
            let src = if undistort {
                tracking_distortion_distort_v2(distortion, input.width, input.height, unified)
            } else {
                tracking_distortion_undistort_v2(distortion, input.width, input.height, unified)
            };
            let sample = input.sample_bilinear(
                src[0] * input.width as f32 - 0.5,
                src[1] * input.height as f32 - 0.5,
            );
            let i = ((y * input.width + x) as usize) * channels;
            out.buffer[i..i + channels].copy_from_slice(&sample);
        }
    }
    out
}

pub fn tracking_undistort_frame(tracking: &Tracking, input: &FloatImage) -> FloatImage {
    let distortion = tracking_distortion_new(tracking, input.width, input.height);
    tracking_distortion_exec(&distortion, input, true)
}

pub fn tracking_distort_frame(tracking: &Tracking, input: &FloatImage) -> FloatImage {
    let distortion = tracking_distortion_new(tracking, input.width, input.height);
    tracking_distortion_exec(&distortion, input, false)
}

fn disable_imbuf_channels(image: &mut FloatImage, track: &Track) {
    let channels = image.channels.max(1) as usize;
    let disabled = [
        track.flag & TRACK_DISABLE_RED != 0,
        track.flag & TRACK_DISABLE_GREEN != 0,
        track.flag & TRACK_DISABLE_BLUE != 0,
    ];
    for pixel in image.buffer.chunks_exact_mut(channels) {
        for c in 0..3.min(channels) {
            if disabled[c] {
                pixel[c] = 0.0;
            }
        }
        if track.flag & TRACK_PREVIEW_GRAYSCALE != 0 && channels >= 3 {
            let gray = 0.2126 * pixel[0] + 0.7152 * pixel[1] + 0.0722 * pixel[2];
            pixel[0] = gray;
            pixel[1] = gray;
            pixel[2] = gray;
        }
        if track.flag & TRACK_PREVIEW_ALPHA != 0 && channels >= 4 {
            pixel[0] = pixel[3];
            pixel[1] = pixel[3];
            pixel[2] = pixel[3];
        }
    }
}

pub fn tracking_disable_channels(image: &mut FloatImage, track: &Track) {
    disable_imbuf_channels(image, track);
}

/// Sample the pattern area into a square-ish preview image, warped
/// by the pattern corners (bilinear quad mapping).
pub fn tracking_sample_pattern(
    frame: &FloatImage,
    marker: &Marker,
    sample_width: i32,
    sample_height: i32,
) -> FloatImage {
    let mut out = FloatImage::new(sample_width, sample_height, frame.channels);
    let channels = frame.channels.max(1) as usize;
    let corners_px: [[f32; 2]; 4] = marker.pattern_corners.map(|c| {
        [
            (marker.pos[0] + c[0]) * frame.width as f32,
            (marker.pos[1] + c[1]) * frame.height as f32,
        ]
    });
    for y in 0..sample_height {
        for x in 0..sample_width {
            let u = if sample_width > 1 {
                x as f32 / (sample_width - 1) as f32
            } else {
                0.5
            };
            let v = if sample_height > 1 {
                y as f32 / (sample_height - 1) as f32
            } else {
                0.5
            };
            // Bilinear interpolation across the quad (0,1 bottom;
            // 3,2 top).
            let bottom = [
                corners_px[0][0] + (corners_px[1][0] - corners_px[0][0]) * u,
                corners_px[0][1] + (corners_px[1][1] - corners_px[0][1]) * u,
            ];
            let top = [
                corners_px[3][0] + (corners_px[2][0] - corners_px[3][0]) * u,
                corners_px[3][1] + (corners_px[2][1] - corners_px[3][1]) * u,
            ];
            let sx = bottom[0] + (top[0] - bottom[0]) * v;
            let sy = bottom[1] + (top[1] - bottom[1]) * v;
            let sample = frame.sample_bilinear(sx - 0.5, sy - 0.5);
            let i = ((y * sample_width + x) as usize) * channels;
            out.buffer[i..i + channels].copy_from_slice(&sample);
        }
    }
    out
}

fn crop_unified_region(
    frame: &FloatImage,
    min: [f32; 2],
    max: [f32; 2],
) -> FloatImage {
    let min_px = [
        (min[0] * frame.width as f32).floor() as i32,
        (min[1] * frame.height as f32).floor() as i32,
    ];
    let max_px = [
        (max[0] * frame.width as f32).ceil() as i32,
        (max[1] * frame.height as f32).ceil() as i32,
    ];
    let width = (max_px[0] - min_px[0]).max(0);
    let height = (max_px[1] - min_px[1]).max(0);
    let mut out = FloatImage::new(width, height, frame.channels);
    let channels = frame.channels.max(1) as usize;
    for y in 0..height {
        for x in 0..width {
            let sx = min_px[0] + x;
            let sy = min_px[1] + y;
            if sx >= 0 && sy >= 0 && sx < frame.width && sy < frame.height {
                let src = ((sy * frame.width + sx) as usize) * channels;
                let dst = ((y * width + x) as usize) * channels;
                out.buffer[dst..dst + channels]
                    .copy_from_slice(&frame.buffer[src..src + channels]);
            }
        }
    }
    out
}

pub fn tracking_get_pattern_imbuf(
    frame: &FloatImage,
    track: &Track,
    marker: &Marker,
    apply_channels: bool,
) -> FloatImage {
    let (pat_min, pat_max) = tracking_marker_pattern_minmax(marker);
    let mut image = crop_unified_region(
        frame,
        [marker.pos[0] + pat_min[0], marker.pos[1] + pat_min[1]],
        [marker.pos[0] + pat_max[0], marker.pos[1] + pat_max[1]],
    );
    if apply_channels {
        disable_imbuf_channels(&mut image, track);
    }
    image
}

pub fn tracking_get_search_imbuf(
    frame: &FloatImage,
    track: &Track,
    marker: &Marker,
    apply_channels: bool,
) -> FloatImage {
    let mut image = crop_unified_region(
        frame,
        [marker.pos[0] + marker.search_min[0], marker.pos[1] + marker.search_min[1]],
        [marker.pos[0] + marker.search_max[0], marker.pos[1] + marker.search_max[1]],
    );
    if apply_channels {
        disable_imbuf_channels(&mut image, track);
    }
    image
}

fn plane_marker_size_len_in_pixels(
    a: [f32; 2],
    b: [f32; 2],
    width: i32,
    height: i32,
) -> i32 {
    let dx = (b[0] - a[0]) * width as f32;
    let dy = (b[1] - a[1]) * height as f32;
    (dx * dx + dy * dy).sqrt() as i32
}

/// Warp the plane quad into a rectangular preview sized by its
/// longest edges.
pub fn tracking_get_plane_imbuf(frame: &FloatImage, plane_marker: &PlaneMarker) -> FloatImage {
    let c = plane_marker.corners;
    let width = plane_marker_size_len_in_pixels(c[0], c[1], frame.width, frame.height)
        .max(plane_marker_size_len_in_pixels(c[3], c[2], frame.width, frame.height))
        .max(1);
    let height = plane_marker_size_len_in_pixels(c[0], c[3], frame.width, frame.height)
        .max(plane_marker_size_len_in_pixels(c[1], c[2], frame.width, frame.height))
        .max(1);
    let marker = Marker {
        pos: [0.0, 0.0],
        pattern_corners: c,
        ..Marker::default()
    };
    tracking_sample_pattern(frame, &marker, width, height)
}

/* ------------------------------------------------------------------ */
/* Dopesheet                                                           */
/* ------------------------------------------------------------------ */

fn dopesheet_channel_segments_calc(channel: &mut DopesheetChannel, track: &Track) {
    channel.segments.clear();
    channel.max_segment = 0;
    channel.total_frames = 0;
    channel.first_not_disabled_marker_framenr = 0;
    channel.last_not_disabled_marker_framenr = 0;
    let mut first_set = false;
    let mut segment_start: Option<i32> = None;
    let mut prev_frame = 0;
    for marker in &track.markers {
        if marker.flag & MARKER_DISABLED != 0 {
            if let Some(start) = segment_start.take() {
                let len = prev_frame - start + 1;
                channel.segments.push(start);
                channel.segments.push(start + len);
                channel.max_segment = channel.max_segment.max(len);
            }
            continue;
        }
        if !first_set {
            channel.first_not_disabled_marker_framenr = marker.framenr;
            first_set = true;
        }
        channel.last_not_disabled_marker_framenr = marker.framenr;
        channel.total_frames += 1;
        match segment_start {
            None => segment_start = Some(marker.framenr),
            Some(start) => {
                if marker.framenr != prev_frame + 1 {
                    let len = prev_frame - start + 1;
                    channel.segments.push(start);
                    channel.segments.push(start + len);
                    channel.max_segment = channel.max_segment.max(len);
                    segment_start = Some(marker.framenr);
                }
            }
        }
        prev_frame = marker.framenr;
    }
    if let Some(start) = segment_start {
        let len = prev_frame - start + 1;
        channel.segments.push(start);
        channel.segments.push(start + len);
        channel.max_segment = channel.max_segment.max(len);
    }
}

fn dopesheet_channels_calc(tracking: &mut Tracking) {
    let mut channels = Vec::new();
    for (object_index, object) in tracking.objects.iter().enumerate() {
        for (track_index, track) in object.tracks.iter().enumerate() {
            if tracking.dopesheet.flag & TRACKING_DOPE_SELECTED_ONLY != 0
                && !track.is_selected()
            {
                continue;
            }
            if tracking.dopesheet.flag & TRACKING_DOPE_SHOW_HIDDEN == 0
                && track.flag & TRACK_HIDDEN != 0
            {
                continue;
            }
            let mut channel = DopesheetChannel {
                track_index,
                object_index,
                name: format!("{} ({:.4})", track.name, track.error),
                error: track.error,
                ..DopesheetChannel::default()
            };
            dopesheet_channel_segments_calc(&mut channel, track);
            channels.push(channel);
        }
    }
    tracking.dopesheet.channels = channels;
}

fn dopesheet_channels_sort(tracking: &mut Tracking) {
    let method = tracking.dopesheet.sort_method;
    let inverse = tracking.dopesheet.flag & TRACKING_DOPE_SORT_INVERSE != 0;
    tracking.dopesheet.channels.sort_by(|a, b| {
        let ordering = match method {
            TRACKING_DOPE_SORT_LONGEST => a.max_segment.cmp(&b.max_segment),
            TRACKING_DOPE_SORT_TOTAL => a.total_frames.cmp(&b.total_frames),
            TRACKING_DOPE_SORT_AVERAGE_ERROR => {
                a.error.partial_cmp(&b.error).unwrap_or(std::cmp::Ordering::Equal)
            }
            TRACKING_DOPE_SORT_START => a
                .first_not_disabled_marker_framenr
                .cmp(&b.first_not_disabled_marker_framenr),
            TRACKING_DOPE_SORT_END => a
                .last_not_disabled_marker_framenr
                .cmp(&b.last_not_disabled_marker_framenr),
            _ => a.name.cmp(&b.name),
        };
        if inverse {
            ordering.reverse()
        } else {
            ordering
        }
    });
}

fn coverage_from_count(count: i32) -> i32 {
    if count < 8 {
        TRACKING_COVERAGE_BAD
    } else if count < 16 {
        TRACKING_COVERAGE_ACCEPTABLE
    } else {
        TRACKING_COVERAGE_OK
    }
}

fn dopesheet_calc_coverage(tracking: &mut Tracking) {
    tracking.dopesheet.coverage_segments.clear();
    let mut start_frame = i32::MAX;
    let mut end_frame = i32::MIN;
    for object in &tracking.objects {
        for track in &object.tracks {
            for marker in &track.markers {
                if marker.flag & MARKER_DISABLED == 0 {
                    start_frame = start_frame.min(marker.framenr);
                    end_frame = end_frame.max(marker.framenr);
                }
            }
        }
    }
    if start_frame > end_frame {
        return;
    }
    let frames = (end_frame - start_frame + 1) as usize;
    let mut per_frame_counter = vec![0i32; frames];
    for object in &tracking.objects {
        for track in &object.tracks {
            for marker in &track.markers {
                if marker.flag & MARKER_DISABLED == 0 {
                    per_frame_counter[(marker.framenr - start_frame) as usize] += 1;
                }
            }
        }
    }
    let mut prev_coverage = coverage_from_count(per_frame_counter[0]);
    if per_frame_counter[0] == 0 {
        prev_coverage = TRACKING_COVERAGE_OK;
    }
    let mut last_segment_frame = start_frame;
    for i in 0..frames {
        let mut coverage = coverage_from_count(per_frame_counter[i]);
        if i == frames - 1 && per_frame_counter[i] == 0 {
            coverage = TRACKING_COVERAGE_OK;
        }
        if coverage != prev_coverage || i == frames - 1 {
            let end_segment_frame = if i == frames - 1 && coverage == prev_coverage {
                i as i32 + start_frame
            } else {
                i as i32 - 1 + start_frame
            };
            tracking.dopesheet.coverage_segments.push(CoverageSegment {
                coverage: prev_coverage,
                start_frame: last_segment_frame,
                end_frame: end_segment_frame,
            });
            last_segment_frame = i as i32 + start_frame;
            prev_coverage = coverage;
        }
    }
}

pub fn tracking_dopesheet_tag_update(tracking: &mut Tracking) {
    tracking.dopesheet.ok = false;
}

pub fn tracking_dopesheet_update(tracking: &mut Tracking) {
    if tracking.dopesheet.ok {
        return;
    }
    dopesheet_channels_calc(tracking);
    dopesheet_channels_sort(tracking);
    dopesheet_calc_coverage(tracking);
    tracking.dopesheet.ok = true;
}

/* ------------------------------------------------------------------ */
/* RNA paths                                                           */
/* ------------------------------------------------------------------ */

pub fn tracking_get_rna_path_prefix_for_track(
    tracking: &Tracking,
    object_index: usize,
    track_index: usize,
) -> String {
    let object = &tracking.objects[object_index];
    if object.flag & TRACKING_OBJECT_CAMERA != 0 {
        format!("tracking.tracks[\"{}\"]", object.tracks[track_index].name)
    } else {
        format!(
            "tracking.objects[\"{}\"].tracks[\"{}\"]",
            object.name, object.tracks[track_index].name
        )
    }
}

pub fn tracking_get_rna_path_for_track(
    tracking: &Tracking,
    object_index: usize,
    track_index: usize,
    property: &str,
) -> String {
    format!(
        "{}.{}",
        tracking_get_rna_path_prefix_for_track(tracking, object_index, track_index),
        property
    )
}

pub fn tracking_get_rna_path_prefix_for_plane_track(
    tracking: &Tracking,
    object_index: usize,
    plane_track_index: usize,
) -> String {
    let object = &tracking.objects[object_index];
    if object.flag & TRACKING_OBJECT_CAMERA != 0 {
        format!(
            "tracking.plane_tracks[\"{}\"]",
            object.plane_tracks[plane_track_index].name
        )
    } else {
        format!(
            "tracking.objects[\"{}\"].plane_tracks[\"{}\"]",
            object.name, object.plane_tracks[plane_track_index].name
        )
    }
}

pub fn tracking_get_rna_path_for_plane_track(
    tracking: &Tracking,
    object_index: usize,
    plane_track_index: usize,
    property: &str,
) -> String {
    format!(
        "{}.{}",
        tracking_get_rna_path_prefix_for_plane_track(tracking, object_index, plane_track_index),
        property
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initialized_tracking() -> Tracking {
        let mut tracking = Tracking::default();
        tracking_settings_init(&mut tracking);
        tracking
    }

    #[test]
    fn settings_init_defaults() {
        let tracking = initialized_tracking();
        assert_eq!(tracking.camera.sensor_width, 35.0);
        assert_eq!(tracking.settings.default_pattern_size, 21);
        assert_eq!(tracking.settings.default_search_size, 71);
        assert_eq!(tracking.objects.len(), 1);
        assert_eq!(tracking.objects[0].name, "Camera");
        assert_eq!(
            tracking.dopesheet.sort_method,
            TRACKING_DOPE_SORT_AVERAGE_ERROR
        );
    }

    #[test]
    fn track_add_unique_names_and_marker() {
        let tracking = initialized_tracking();
        let mut tracks = Vec::new();
        let a = tracking_track_add(&tracking.settings, &mut tracks, 0.5, 0.5, 1, 100, 100);
        let b = tracking_track_add(&tracking.settings, &mut tracks, 0.6, 0.5, 1, 100, 100);
        assert_eq!(tracks[a].name, "Track");
        assert_eq!(tracks[b].name, "Track.001");
        assert_eq!(tracks[a].markers.len(), 1);
        assert!((tracks[a].markers[0].pattern_corners[2][0] - 0.105).abs() < 1e-6);
    }

    #[test]
    fn marker_insert_delete_interpolate() {
        let mut track = Track::default();
        tracking_marker_insert(
            &mut track,
            Marker { pos: [0.0, 0.0], framenr: 1, ..Marker::default() },
        );
        tracking_marker_insert(
            &mut track,
            Marker { pos: [1.0, 0.5], framenr: 11, ..Marker::default() },
        );
        let mid = tracking_marker_get_interpolated(&track, 6).unwrap();
        assert!((mid.pos[0] - 0.5).abs() < 1e-6);
        tracking_marker_delete(&mut track, 1);
        assert_eq!(track.markers.len(), 1);
    }

    #[test]
    fn path_clear_all_keeps_ref_with_disabled_neighbours() {
        let mut track = Track::default();
        for frame in 1..=5 {
            tracking_marker_insert(
                &mut track,
                Marker { pos: [frame as f32, 0.0], framenr: frame, ..Marker::default() },
            );
        }
        tracking_track_path_clear(&mut track, 3, TrackClearAction::All);
        assert_eq!(track.markers.len(), 3);
        assert_eq!(track.markers[1].framenr, 3);
        assert_eq!(track.markers[0].flag & MARKER_DISABLED, MARKER_DISABLED);
        assert_eq!(track.markers[2].flag & MARKER_DISABLED, MARKER_DISABLED);
    }

    #[test]
    fn tracks_join_blends_overlap() {
        let mut dst = Track::default();
        let mut src = Track::default();
        for frame in 1..=3 {
            tracking_marker_insert(
                &mut dst,
                Marker { pos: [0.0, 0.0], framenr: frame, ..Marker::default() },
            );
            tracking_marker_insert(
                &mut src,
                Marker { pos: [1.0, 0.0], framenr: frame, ..Marker::default() },
            );
        }
        tracking_tracks_join(&mut dst, &src);
        assert_eq!(dst.markers.len(), 3);
        assert!((dst.markers[1].pos[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn distortion_round_trip_polynomial() {
        let mut tracking = initialized_tracking();
        tracking.camera.focal = 1000.0;
        tracking.camera.k1 = -0.1;
        tracking.camera.k2 = 0.01;
        let point = [0.7, 0.6];
        let distorted = tracking_distort_v2(&tracking, 1920, 1080, point);
        let back = tracking_undistort_v2(&tracking, 1920, 1080, distorted);
        assert!((back[0] - point[0]).abs() < 1e-4, "{back:?}");
        assert!((back[1] - point[1]).abs() < 1e-4);
        assert!(tracking_camera_distortion_equal(&tracking.camera, &tracking.camera));
        assert_eq!(
            tracking_camera_distortion_hash(&tracking.camera),
            tracking_camera_distortion_hash(&tracking.camera)
        );
    }

    #[test]
    fn dopesheet_channels_and_coverage() {
        let mut tracking = initialized_tracking();
        let object = &mut tracking.objects[0];
        for i in 0..10 {
            let mut track = Track { name: format!("T{i}"), ..Track::default() };
            for frame in 1..=5 {
                tracking_marker_insert(
                    &mut track,
                    Marker { framenr: frame, ..Marker::default() },
                );
            }
            object.tracks.push(track);
        }
        tracking_dopesheet_tag_update(&mut tracking);
        tracking_dopesheet_update(&mut tracking);
        assert!(tracking.dopesheet.ok);
        assert_eq!(tracking.dopesheet.channels.len(), 10);
        assert_eq!(tracking.dopesheet.channels[0].max_segment, 5);
        assert_eq!(
            tracking.dopesheet.coverage_segments[0].coverage,
            TRACKING_COVERAGE_ACCEPTABLE
        );
    }

    #[test]
    fn plane_track_add_and_marker_ensure() {
        let mut tracks = Vec::new();
        let settings = Settings::default();
        tracking_track_add(&settings, &mut tracks, 0.25, 0.25, 1, 100, 100);
        tracking_track_add(&settings, &mut tracks, 0.75, 0.75, 1, 100, 100);
        let mut plane_tracks = Vec::new();
        let index = tracking_plane_track_add(&mut plane_tracks, &tracks, &[0, 1], 1);
        assert_eq!(plane_tracks[index].markers[0].corners[2], [0.75, 0.75]);
        tracking_plane_marker_ensure(&mut plane_tracks[index], 5);
        assert_eq!(plane_tracks[index].markers.len(), 2);
        assert!(tracking_plane_track_has_point_track(&plane_tracks[index], 1));
        assert!(tracking_plane_track_remove_point_track(&mut plane_tracks[index], 1));
    }

    #[test]
    fn reconstructed_camera_interpolation() {
        let mut object = TrackingObject {
            flag: TRACKING_OBJECT_CAMERA,
            ..TrackingObject::default()
        };
        let mut mat = mat4_identity();
        mat[3][0] = 2.0;
        object.reconstruction.cameras = vec![
            ReconstructedCamera { framenr: 1, error: 0.0, mat: mat4_identity() },
            ReconstructedCamera { framenr: 11, error: 0.0, mat },
        ];
        let mid = tracking_camera_get_reconstructed_interpolate(&object, 6.0);
        assert!((mid[3][0] - 1.0).abs() < 1e-6);
        assert!(tracking_camera_get_reconstructed(&object, 5).is_none());
    }
}
