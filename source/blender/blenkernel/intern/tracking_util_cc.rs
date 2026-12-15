// Tracking utilities: the working-copy track map used while a
// tracking job runs, marker coordinate-space transforms, camera
// intrinsics conversion, and the frame accessor serving images and
// masks to the solver backend.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_util.cc";
pub const ORIGINAL_LINES: u32 = 927;
pub const STATUS: &str =
    "written-partial: libmv frame-accessor transform/downscale handled locally (box \
     downscale, region crop, grayscale); MovieClip/ImBuf fetching and grease-pencil mask \
     rasterization replaced by caller-supplied frames and stroke polygons";

pub const MAX_ACCESSOR_CLIP: usize = 64;
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_ALGORITHM_FLAG_USE_MASK: i32 = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Track {
    pub name: String,
    pub markers: Vec<Marker>,
    pub flag: i32,
    pub pat_flag: i32,
    pub search_flag: i32,
    pub offset: [f32; 2],
    pub algorithm_flag: i32,
    /// Mask strokes in unified frame coordinates.
    pub mask_strokes: Vec<Vec<[f32; 2]>>,
}

impl Track {
    pub fn marker_get(&self, framenr: i32) -> Option<&Marker> {
        self.markers.iter().min_by_key(|m| (m.framenr - framenr).abs())
    }
    pub fn marker_exact(&self, framenr: i32) -> Option<&Marker> {
        self.markers.iter().find(|m| m.framenr == framenr)
    }
    pub fn has_marker_at_frame(&self, framenr: i32) -> bool {
        self.marker_exact(framenr).is_some()
    }
    pub fn marker_insert(&mut self, marker: Marker) {
        match self.markers.binary_search_by_key(&marker.framenr, |m| m.framenr) {
            Ok(i) => self.markers[i] = marker,
            Err(i) => self.markers.insert(i, marker),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TrackingObject {
    pub name: String,
    pub flag: i32,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug, Default)]
pub struct Tracking {
    pub objects: Vec<TrackingObject>,
    pub camera: Camera,
}

impl Tracking {
    pub fn object_get_named(&mut self, name: &str) -> Option<&mut TrackingObject> {
        self.objects.iter_mut().find(|o| o.name == name)
    }
    pub fn object_add(&mut self, name: &str) -> &mut TrackingObject {
        self.objects.push(TrackingObject {
            name: name.to_string(),
            flag: 0,
            tracks: Vec::new(),
        });
        self.objects.last_mut().unwrap()
    }
}

/// Make `name` unique among `tracks` (excluding index `skip`) by
/// appending `.001`, `.002`, ... like the upstream uniquifier.
pub fn unique_track_name(tracks: &[Track], skip: Option<usize>, base: &str) -> String {
    let taken = |candidate: &str| {
        tracks
            .iter()
            .enumerate()
            .any(|(i, t)| Some(i) != skip && t.name == candidate)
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
/* Tracks map                                                          */
/* ------------------------------------------------------------------ */

/// Working copies plus, for each copy, the index of the original
/// track it came from (when that original still exists at merge).
pub struct TracksMap {
    pub object_name: String,
    pub tracks: Vec<Track>,
    pub hash: HashMap<usize, usize>,
    pub ptr: usize,
    pub spin_lock: Mutex<()>,
}

pub fn tracks_map_new(object_name: &str, num_tracks: usize) -> TracksMap {
    TracksMap {
        object_name: object_name.to_string(),
        tracks: Vec::with_capacity(num_tracks),
        hash: HashMap::new(),
        ptr: 0,
        spin_lock: Mutex::new(()),
    }
}

pub fn tracks_map_get_size(map: &TracksMap) -> usize {
    map.tracks.len()
}

/// Insert a working copy of `track`, remembering its original index.
pub fn tracks_map_insert(map: &mut TracksMap, track: &Track, original_index: usize) {
    map.hash.insert(map.ptr, original_index);
    map.tracks.push(track.clone());
    map.ptr += 1;
}

/// Merge working copies back into the tracking object: copies whose
/// originals survive replace them (selection flags come from the
/// original), copies whose originals vanished are appended as new
/// tracks, and untouched tracks keep their relative order first.
pub fn tracks_map_merge(map: &mut TracksMap, tracking: &mut Tracking) {
    if tracking.object_get_named(&map.object_name.clone()).is_none() {
        tracking.object_add(&map.object_name.clone());
    }
    let object = tracking.object_get_named(&map.object_name.clone()).unwrap();
    let old_tracks = std::mem::take(&mut object.tracks);
    let mut operating: Vec<Track> = Vec::new();
    let mut consumed = vec![false; old_tracks.len()];

    for (copy_index, copy) in map.tracks.iter().enumerate() {
        let original = map.hash.get(&copy_index).copied();
        match original {
            Some(old_index) if old_index < old_tracks.len() && !consumed[old_index] => {
                consumed[old_index] = true;
                let _guard = map.spin_lock.lock().unwrap();
                let mut merged = copy.clone();
                merged.flag = old_tracks[old_index].flag;
                merged.pat_flag = old_tracks[old_index].pat_flag;
                merged.search_flag = old_tracks[old_index].search_flag;
                operating.push(merged);
            }
            _ => {
                // Original deleted mid-job: keep the copy as a new
                // track, minus stabilization opt-in flags.
                let mut fresh = copy.clone();
                fresh.flag &= !(1 << 8); // TRACK_USE_2D_STAB
                fresh.flag &= !(1 << 12); // TRACK_USE_2D_STAB_ROT
                operating.push(fresh);
            }
        }
    }

    // Untouched tracks first, then the operating ones with names
    // re-uniquified against everything already placed.
    let mut new_tracks: Vec<Track> = old_tracks
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !consumed[*i])
        .map(|(_, t)| t)
        .collect();
    for mut track in operating {
        track.name = unique_track_name(&new_tracks, None, &track.name.clone());
        new_tracks.push(track);
    }
    object.tracks = new_tracks;
}

/* ------------------------------------------------------------------ */
/* Space transformations                                               */
/* ------------------------------------------------------------------ */

fn unified_to_pixel(frame_width: i32, frame_height: i32, unified: [f32; 2]) -> [f32; 2] {
    [unified[0] * frame_width as f32, unified[1] * frame_height as f32]
}

fn pixel_to_unified(frame_width: i32, frame_height: i32, pixel: [f32; 2]) -> [f32; 2] {
    [pixel[0] / frame_width as f32, pixel[1] / frame_height as f32]
}

fn marker_unified_to_frame_pixel(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
    marker_unified: [f32; 2],
) -> [f32; 2] {
    unified_to_pixel(
        frame_width,
        frame_height,
        [marker_unified[0] + marker.pos[0], marker_unified[1] + marker.pos[1]],
    )
}

/// Search-window origin in frame pixels, snapped to whole pixels.
pub fn tracking_get_search_origin_frame_pixel(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
) -> [f32; 2] {
    let p = marker_unified_to_frame_pixel(frame_width, frame_height, marker, marker.search_min);
    [p[0] as i32 as f32, p[1] as i32 as f32]
}

fn marker_unified_to_search_pixel(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
    marker_unified: [f32; 2],
) -> [f32; 2] {
    let frame_pixel =
        marker_unified_to_frame_pixel(frame_width, frame_height, marker, marker_unified);
    let origin = tracking_get_search_origin_frame_pixel(frame_width, frame_height, marker);
    [frame_pixel[0] - origin[0], frame_pixel[1] - origin[1]]
}

fn search_pixel_to_marker_unified(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
    search_pixel: [f32; 2],
) -> [f32; 2] {
    let origin = tracking_get_search_origin_frame_pixel(frame_width, frame_height, marker);
    let frame_unified = pixel_to_unified(
        frame_width,
        frame_height,
        [search_pixel[0] + origin[0], search_pixel[1] + origin[1]],
    );
    [frame_unified[0] - marker.pos[0], frame_unified[1] - marker.pos[1]]
}

/// Five warped points (pattern corners, then center) in
/// search-window pixel coordinates.
pub fn tracking_get_marker_coords_for_tracking(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
) -> ([f64; 5], [f64; 5]) {
    let mut xs = [0.0f64; 5];
    let mut ys = [0.0f64; 5];
    for i in 0..4 {
        let p = marker_unified_to_search_pixel(
            frame_width,
            frame_height,
            marker,
            marker.pattern_corners[i],
        );
        xs[i] = (p[0] - 0.5) as f64;
        ys[i] = (p[1] - 0.5) as f64;
    }
    let p = marker_unified_to_search_pixel(frame_width, frame_height, marker, [0.0, 0.0]);
    xs[4] = (p[0] - 0.5) as f64;
    ys[4] = (p[1] - 0.5) as f64;
    (xs, ys)
}

/// Inverse of the above: apply the tracked shift to corners/center.
pub fn tracking_set_marker_coords_from_tracking(
    frame_width: i32,
    frame_height: i32,
    marker: &mut Marker,
    search_pixel_x: &[f64; 5],
    search_pixel_y: &[f64; 5],
) {
    for i in 0..4 {
        marker.pattern_corners[i] = search_pixel_to_marker_unified(
            frame_width,
            frame_height,
            marker,
            [search_pixel_x[i] as f32 + 0.5, search_pixel_y[i] as f32 + 0.5],
        );
    }
    let delta = search_pixel_to_marker_unified(
        frame_width,
        frame_height,
        marker,
        [search_pixel_x[4] as f32 + 0.5, search_pixel_y[4] as f32 + 0.5],
    );
    for corner in marker.pattern_corners.iter_mut() {
        corner[0] -= delta[0];
        corner[1] -= delta[1];
    }
    marker.pos[0] += delta[0];
    marker.pos[1] += delta[1];
}

pub fn tracking_principal_point_normalized_to_pixel(
    normalized: [f32; 2],
    frame_width: i32,
    frame_height: i32,
) -> [f32; 2] {
    let cx = frame_width as f32 / 2.0;
    let cy = frame_height as f32 / 2.0;
    [cx + normalized[0] * cx, cy + normalized[1] * cy]
}

pub fn tracking_principal_point_pixel_to_normalized(
    pixel: [f32; 2],
    frame_width: i32,
    frame_height: i32,
) -> [f32; 2] {
    let cx = frame_width as f32 / 2.0;
    let cy = frame_height as f32 / 2.0;
    [(pixel[0] - cx) / cx, (pixel[1] - cy) / cy]
}

/* ------------------------------------------------------------------ */
/* General utilities                                                   */
/* ------------------------------------------------------------------ */

/// Place a disabled copy of the reference marker one frame before
/// or after it, unless that frame is taken and `overwrite` is off.
pub fn tracking_marker_insert_disabled(
    track: &mut Track,
    ref_marker: &Marker,
    before: bool,
    overwrite: bool,
) {
    let mut marker_new = *ref_marker;
    marker_new.flag &= !MARKER_TRACKED;
    marker_new.flag |= MARKER_DISABLED;
    marker_new.framenr += if before { -1 } else { 1 };
    if overwrite || !track.has_marker_at_frame(marker_new.framenr) {
        track.marker_insert(marker_new);
    }
}

/// DNA distortion models.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i16)]
pub enum DistortionModel {
    #[default]
    Polynomial = 0,
    Division = 1,
    Nuke = 2,
    Brown = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub distortion_model: DistortionModel,
    pub sensor_width: f32,
    pub pixel_aspect: f32,
    pub focal: f32,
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
            sensor_width: 35.0,
            pixel_aspect: 1.0,
            focal: 0.0,
            principal_point: [0.0, 0.0],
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

/// Solver-facing intrinsics options.
#[derive(Clone, Copy, Debug, Default)]
pub struct CameraIntrinsicsOptions {
    pub focal_length: f64,
    pub principal_point_x: f64,
    pub principal_point_y: f64,
    pub image_width: i32,
    pub image_height: i32,
    pub distortion_model: DistortionModel,
    pub polynomial_k1: f64,
    pub polynomial_k2: f64,
    pub polynomial_k3: f64,
    pub polynomial_p1: f64,
    pub polynomial_p2: f64,
    pub division_k1: f64,
    pub division_k2: f64,
    pub nuke_k1: f64,
    pub nuke_k2: f64,
    pub nuke_p1: f64,
    pub nuke_p2: f64,
    pub brown_k1: f64,
    pub brown_k2: f64,
    pub brown_k3: f64,
    pub brown_k4: f64,
    pub brown_p1: f64,
    pub brown_p2: f64,
}

fn distortion_parameters_from_camera(camera: &Camera, options: &mut CameraIntrinsicsOptions) {
    options.distortion_model = camera.distortion_model;
    match camera.distortion_model {
        DistortionModel::Polynomial => {
            options.polynomial_k1 = camera.k1 as f64;
            options.polynomial_k2 = camera.k2 as f64;
            options.polynomial_k3 = camera.k3 as f64;
            options.polynomial_p1 = 0.0;
            options.polynomial_p2 = 0.0;
        }
        DistortionModel::Division => {
            options.division_k1 = camera.division_k1 as f64;
            options.division_k2 = camera.division_k2 as f64;
        }
        DistortionModel::Nuke => {
            options.nuke_k1 = camera.nuke_k1 as f64;
            options.nuke_k2 = camera.nuke_k2 as f64;
            options.nuke_p1 = camera.nuke_p1 as f64;
            options.nuke_p2 = camera.nuke_p2 as f64;
        }
        DistortionModel::Brown => {
            options.brown_k1 = camera.brown_k1 as f64;
            options.brown_k2 = camera.brown_k2 as f64;
            options.brown_k3 = camera.brown_k3 as f64;
            options.brown_k4 = camera.brown_k4 as f64;
            options.brown_p1 = camera.brown_p1 as f64;
            options.brown_p2 = camera.brown_p2 as f64;
        }
    }
}

fn distortion_parameters_from_options(options: &CameraIntrinsicsOptions, camera: &mut Camera) {
    camera.distortion_model = options.distortion_model;
    match options.distortion_model {
        DistortionModel::Polynomial => {
            camera.k1 = options.polynomial_k1 as f32;
            camera.k2 = options.polynomial_k2 as f32;
            camera.k3 = options.polynomial_k3 as f32;
        }
        DistortionModel::Division => {
            camera.division_k1 = options.division_k1 as f32;
            camera.division_k2 = options.division_k2 as f32;
        }
        DistortionModel::Nuke => {
            camera.nuke_k1 = options.nuke_k1 as f32;
            camera.nuke_k2 = options.nuke_k2 as f32;
            camera.nuke_p1 = options.nuke_p1 as f32;
            camera.nuke_p2 = options.nuke_p2 as f32;
        }
        DistortionModel::Brown => {
            camera.brown_k1 = options.brown_k1 as f32;
            camera.brown_k2 = options.brown_k2 as f32;
            camera.brown_k3 = options.brown_k3 as f32;
            camera.brown_k4 = options.brown_k4 as f32;
            camera.brown_p1 = options.brown_p1 as f32;
            camera.brown_p2 = options.brown_p2 as f32;
        }
    }
}

pub fn tracking_camera_intrinsics_options_from_tracking(
    tracking: &Tracking,
    calibration_width: i32,
    calibration_height: i32,
) -> CameraIntrinsicsOptions {
    let camera = &tracking.camera;
    let aspy = 1.0 / camera.pixel_aspect;
    let principal_px = tracking_principal_point_normalized_to_pixel(
        camera.principal_point,
        calibration_width,
        calibration_height,
    );
    let mut options = CameraIntrinsicsOptions {
        focal_length: camera.focal as f64,
        principal_point_x: principal_px[0] as f64,
        principal_point_y: (principal_px[1] * aspy) as f64,
        image_width: calibration_width,
        image_height: (calibration_height as f32 * aspy) as i32,
        ..CameraIntrinsicsOptions::default()
    };
    distortion_parameters_from_camera(camera, &mut options);
    options
}

pub fn tracking_camera_from_intrinsics_options(
    tracking: &mut Tracking,
    options: &CameraIntrinsicsOptions,
) {
    tracking.camera.focal = options.focal_length as f32;
    tracking.camera.principal_point = tracking_principal_point_pixel_to_normalized(
        [
            options.principal_point_x as f32,
            options.principal_point_y as f32,
        ],
        options.image_width,
        options.image_height,
    );
    let options_copy = *options;
    distortion_parameters_from_options(&options_copy, &mut tracking.camera);
}

/// Previous keyframed marker in the tracking direction, with the
/// segment-edge fallback when no true keyframe exists.
pub fn tracking_get_keyframed_marker(
    track: &Track,
    current_frame: i32,
    backwards: bool,
) -> Option<Marker> {
    let start = track
        .markers
        .iter()
        .enumerate()
        .min_by_key(|(_, m)| (m.framenr - current_frame).abs())
        .map(|(i, _)| i)?;
    let step: isize = if backwards { 1 } else { -1 };
    let mut fallback: Option<Marker> = None;
    let mut i = start as isize;
    while i >= 0 && (i as usize) < track.markers.len() {
        let cur = &track.markers[i as usize];
        let next_i = i + step;
        let next = if next_i >= 0 && (next_i as usize) < track.markers.len() {
            Some(&track.markers[next_i as usize])
        } else {
            None
        };
        if cur.flag & MARKER_DISABLED == 0 {
            if fallback.is_none() && (next.is_none() || next.unwrap().flag & MARKER_DISABLED != 0)
            {
                fallback = Some(*cur);
            }
            if cur.flag & MARKER_TRACKED == 0 {
                return Some(*cur);
            }
        }
        i = next_i;
    }
    fallback
}

/* ------------------------------------------------------------------ */
/* Frame accessor                                                      */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub struct FloatImage {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub buffer: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    Rgba,
    Mono,
}

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

pub fn make_grayscale_copy(image: &FloatImage) -> FloatImage {
    let channels = image.channels.max(1) as usize;
    let buffer = image
        .buffer
        .chunks_exact(channels)
        .map(|p| {
            if channels >= 3 {
                0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
            } else {
                p[0]
            }
        })
        .collect();
    FloatImage { width: image.width, height: image.height, channels: 1, buffer }
}

fn crop_region(image: &FloatImage, region: &Region) -> FloatImage {
    let width = (region.max[0] - region.min[0]) as i32;
    let height = (region.max[1] - region.min[1]) as i32;
    let channels = image.channels.max(1);
    let mut out = FloatImage {
        width: width.max(0),
        height: height.max(0),
        channels,
        buffer: vec![0.0; (width.max(0) * height.max(0) * channels) as usize],
    };
    let clamped_x = (region.min[0] as i32).max(0);
    let clamped_y = (region.min[1] as i32).max(0);
    let dst_off_x = clamped_x - region.min[0] as i32;
    let dst_off_y = clamped_y - region.min[1] as i32;
    let copy_w = (width - dst_off_x).min(image.width - clamped_x);
    let copy_h = (height - dst_off_y).min(image.height - clamped_y);
    if copy_w <= 0 || copy_h <= 0 {
        return out;
    }
    for y in 0..copy_h {
        for x in 0..copy_w {
            let src = (((clamped_y + y) * image.width + clamped_x + x) * channels) as usize;
            let dst = (((dst_off_y + y) * width + dst_off_x + x) * channels) as usize;
            out.buffer[dst..dst + channels as usize]
                .copy_from_slice(&image.buffer[src..src + channels as usize]);
        }
    }
    out
}

fn box_downscale(image: &FloatImage, downscale: i32) -> FloatImage {
    if downscale <= 0 {
        return image.clone();
    }
    let factor = 1i32 << downscale;
    let width = (image.width / factor).max(1);
    let height = (image.height / factor).max(1);
    let channels = image.channels.max(1);
    let mut out = FloatImage {
        width,
        height,
        channels,
        buffer: vec![0.0; (width * height * channels) as usize],
    };
    for y in 0..height {
        for x in 0..width {
            for c in 0..channels {
                let mut sum = 0.0f32;
                let mut n = 0.0f32;
                for dy in 0..factor {
                    for dx in 0..factor {
                        let sx = x * factor + dx;
                        let sy = y * factor + dy;
                        if sx < image.width && sy < image.height {
                            sum += image.buffer[((sy * image.width + sx) * channels + c) as usize];
                            n += 1.0;
                        }
                    }
                }
                out.buffer[((y * width + x) * channels + c) as usize] =
                    if n > 0.0 { sum / n } else { 0.0 };
            }
        }
    }
    out
}

/// Serves frames/masks to the solver. `frame_source` stands in for
/// clip image fetching: (clip_index, frame) -> RGBA float image.
pub struct TrackingImageAccessor<F>
where
    F: FnMut(usize, i32) -> Option<FloatImage>,
{
    pub clip_ids: Vec<usize>,
    pub tracks: Vec<Track>,
    pub frame_source: F,
    pub cache_lock: Mutex<()>,
    cache: HashMap<(usize, i32, i32, bool), FloatImage>,
}

pub fn tracking_image_accessor_new<F>(
    clip_ids: &[usize],
    tracks: &[Track],
    frame_source: F,
) -> TrackingImageAccessor<F>
where
    F: FnMut(usize, i32) -> Option<FloatImage>,
{
    assert!(clip_ids.len() <= MAX_ACCESSOR_CLIP);
    TrackingImageAccessor {
        clip_ids: clip_ids.to_vec(),
        tracks: tracks.to_vec(),
        frame_source,
        cache_lock: Mutex::new(()),
        cache: HashMap::new(),
    }
}

impl<F> TrackingImageAccessor<F>
where
    F: FnMut(usize, i32) -> Option<FloatImage>,
{
    pub fn get_image(
        &mut self,
        clip_index: usize,
        frame: i32,
        input_mode: InputMode,
        downscale: i32,
        region: Option<&Region>,
    ) -> Option<FloatImage> {
        if clip_index >= self.clip_ids.len() {
            return None;
        }
        let mono = input_mode == InputMode::Mono;
        if region.is_none() {
            let key = (clip_index, frame, downscale, mono);
            if let Some(cached) = self.cache.get(&key) {
                return Some(cached.clone());
            }
            let image = self.build_image(clip_index, frame, input_mode, downscale, None)?;
            self.cache.insert(key, image.clone());
            return Some(image);
        }
        self.build_image(clip_index, frame, input_mode, downscale, region)
    }

    fn build_image(
        &mut self,
        clip_index: usize,
        frame: i32,
        input_mode: InputMode,
        downscale: i32,
        region: Option<&Region>,
    ) -> Option<FloatImage> {
        let orig = (self.frame_source)(clip_index, frame)?;
        let mut image = match region {
            Some(region) => crop_region(&orig, region),
            None => orig,
        };
        if downscale > 0 {
            image = box_downscale(&image, downscale);
        }
        if input_mode == InputMode::Mono && image.channels != 1 {
            image = make_grayscale_copy(&image);
        }
        Some(image)
    }

    /// Mask for a track over `region` (frame pixels): 1.0 inside
    /// any mask stroke, 0.0 outside; `None` when masking is off.
    pub fn get_mask_for_track(
        &self,
        frame_width: i32,
        frame_height: i32,
        frame: i32,
        track_index: usize,
        region: &Region,
    ) -> Option<FloatImage> {
        let track = self.tracks.get(track_index)?;
        if track.algorithm_flag & TRACK_ALGORITHM_FLAG_USE_MASK == 0 {
            return None;
        }
        let _marker = track.marker_exact(frame)?;
        let width = (region.max[0] - region.min[0]) as i32;
        let height = (region.max[1] - region.min[1]) as i32;
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut buffer = vec![0.0f32; (width * height) as usize];
        for y in 0..height {
            for x in 0..width {
                let u = (region.min[0] + x as f32 + 0.5) / frame_width as f32;
                let v = (region.min[1] + y as f32 + 0.5) / frame_height as f32;
                if track.mask_strokes.iter().any(|stroke| point_in_polygon(stroke, u, v)) {
                    buffer[(y * width + x) as usize] = 1.0;
                }
            }
        }
        Some(FloatImage { width, height, channels: 1, buffer })
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn marker() -> Marker {
        Marker {
            pos: [0.5, 0.5],
            pattern_corners: [[-0.05, -0.05], [0.05, -0.05], [0.05, 0.05], [-0.05, 0.05]],
            search_min: [-0.15, -0.15],
            search_max: [0.15, 0.15],
            framenr: 1,
            flag: 0,
        }
    }

    #[test]
    fn marker_coords_round_trip() {
        let mut m = marker();
        let (xs, ys) = tracking_get_marker_coords_for_tracking(200, 100, &m);
        tracking_set_marker_coords_from_tracking(200, 100, &mut m, &xs, &ys);
        assert!((m.pos[0] - 0.5).abs() < 1e-5);
        assert!((m.pos[1] - 0.5).abs() < 1e-5);
        assert!((m.pattern_corners[2][0] - 0.05).abs() < 1e-5);
    }

    #[test]
    fn principal_point_round_trip() {
        let px = tracking_principal_point_normalized_to_pixel([0.25, -0.5], 1920, 1080);
        assert!((px[0] - 1200.0).abs() < 1e-4);
        assert!((px[1] - 270.0).abs() < 1e-4);
        let back = tracking_principal_point_pixel_to_normalized(px, 1920, 1080);
        assert!((back[0] - 0.25).abs() < 1e-6);
        assert!((back[1] + 0.5).abs() < 1e-6);
    }

    #[test]
    fn tracks_map_merge_keeps_selection_and_untouched() {
        let mut tracking = Tracking::default();
        let object = tracking.object_add("Camera");
        object.tracks = vec![
            Track { name: "A".into(), flag: 1, ..Track::default() },
            Track { name: "B".into(), ..Track::default() },
        ];
        let mut map = tracks_map_new("Camera", 1);
        let mut copy = Track { name: "A".into(), flag: 0, ..Track::default() };
        copy.markers.push(marker());
        tracks_map_insert(&mut map, &copy, 0);
        assert_eq!(tracks_map_get_size(&map), 1);
        tracks_map_merge(&mut map, &mut tracking);
        let tracks = &tracking.objects[0].tracks;
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].name, "B");
        assert_eq!(tracks[1].name, "A");
        assert_eq!(tracks[1].flag, 1);
        assert_eq!(tracks[1].markers.len(), 1);
    }

    #[test]
    fn intrinsics_options_round_trip_brown() {
        let mut tracking = Tracking::default();
        tracking.camera.focal = 800.0;
        tracking.camera.distortion_model = DistortionModel::Brown;
        tracking.camera.brown_k1 = 0.1;
        tracking.camera.principal_point = [0.1, -0.2];
        let options = tracking_camera_intrinsics_options_from_tracking(&tracking, 1920, 1080);
        // brown_k1 is f32 upstream; 0.1f32 as f64 differs from 0.1 by
        // ~1.5e-9, so 1e-9 is unattainable. Use f32 precision.
        assert!((options.brown_k1 - 0.1).abs() < 1e-6);
        let mut back = Tracking::default();
        tracking_camera_from_intrinsics_options(&mut back, &options);
        assert!((back.camera.focal - 800.0).abs() < 1e-4);
        assert!((back.camera.principal_point[0] - 0.1).abs() < 1e-5);
        assert!((back.camera.brown_k1 - 0.1).abs() < 1e-6);
    }

    #[test]
    fn accessor_grayscale_and_downscale() {
        let mut accessor = tracking_image_accessor_new(&[0], &[], |_, _| {
            Some(FloatImage {
                width: 4,
                height: 4,
                channels: 4,
                buffer: vec![1.0; 4 * 4 * 4],
            })
        });
        let image = accessor.get_image(0, 1, InputMode::Mono, 1, None).unwrap();
        assert_eq!((image.width, image.height, image.channels), (2, 2, 1));
        assert!(image.buffer.iter().all(|v| (*v - 1.0).abs() < 1e-6));
    }

    #[test]
    fn insert_disabled_respects_existing() {
        let mut track = Track { markers: vec![marker()], ..Track::default() };
        let reference = track.markers[0];
        tracking_marker_insert_disabled(&mut track, &reference, false, false);
        assert_eq!(track.markers.len(), 2);
        assert_eq!(track.markers[1].flag & MARKER_DISABLED, MARKER_DISABLED);
        tracking_marker_insert_disabled(&mut track, &reference, false, false);
        assert_eq!(track.markers.len(), 2);
    }
}
