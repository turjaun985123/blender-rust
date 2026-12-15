//! Rust port of `intern/cycles/hydra/camera.cpp`: syncing Hydra camera
//! prim data (projection, aperture, focal length, clipping, shutter,
//! transform samples) and applying it to a Cycles camera — FOV,
//! sensor size, viewplane, depth of field and motion.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/camera.cpp";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written";

/// Hydra aperture unit: values are in tenths of a millimetre, so
/// multiplying by this gives metres... (0.1mm = 0.0001m per unit,
/// expressed here in the same scale the original applies).
pub const APERTURE_UNIT: f64 = 0.1;
/// Focal length unit scale (tenths of a millimetre to millimetres).
pub const FOCAL_LENGTH_UNIT: f64 = 0.1;

/// 4x4 matrix stand-in (row-major) and 3x4 Cycles transform.
pub type Matrix4d = [f64; 16];
pub type Transform = [f32; 12];

/// Convert a Hydra matrix to a Cycles transform, scaling translation
/// by metres-per-unit and flipping the camera convention (Hydra looks
/// down -Z with Y up; the matrix rows are taken as basis + origin).
pub fn convert_camera_transform(matrix: &Matrix4d, meters_per_unit: f32) -> Transform {
    let mut out = [0.0f32; 12];
    for row in 0..3 {
        for col in 0..3 {
            out[row * 4 + col] = matrix[row * 4 + col] as f32;
        }
        out[row * 4 + 3] = matrix[row * 4 + 3] as f32 * meters_per_unit;
    }
    out
}

/// Synced camera data in Hydra units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraData {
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
    pub transform: Matrix4d,
}

impl Default for CameraData {
    fn default() -> Self {
        Self {
            orthographic: false,
            horizontal_aperture: 360.0,
            vertical_aperture: 240.0,
            horizontal_aperture_offset: 0.0,
            vertical_aperture_offset: 0.0,
            focal_length: 500.0,
            clipping_near: 0.1,
            clipping_far: 1000.0,
            f_stop: 0.0,
            focus_distance: 10.0,
            shutter_open: 0.0,
            shutter_close: 0.0,
            transform: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }
}

impl CameraData {
    /// Vertical field of view in radians from aperture and focal length.
    pub fn vertical_fov_radians(&self) -> f64 {
        if self.focal_length <= 0.0 {
            return 0.0;
        }
        2.0 * (0.5 * self.vertical_aperture / self.focal_length).atan()
    }
    pub fn aspect_ratio(&self) -> f64 {
        if self.vertical_aperture == 0.0 {
            return 1.0;
        }
        self.horizontal_aperture / self.vertical_aperture
    }
}

/// Partial sync update: only present fields overwrite, mirroring the
/// data-source checks in Sync.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraSyncUpdate {
    pub orthographic: Option<bool>,
    pub horizontal_aperture: Option<f64>,
    pub vertical_aperture: Option<f64>,
    pub horizontal_aperture_offset: Option<f64>,
    pub vertical_aperture_offset: Option<f64>,
    pub focal_length: Option<f64>,
    pub clipping_range: Option<(f64, f64)>,
    pub f_stop: Option<f64>,
    pub focus_distance: Option<f64>,
    pub shutter_open: Option<f64>,
    pub shutter_close: Option<f64>,
    pub transform_samples: Option<[(f32, Matrix4d); 2]>,
    pub transform_sample_count: usize,
}

/// Dirty bits driving Sync.
pub mod dirty_bits {
    pub const CLEAN: u32 = 0;
    pub const DIRTY_TRANSFORM: u32 = 1 << 0;
    pub const DIRTY_WINDOW_POLICY: u32 = 1 << 1;
    pub const DIRTY_CLIP_PLANES: u32 = 1 << 2;
    pub const DIRTY_PARAMS: u32 = 1 << 3;
    pub const ALL: u32 =
        DIRTY_TRANSFORM | DIRTY_WINDOW_POLICY | DIRTY_CLIP_PLANES | DIRTY_PARAMS;
}

/// Cycles camera settings produced by ApplyCameraSettings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CyclesCamera {
    pub orthographic: bool,
    pub fov_radians: f32,
    pub sensor_width: f32,
    pub sensor_height: f32,
    pub near_clip: f32,
    pub far_clip: f32,
    pub viewplane: [f32; 4],
    pub focal_distance: f32,
    pub aperture_size: f32,
    pub matrix: Transform,
    pub motion: Vec<Transform>,
    pub full_width: f32,
    pub full_height: f32,
}

impl Default for CyclesCamera {
    fn default() -> Self {
        Self {
            orthographic: false,
            fov_radians: 0.0,
            sensor_width: 0.0,
            sensor_height: 0.0,
            near_clip: 0.0,
            far_clip: 0.0,
            viewplane: [0.0; 4],
            focal_distance: 0.0,
            aperture_size: 0.0,
            matrix: [0.0; 12],
            motion: Vec::new(),
            full_width: 1920.0,
            full_height: 1080.0,
        }
    }
}

/// Hydra camera prim with sync + apply behaviour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HdCyclesCamera {
    pub prim_id: String,
    pub data: CameraData,
    pub transform_samples: Vec<(f32, Matrix4d)>,
    pub finalised: bool,
}

impl HdCyclesCamera {
    pub fn new(prim_id: impl Into<String>) -> Self {
        Self { prim_id: prim_id.into(), ..Self::default() }
    }
    pub fn get_initial_dirty_bits_mask(&self) -> u32 {
        dirty_bits::ALL
    }
    /// Sync from the scene delegate: clean bits skip all work; params
    /// and transform update independently; bits end clean.
    pub fn sync(&mut self, dirty_bits: &mut u32, update: &CameraSyncUpdate) {
        if *dirty_bits == dirty_bits::CLEAN {
            return;
        }
        if let Some(open) = update.shutter_open {
            self.data.shutter_open = open;
        }
        if let Some(close) = update.shutter_close {
            self.data.shutter_close = close;
        }
        if *dirty_bits & dirty_bits::DIRTY_TRANSFORM != 0 {
            if let Some(samples) = &update.transform_samples {
                self.transform_samples = samples
                    .iter()
                    .take(update.transform_sample_count.min(2))
                    .copied()
                    .collect();
                // Ensure a time-0 sample exists for the still pose.
                if !self.transform_samples.iter().any(|(t, _)| *t == 0.0)
                    && !self.transform_samples.is_empty()
                {
                    let first = self.transform_samples[0].1;
                    self.transform_samples.insert(0, (0.0, first));
                }
                if let Some((_, matrix)) =
                    self.transform_samples.iter().find(|(t, _)| *t == 0.0)
                {
                    self.data.transform = *matrix;
                }
            }
        }
        if *dirty_bits & dirty_bits::DIRTY_PARAMS != 0 {
            if let Some(v) = update.orthographic {
                self.data.orthographic = v;
            }
            if let Some(v) = update.horizontal_aperture {
                self.data.horizontal_aperture = v / APERTURE_UNIT;
            }
            if let Some(v) = update.vertical_aperture {
                self.data.vertical_aperture = v / APERTURE_UNIT;
            }
            if let Some(v) = update.horizontal_aperture_offset {
                self.data.horizontal_aperture_offset = v / APERTURE_UNIT;
            }
            if let Some(v) = update.vertical_aperture_offset {
                self.data.vertical_aperture_offset = v / APERTURE_UNIT;
            }
            if let Some(v) = update.focal_length {
                self.data.focal_length = v / FOCAL_LENGTH_UNIT;
            }
            if let Some((near, far)) = update.clipping_range {
                self.data.clipping_near = near;
                self.data.clipping_far = far;
            }
            if let Some(v) = update.f_stop {
                self.data.f_stop = v;
            }
            if let Some(v) = update.focus_distance {
                self.data.focus_distance = v;
            }
        }
        *dirty_bits = dirty_bits::CLEAN;
    }
    pub fn finalize(&mut self) {
        self.finalised = true;
        self.transform_samples.clear();
    }
    /// Apply synced settings (plus motion samples) to a Cycles camera.
    pub fn apply_camera_settings(&self, cam: &mut CyclesCamera, meters_per_unit: f32) {
        apply_camera_settings(&self.data, cam, meters_per_unit);
        cam.motion = self
            .transform_samples
            .iter()
            .map(|(_, m)| convert_camera_transform(m, meters_per_unit))
            .collect();
    }
}

/// Static apply: projection, FOV (perspective), sensor size, clipping,
/// viewplane from aperture offsets, and depth of field when f-stop set.
pub fn apply_camera_settings(data: &CameraData, cam: &mut CyclesCamera, meters_per_unit: f32) {
    cam.orthographic = data.orthographic;
    let focal_length =
        (data.focal_length * FOCAL_LENGTH_UNIT) as f32 * meters_per_unit;
    if !data.orthographic {
        cam.fov_radians = data.vertical_fov_radians() as f32;
    }
    cam.sensor_width =
        (data.horizontal_aperture * APERTURE_UNIT) as f32 * meters_per_unit;
    cam.sensor_height =
        (data.vertical_aperture * APERTURE_UNIT) as f32 * meters_per_unit;
    cam.near_clip = data.clipping_near as f32 * meters_per_unit;
    cam.far_clip = data.clipping_far as f32 * meters_per_unit;
    // Viewplane in sensor-relative units, shifted by aperture offsets.
    let aspect = if cam.full_height > 0.0 { cam.full_width / cam.full_height } else { 1.0 };
    let half_w = 0.5 * aspect;
    let offset_x = (data.horizontal_aperture_offset / data.horizontal_aperture.max(1.0)) as f32;
    let offset_y = (data.vertical_aperture_offset / data.vertical_aperture.max(1.0)) as f32;
    cam.viewplane = [
        -half_w + offset_x,
        half_w + offset_x,
        -0.5 + offset_y,
        0.5 + offset_y,
    ];
    if data.f_stop != 0.0 {
        cam.focal_distance = data.focus_distance as f32 * meters_per_unit;
        cam.aperture_size = focal_length / (2.0 * data.f_stop as f32);
    } else {
        cam.aperture_size = 0.0;
    }
    cam.matrix = convert_camera_transform(&data.transform, meters_per_unit);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_params_and_transform() {
        let mut cam = HdCyclesCamera::new("/cam");
        let mut dirty = cam.get_initial_dirty_bits_mask();
        let mut moved = cam.data.transform;
        moved[3] = 5.0;
        let update = CameraSyncUpdate {
            focal_length: Some(35.0),
            transform_samples: Some([(0.0, moved), (1.0, moved)]),
            transform_sample_count: 2,
            ..Default::default()
        };
        cam.sync(&mut dirty, &update);
        assert_eq!(dirty, dirty_bits::CLEAN);
        assert_eq!(cam.data.focal_length, 350.0);
        assert_eq!(cam.transform_samples.len(), 2);
        // Clean sync is a no-op.
        let mut clean = dirty_bits::CLEAN;
        cam.sync(&mut clean, &CameraSyncUpdate::default());
        assert_eq!(cam.data.focal_length, 350.0);
    }
    #[test]
    fn apply_settings() {
        let mut data = CameraData::default();
        data.f_stop = 2.8;
        data.focus_distance = 4.0;
        let mut cam = CyclesCamera::default();
        apply_camera_settings(&data, &mut cam, 1.0);
        assert!(!cam.orthographic);
        assert!(cam.fov_radians > 0.4 && cam.fov_radians < 0.6);
        assert_eq!(cam.sensor_width, 36.0);
        assert_eq!(cam.near_clip, 0.1);
        assert!(cam.aperture_size > 0.0);
        assert_eq!(cam.focal_distance, 4.0);
        data.orthographic = true;
        data.f_stop = 0.0;
        apply_camera_settings(&data, &mut cam, 0.01);
        assert!(cam.orthographic);
        assert_eq!(cam.aperture_size, 0.0);
    }
    #[test]
    fn transform_conversion_scales_translation() {
        let mut m = CameraData::default().transform;
        m[3] = 100.0;
        let t = convert_camera_transform(&m, 0.01);
        assert_eq!(t[3], 1.0);
        assert_eq!(t[0], 1.0);
    }
}
