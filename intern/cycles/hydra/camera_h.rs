//! Rust port of `intern/cycles/hydra/camera.h`: the Hydra camera prim
//! declaration — synced GfCamera data plus transform time samples.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/camera.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Base class in the Hydra hierarchy.
pub const BASE_CLASS: &str = "HdCamera";
/// Time samples kept for motion blur transforms.
pub const TRANSFORM_SAMPLES: usize = 2;

/// Methods the class declares.
pub const METHODS: [&str; 4] = [
    "ApplyCameraSettings",
    "GetInitialDirtyBitsMask",
    "Sync",
    "Finalize",
];

/// Camera data synced from the scene delegate (GfCamera stand-in,
/// values in Hydra units: aperture/focal length in tenths of mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GfCameraData {
    pub orthographic: bool,
    pub horizontal_aperture: f64,
    pub vertical_aperture: f64,
    pub horizontal_aperture_offset: f64,
    pub vertical_aperture_offset: f64,
    pub focal_length: f64,
    pub clipping_near: f64,
    pub clipping_far: f64,
    pub f_stop: f64,
    pub focus_distance: f64,
    pub shutter_open: f64,
    pub shutter_close: f64,
}

impl Default for GfCameraData {
    fn default() -> Self {
        Self {
            orthographic: false,
            horizontal_aperture: 36.0,
            vertical_aperture: 24.0,
            horizontal_aperture_offset: 0.0,
            vertical_aperture_offset: 0.0,
            focal_length: 50.0,
            clipping_near: 0.1,
            clipping_far: 1000.0,
            f_stop: 0.0,
            focus_distance: 10.0,
            shutter_open: 0.0,
            shutter_close: 0.0,
        }
    }
}

/// 4x4 matrix stand-in (row-major).
pub type Matrix4d = [f64; 16];

pub const IDENTITY_MATRIX: Matrix4d = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

/// Camera prim: path id, synced data, transform samples with times.
#[derive(Clone, Debug, PartialEq)]
pub struct HdCyclesCamera {
    pub prim_id: String,
    pub data: GfCameraData,
    pub transform_samples: Vec<(f32, Matrix4d)>,
    pub finalised: bool,
}

impl HdCyclesCamera {
    pub fn new(prim_id: impl Into<String>) -> Self {
        Self {
            prim_id: prim_id.into(),
            data: GfCameraData::default(),
            transform_samples: Vec::new(),
            finalised: false,
        }
    }
    /// Initial dirty mask: everything needs syncing on first use.
    pub fn get_initial_dirty_bits_mask(&self) -> u32 {
        dirty_bits::ALL
    }
    pub fn finalize(&mut self) {
        self.finalised = true;
        self.transform_samples.clear();
    }
    /// Transform at time 0 (the still-frame pose), if sampled.
    pub fn transform_at_zero(&self) -> Option<Matrix4d> {
        self.transform_samples
            .iter()
            .find(|(time, _)| *time == 0.0)
            .map(|(_, m)| *m)
            .or_else(|| self.transform_samples.first().map(|(_, m)| *m))
    }
    pub fn has_motion(&self) -> bool {
        self.transform_samples.len() > 1
    }
}

/// Dirty bit values used by Sync.
pub mod dirty_bits {
    pub const CLEAN: u32 = 0;
    pub const DIRTY_TRANSFORM: u32 = 1 << 0;
    pub const DIRTY_WINDOW_POLICY: u32 = 1 << 1;
    pub const DIRTY_CLIP_PLANES: u32 = 1 << 2;
    pub const DIRTY_PARAMS: u32 = 1 << 3;
    pub const ALL: u32 =
        DIRTY_TRANSFORM | DIRTY_WINDOW_POLICY | DIRTY_CLIP_PLANES | DIRTY_PARAMS;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_prim_basics() {
        let mut cam = HdCyclesCamera::new("/cameras/main");
        assert_eq!(cam.get_initial_dirty_bits_mask(), dirty_bits::ALL);
        assert!(!cam.has_motion());
        cam.transform_samples.push((0.0, IDENTITY_MATRIX));
        cam.transform_samples.push((1.0, IDENTITY_MATRIX));
        assert!(cam.has_motion());
        assert_eq!(cam.transform_at_zero(), Some(IDENTITY_MATRIX));
        cam.finalize();
        assert!(cam.finalised);
        assert!(cam.transform_samples.is_empty());
        assert_eq!(TRANSFORM_SAMPLES, 2);
    }
}
