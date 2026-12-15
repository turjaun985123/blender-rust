//! Rust counterpart of upstream `usd_reader_camera.cc`: converts
//! `UsdGeomCamera` attributes (including animation) to a Blender camera.
//!
//! USD camera apertures/focal length are in tenths of a world unit, so
//! millimeter values scale by `100 * stage_meters_per_unit`.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_camera.cc";
pub const ORIGINAL_LINES: u32 = 349;
pub const STATUS: &str = "written";

pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const CAMERA_SENSOR_FIT_HOR: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERT: i32 = 2;
pub const CAM_DOF_ENABLED: u32 = 1 << 0;
pub const OB_CAMERA: i32 = 11;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimatedAttr<T> {
    pub default_value: Option<T>,
    pub samples: Vec<(f64, T)>,
    pub might_be_time_varying: bool,
}

impl<T: Clone> AnimatedAttr<T> {
    pub fn constant(value: T) -> Self {
        Self { default_value: Some(value), samples: Vec::new(), might_be_time_varying: false }
    }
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
}

/// Initial value plus time samples read from one attribute.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AttributeData<T> {
    pub initial_value: Option<T>,
    pub samples: Vec<(f32, T)>,
}

fn read_attribute_values<T: Clone>(
    attr: &AnimatedAttr<T>,
    initial_time: f64,
) -> AttributeData<T> {
    let initial_value = attr.value_at(initial_time);
    let samples = if attr.might_be_time_varying {
        attr.samples.iter().map(|(t, v)| (*t as f32, v.clone())).collect()
    } else {
        Vec::new()
    };
    AttributeData { initial_value, samples }
}

impl<T> AttributeData<T> {
    fn has_data(&self) -> bool {
        self.initial_value.is_some() || !self.samples.is_empty()
    }
}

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
    pub projection: String,
}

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

impl BlenderCamera {
    fn add_fcurve(&mut self, rna_path: &str, keys: Vec<(f32, f32)>) {
        self.fcurves.push((rna_path.to_string(), keys));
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

fn sensor_fit(horizontal: f32, vertical: f32) -> i32 {
    if horizontal >= vertical { CAMERA_SENSOR_FIT_HOR } else { CAMERA_SENSOR_FIT_VERT }
}

/// Aperture handling has three shapes: animated aperture (animate sensor
/// size/fit/shift together), animated offsets only, and static.
fn read_aperture_data(
    camera: &mut BlenderCamera,
    prim: &UsdCameraPrim,
    initial_time: f64,
    tenth_unit_to_millimeters: f64,
) {
    let scale = tenth_unit_to_millimeters as f32;
    let horiz = &prim.horizontal_aperture;
    let vert = &prim.vertical_aperture;
    let horiz_off = &prim.horizontal_aperture_offset;
    let vert_off = &prim.vertical_aperture_offset;

    if horiz.might_be_time_varying || vert.might_be_time_varying {
        // Union of sample times across all four attributes.
        let mut times: Vec<f64> = Vec::new();
        for attr in [horiz, vert, horiz_off, vert_off] {
            for (t, _) in &attr.samples {
                if !times.contains(t) {
                    times.push(*t);
                }
            }
        }
        times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut curves: [Vec<(f32, f32)>; 5] = Default::default();
        for time in &times {
            let h = horiz.value_at(*time).unwrap_or(0.0);
            let v = vert.value_at(*time).unwrap_or(0.0);
            let shift_x = horiz_off.value_at(*time).unwrap_or(0.0);
            let shift_y = vert_off.value_at(*time).unwrap_or(0.0);
            let sensor_x = h * scale;
            let sensor_y = v * scale;
            let sensor_size = sensor_x.max(sensor_y);
            let frame = *time as f32;
            curves[0].push((frame, sensor_x));
            curves[1].push((frame, sensor_y));
            curves[2].push((frame, sensor_fit(h, v) as f32));
            curves[3].push((frame, shift_x * scale / sensor_size));
            curves[4].push((frame, shift_y * scale / sensor_size));
        }
        for (path, keys) in [
            ("sensor_width", curves[0].clone()),
            ("sensor_height", curves[1].clone()),
            ("sensor_fit", curves[2].clone()),
            ("shift_x", curves[3].clone()),
            ("shift_y", curves[4].clone()),
        ] {
            camera.add_fcurve(path, keys);
        }
    } else if horiz_off.might_be_time_varying || vert_off.might_be_time_varying {
        let h = horiz.value_at(initial_time).unwrap_or(0.0);
        let v = vert.value_at(initial_time).unwrap_or(0.0);
        camera.sensor_x = h * scale;
        camera.sensor_y = v * scale;
        camera.sensor_fit = sensor_fit(camera.sensor_x, camera.sensor_y);
        let sensor_size = camera.sensor_x.max(camera.sensor_y);
        if !horiz_off.samples.is_empty() {
            let keys = horiz_off
                .samples
                .iter()
                .map(|(t, shift)| (*t as f32, shift * scale / sensor_size))
                .collect();
            camera.add_fcurve("shift_x", keys);
        }
        if !vert_off.samples.is_empty() {
            let keys = vert_off
                .samples
                .iter()
                .map(|(t, shift)| (*t as f32, shift * scale / sensor_size))
                .collect();
            camera.add_fcurve("shift_y", keys);
        }
    } else {
        let h = horiz.value_at(initial_time).unwrap_or(0.0);
        let v = vert.value_at(initial_time).unwrap_or(0.0);
        let shift_x = horiz_off.value_at(initial_time).unwrap_or(0.0);
        let shift_y = vert_off.value_at(initial_time).unwrap_or(0.0);
        camera.sensor_x = h * scale;
        camera.sensor_y = v * scale;
        camera.sensor_fit = sensor_fit(camera.sensor_x, camera.sensor_y);
        let sensor_size = camera.sensor_x.max(camera.sensor_y);
        camera.shift_x = shift_x * scale / sensor_size;
        camera.shift_y = shift_y * scale / sensor_size;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdCameraReader {
    pub prim: UsdCameraPrim,
    pub settings: CameraImportSettings,
    pub object_type: Option<i32>,
    pub camera: Option<BlenderCamera>,
}

impl UsdCameraReader {
    pub fn new(prim: UsdCameraPrim, settings: CameraImportSettings) -> Self {
        Self { prim, settings, object_type: None, camera: None }
    }

    pub fn valid(&self) -> bool {
        self.prim.valid
    }

    pub fn create_object(&mut self) {
        let mut camera = BlenderCamera::default();
        camera.name = self.prim.name.clone();
        self.camera = Some(camera);
        self.object_type = Some(OB_CAMERA);
    }

    pub fn read_object_data(&mut self, time: f64) {
        let prim = self.prim.clone();
        let settings = self.settings.clone();
        let Some(camera) = self.camera.as_mut() else { return };

        let tenth_unit_to_millimeters = 100.0 * settings.stage_meters_per_unit;
        let scale = tenth_unit_to_millimeters as f32;

        let focal = read_attribute_values(&prim.focal_length, time);
        if focal.has_data() {
            if let Some(value) = focal.initial_value {
                camera.lens = value * scale;
            }
            if !focal.samples.is_empty() {
                let keys =
                    focal.samples.iter().map(|(f, v)| (*f, v * scale)).collect();
                camera.add_fcurve("lens", keys);
            }
        }

        let focus = read_attribute_values(&prim.focus_distance, time);
        if focus.has_data() {
            if let Some(value) = focus.initial_value {
                camera.dof_focus_distance = value * settings.scene_scale;
            }
            if !focus.samples.is_empty() {
                let keys = focus
                    .samples
                    .iter()
                    .map(|(f, v)| (*f, v * settings.scene_scale))
                    .collect();
                camera.add_fcurve("dof.focus_distance", keys);
            }
        }

        // An f-stop of zero disables depth of field.
        let fstop = read_attribute_values(&prim.f_stop, time);
        if fstop.has_data() {
            if let Some(value) = fstop.initial_value {
                camera.dof_aperture_fstop = value;
            }
            if fstop.initial_value.unwrap_or(0.0) != 0.0 {
                camera.dof_flag |= CAM_DOF_ENABLED;
            }
            if !fstop.samples.is_empty() {
                camera.add_fcurve("dof.aperture_fstop", fstop.samples.clone());
                let use_dof = fstop
                    .samples
                    .iter()
                    .map(|(f, v)| (*f, if *v != 0.0 { 1.0 } else { 0.0 }))
                    .collect();
                camera.add_fcurve("dof.use_dof", use_dof);
            }
        }

        let clip = read_attribute_values(&prim.clipping_range, time);
        if clip.has_data() {
            let clamp_clip = |value: [f32; 2]| {
                [
                    (value[0] * settings.scene_scale).max(1e-6),
                    value[1] * settings.scene_scale,
                ]
            };
            if let Some(value) = clip.initial_value {
                let range = clamp_clip(value);
                camera.clip_start = range[0];
                camera.clip_end = range[1];
            }
            if !clip.samples.is_empty() {
                let starts =
                    clip.samples.iter().map(|(f, v)| (*f, clamp_clip(*v)[0])).collect();
                let ends =
                    clip.samples.iter().map(|(f, v)| (*f, clamp_clip(*v)[1])).collect();
                camera.add_fcurve("clip_start", starts);
                camera.add_fcurve("clip_end", ends);
            }
        }

        read_aperture_data(camera, &prim, time, tenth_unit_to_millimeters);

        // Orthographic support is basic and non-animated upstream.
        camera.camera_type =
            if prim.projection == "perspective" { CAM_PERSP } else { CAM_ORTHO };
        if camera.camera_type == CAM_ORTHO {
            let h = prim.horizontal_aperture.value_at(time).unwrap_or(0.0);
            let v = prim.vertical_aperture.value_at(time).unwrap_or(0.0);
            camera.ortho_scale = h.max(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim() -> UsdCameraPrim {
        UsdCameraPrim {
            name: "Cam".into(),
            valid: true,
            focal_length: AnimatedAttr::constant(0.5),
            horizontal_aperture: AnimatedAttr::constant(0.36),
            vertical_aperture: AnimatedAttr::constant(0.24),
            horizontal_aperture_offset: AnimatedAttr::constant(0.0),
            vertical_aperture_offset: AnimatedAttr::constant(0.0),
            projection: "perspective".into(),
            ..Default::default()
        }
    }

    #[test]
    fn static_camera_conversion() {
        // Stage in centimeters: tenth-unit = 1mm, factor 100*0.01 = 1...
        // use meters-per-unit 0.01 so 0.5 tenth-units -> 0.5mm? Upstream:
        // focal 0.5 (tenths of cm) = 0.5mm. Check sensor instead with
        // meters: 0.36 tenth-meters = 36mm.
        let mut reader = UsdCameraReader::new(prim(), CameraImportSettings::default());
        reader.create_object();
        reader.read_object_data(0.0);
        let camera = reader.camera.as_ref().unwrap();
        assert!((camera.lens - 50.0).abs() < 1e-4);
        assert!((camera.sensor_x - 36.0).abs() < 1e-4);
        assert!((camera.sensor_y - 24.0).abs() < 1e-4);
        assert_eq!(camera.sensor_fit, CAMERA_SENSOR_FIT_HOR);
        assert_eq!(camera.camera_type, CAM_PERSP);
    }

    #[test]
    fn animated_focal_and_fstop() {
        let mut p = prim();
        p.focal_length = AnimatedAttr {
            default_value: Some(0.5),
            samples: vec![(1.0, 0.5), (10.0, 1.0)],
            might_be_time_varying: true,
        };
        p.f_stop = AnimatedAttr {
            default_value: Some(0.0),
            samples: vec![(1.0, 0.0), (10.0, 2.8)],
            might_be_time_varying: true,
        };
        let mut reader = UsdCameraReader::new(p, CameraImportSettings::default());
        reader.create_object();
        reader.read_object_data(1.0);
        let camera = reader.camera.as_ref().unwrap();
        let lens = &camera.fcurves.iter().find(|(n, _)| n == "lens").unwrap().1;
        assert_eq!(lens, &vec![(1.0, 50.0), (10.0, 100.0)]);
        let use_dof = &camera.fcurves.iter().find(|(n, _)| n == "dof.use_dof").unwrap().1;
        assert_eq!(use_dof, &vec![(1.0, 0.0), (10.0, 1.0)]);
        assert_eq!(camera.dof_flag & CAM_DOF_ENABLED, 0);
    }

    #[test]
    fn ortho_and_clip_clamp() {
        let mut p = prim();
        p.projection = "orthographic".into();
        p.clipping_range = AnimatedAttr::constant([0.0, 10.0]);
        let mut reader = UsdCameraReader::new(p, CameraImportSettings::default());
        reader.create_object();
        reader.read_object_data(0.0);
        let camera = reader.camera.as_ref().unwrap();
        assert_eq!(camera.camera_type, CAM_ORTHO);
        assert!((camera.ortho_scale - 0.36).abs() < 1e-6);
        assert_eq!(camera.clip_start, 1e-6);
        assert_eq!(camera.clip_end, 10.0);
    }
}
