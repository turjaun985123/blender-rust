//! Private declarations shared between the motion-tracking units:
//! track map, coordinate-space helpers, intrinsics option records,
//! and the frame accessor interface.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_private.hh";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written";

pub const MAX_ACCESSOR_CLIP: usize = 64;
pub const MAX_NAME: usize = 64;
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovieTrackingMarker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MovieTrackingTrack {
    pub name: String,
    pub markers: Vec<MovieTrackingMarker>,
    pub flag: i32,
    pub pat_flag: i32,
    pub search_flag: i32,
    pub offset: [f32; 2],
    pub bundle_pos: [f32; 3],
    pub error: f32,
    pub weight: f32,
    pub weight_stab: f32,
}

/// Values match DNA `TrackingDistortionModel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum DistortionModel {
    Polynomial = 0,
    Division = 1,
    Nuke = 2,
    Brown = 3,
}

#[derive(Clone, Copy, Debug)]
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

impl Default for CameraIntrinsicsOptions {
    fn default() -> Self {
        Self {
            focal_length: 0.0,
            principal_point_x: 0.0,
            principal_point_y: 0.0,
            image_width: 0,
            image_height: 0,
            distortion_model: DistortionModel::Polynomial,
            polynomial_k1: 0.0,
            polynomial_k2: 0.0,
            polynomial_k3: 0.0,
            polynomial_p1: 0.0,
            polynomial_p2: 0.0,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackDirection {
    Forward,
    Backward,
}

#[derive(Clone, Debug)]
pub struct TrackRegionOptions {
    pub direction: TrackDirection,
    pub motion_model: i16,
    pub use_brute: bool,
    pub use_normalization: bool,
    pub num_iterations: i32,
    pub minimum_correlation: f32,
    pub sigma: f64,
    pub image1_mask: Option<Vec<f32>>,
}

impl Default for TrackRegionOptions {
    fn default() -> Self {
        Self {
            direction: TrackDirection::Forward,
            motion_model: 0,
            use_brute: false,
            use_normalization: false,
            num_iterations: 50,
            minimum_correlation: 0.75,
            sigma: 0.9,
            image1_mask: None,
        }
    }
}

/// Working copies of an object's tracks during a tracking job, plus
/// the map back to original indices. The mutex plays the role of
/// the upstream spin lock guarding merge-time edits.
pub struct TracksMap {
    pub object_name: String,
    pub tracks: Vec<MovieTrackingTrack>,
    pub hash: HashMap<usize, usize>,
    pub ptr: usize,
    pub spin_lock: Mutex<()>,
}

impl TracksMap {
    pub fn new(object_name: &str, num_tracks: usize) -> Self {
        Self {
            object_name: object_name.chars().take(MAX_NAME - 1).collect(),
            tracks: Vec::with_capacity(num_tracks),
            hash: HashMap::new(),
            ptr: 0,
            spin_lock: Mutex::new(()),
        }
    }
    pub fn get_size(&self) -> usize {
        self.tracks.len()
    }
}

#[derive(Clone, Debug)]
pub struct FloatImage {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub buffer: Vec<f32>,
}

/// Frame/mask source for the solver backend.
pub trait FrameAccessor {
    fn get_image(&mut self, clip_index: usize, frame: i32) -> Option<FloatImage>;
    fn get_mask_for_track(&mut self, track_index: usize, frame: i32) -> Option<FloatImage>;
}

/// Which clips and tracks an accessor serves; arrays are copied in,
/// so callers may pass temporaries.
pub struct TrackingImageAccessor {
    pub clip_ids: Vec<usize>,
    pub track_indices: Vec<usize>,
    pub cache_lock: Mutex<()>,
}

impl TrackingImageAccessor {
    pub fn new(clip_ids: &[usize], track_indices: &[usize]) -> Self {
        assert!(clip_ids.len() <= MAX_ACCESSOR_CLIP);
        Self {
            clip_ids: clip_ids.to_vec(),
            track_indices: track_indices.to_vec(),
            cache_lock: Mutex::new(()),
        }
    }
    pub fn num_clips(&self) -> usize {
        self.clip_ids.len()
    }
    pub fn num_tracks(&self) -> usize {
        self.track_indices.len()
    }
}

/// Coordinate-space helpers implemented by the utility module.
pub trait TrackingSpaceTransforms {
    fn search_origin_frame_pixel(
        &self,
        frame_width: i32,
        frame_height: i32,
        marker: &MovieTrackingMarker,
    ) -> [f32; 2];
    /// Five warped points: four pattern corners, then the center.
    fn marker_coords_for_tracking(
        &self,
        frame_width: i32,
        frame_height: i32,
        marker: &MovieTrackingMarker,
    ) -> ([f64; 5], [f64; 5]);
    fn set_marker_coords_from_tracking(
        &self,
        frame_width: i32,
        frame_height: i32,
        marker: &mut MovieTrackingMarker,
        search_pixel_x: &[f64; 5],
        search_pixel_y: &[f64; 5],
    );
    fn principal_point_normalized_to_pixel(
        &self,
        normalized: [f32; 2],
        frame_width: i32,
        frame_height: i32,
    ) -> [f32; 2];
    fn principal_point_pixel_to_normalized(
        &self,
        pixel: [f32; 2],
        frame_width: i32,
        frame_height: i32,
    ) -> [f32; 2];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_map_truncates_name_and_counts() {
        let mut map = TracksMap::new(&"x".repeat(100), 2);
        assert_eq!(map.object_name.len(), MAX_NAME - 1);
        map.tracks.push(MovieTrackingTrack::default());
        assert_eq!(map.get_size(), 1);
    }

    #[test]
    fn accessor_copies_arrays() {
        let acc = TrackingImageAccessor::new(&[3, 4], &[9]);
        assert_eq!(acc.num_clips(), 2);
        assert_eq!(acc.num_tracks(), 1);
    }

    #[test]
    fn defaults_match_tracker_conventions() {
        let opts = TrackRegionOptions::default();
        assert_eq!(opts.num_iterations, 50);
        assert!((opts.sigma - 0.9).abs() < 1e-9);
        assert_eq!(DistortionModel::Brown as i16, 3);
    }
}
