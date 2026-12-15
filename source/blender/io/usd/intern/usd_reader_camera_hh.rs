//! Rust counterpart of upstream `usd_reader_camera.hh`: camera reader
//! declaration over stand-in attribute records.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_camera.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

/// Camera type values from `DNA_camera_types.h`.
pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
pub const CAMERA_SENSOR_FIT_HOR: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERT: i32 = 2;
pub const CAM_DOF_ENABLED: u32 = 1 << 0;

/// A USD attribute sampled over time: optional default plus time samples.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimatedAttr<T> {
    pub default_value: Option<T>,
    /// (time code, value) pairs, ascending.
    pub samples: Vec<(f64, T)>,
    pub might_be_time_varying: bool,
}

impl<T: Clone> AnimatedAttr<T> {
    pub fn constant(value: T) -> Self {
        Self { default_value: Some(value), samples: Vec::new(), might_be_time_varying: false }
    }
    /// Value at a time code: exact sample, else nearest earlier sample,
    /// else the default.
    pub fn value_at(&self, time: f64) -> Option<T> {
        let mut result = self.default_value.clone();
        for (t, v) in &self.samples {
            if *t <= time {
                result = Some(v.clone());
            } else {
                break;
            }
        }
        result
    }
    pub fn time_samples(&self) -> Vec<f64> {
        self.samples.iter().map(|(t, _)| *t).collect()
    }
}

/// Stand-in `UsdGeomCamera` prim.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdCameraPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub focal_length: AnimatedAttr<f32>,
    pub focus_distance: AnimatedAttr<f32>,
    pub f_stop: AnimatedAttr<f32>,
    pub clipping_range: AnimatedAttr<[f32; 2]>,
    pub horizontal_aperture: AnimatedAttr<f32>,
    pub vertical_aperture: AnimatedAttr<f32>,
    pub horizontal_aperture_offset: AnimatedAttr<f32>,
    pub vertical_aperture_offset: AnimatedAttr<f32>,
    /// `perspective` or `orthographic`.
    pub projection: String,
}

/// Stand-in Blender camera data-block plus its animation curves.
#[derive(Debug, Clone, PartialEq)]
pub struct BlenderCamera {
    pub name: String,
    pub lens: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub sensor_fit: i32,
    pub shift_x: f32,
    pub shift_y: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub camera_type: i32,
    pub ortho_scale: f32,
    pub dof_focus_distance: f32,
    pub dof_aperture_fstop: f32,
    pub dof_flag: u32,
    /// RNA path -> (frame, value) keys.
    pub fcurves: Vec<(String, Vec<(f32, f32)>)>,
}

impl Default for BlenderCamera {
    fn default() -> Self {
        Self {
            name: String::new(),
            lens: 50.0,
            sensor_x: 36.0,
            sensor_y: 24.0,
            sensor_fit: CAMERA_SENSOR_FIT_HOR,
            shift_x: 0.0,
            shift_y: 0.0,
            clip_start: 0.1,
            clip_end: 100.0,
            camera_type: CAM_PERSP,
            ortho_scale: 6.0,
            dof_focus_distance: 10.0,
            dof_aperture_fstop: 2.8,
            dof_flag: 0,
            fcurves: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CameraImportSettings {
    pub stage_meters_per_unit: f64,
    pub scene_scale: f32,
}

impl Default for CameraImportSettings {
    fn default() -> Self {
        Self { stage_meters_per_unit: 1.0, scene_scale: 1.0 }
    }
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdCameraReader {
    pub prim: UsdCameraPrim,
    pub settings: CameraImportSettings,
    pub object_name: Option<String>,
    pub camera: Option<BlenderCamera>,
}

impl UsdCameraReader {
    pub fn new(prim: UsdCameraPrim, settings: CameraImportSettings) -> Self {
        Self { prim, settings, object_name: None, camera: None }
    }
    pub fn valid(&self) -> bool {
        self.prim.valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animated_attr_sampling() {
        let attr = AnimatedAttr {
            default_value: Some(1.0f32),
            samples: vec![(1.0, 2.0), (5.0, 6.0)],
            might_be_time_varying: true,
        };
        assert_eq!(attr.value_at(0.0), Some(1.0));
        assert_eq!(attr.value_at(3.0), Some(2.0));
        assert_eq!(attr.value_at(9.0), Some(6.0));
    }
}
