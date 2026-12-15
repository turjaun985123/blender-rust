// Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_camera.cc`.
// Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_camera.cc";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written-partial: Alembic ICameraSchema sample and FCurve creation behind AbcCameraReaderProvider trait; sample conversion and keyframing helper preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub data_name: String,
    pub schema_name: String,
    pub is_sequence: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
}

pub const STEREO_DISTANCE_PROP: &str = "stereoDistance";
pub const EYE_SEPARATION_PROP: &str = "eyeSeparation";
pub const MIN_CLIP_START: f32 = 0.1;
/// (short name, RNA path) for every keyframed camera property.
pub const CAMERA_PROPERTIES: [(&str, &str); 11] = [
    ("lens", "lens"),
    ("sensor_width", "sensor_width"),
    ("sensor_height", "sensor_height"),
    ("clip_start", "clip_start"),
    ("clip_end", "clip_end"),
    ("shift_x", "shift_x"),
    ("shift_y", "shift_y"),
    ("focus_distance", "dof.focus_distance"),
    ("aperture_fstop", "dof.aperture_fstop"),
    ("interocular_distance", "stereo.interocular_distance"),
    ("convergence_distance", "stereo.convergence_distance"),
];
#[derive(Clone, Copy, Debug, Default)]
pub struct CameraSample {
    pub focal_length: f64,
    pub horizontal_aperture: f64,
    pub vertical_aperture: f64,
    pub horizontal_film_offset: f64,
    pub vertical_film_offset: f64,
    pub near_clipping_plane: f64,
    pub far_clipping_plane: f64,
    pub focus_distance: f64,
    pub f_stop: f64,
}
#[derive(Clone, Debug)]
pub struct CameraData {
    pub lens: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub focus_distance: f32,
    pub aperture_fstop: f32,
    pub interocular_distance: f32,
    pub convergence_distance: f32,
}
impl Default for CameraData {
    fn default() -> Self {
        Self { lens: 50.0, sensor_x: 36.0, sensor_y: 24.0, shiftx: 0.0, shifty: 0.0,
               clip_start: 0.1, clip_end: 100.0, focus_distance: 10.0, aperture_fstop: 2.8,
               interocular_distance: 0.065, convergence_distance: 0.0 }
    }
}
impl CameraData {
    pub fn property_values(&self) -> [f32; 11] {
        [
            self.lens, self.sensor_x, self.sensor_y, self.clip_start, self.clip_end,
            self.shiftx, self.shifty, self.focus_distance, self.aperture_fstop,
            self.interocular_distance, self.convergence_distance,
        ]
    }
}
pub trait AbcCameraReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn schema_is_constant(&self, object_path: &str) -> bool;
    fn camera_matches(&self, schema_name: &str) -> bool;
    fn read_sample(&self, object_path: &str, selector: SampleSelector) -> CameraSample;
    /// (stereoDistance, eyeSeparation) when both properties exist.
    fn stereo_properties(&self, object_path: &str, selector: SampleSelector) -> Option<(f32, f32)>;
    fn add_camera(&mut self, data_name: &str) -> u64;
    fn add_camera_object(&mut self, object_name: &str, camera_id: u64) -> u64;
    fn create_fcurve(&mut self, rna_path: &str, sample_count: i32);
    fn set_fcurve_sample(&mut self, rna_path: &str, sample_index: i64, frame: f32, value: f32);
    fn remove_fcurve(&mut self, rna_path: &str);
}
pub fn read_camera_sample<P: AbcCameraReaderProvider>(
    provider: &P,
    object_path: &str,
    selector: SampleSelector,
    camera: &mut CameraData,
) {
    let sample = provider.read_sample(object_path, selector);
    if let Some((convergence, interocular)) = provider.stereo_properties(object_path, selector) {
        camera.interocular_distance = interocular;
        camera.convergence_distance = convergence;
    }
    let aperture_x = sample.horizontal_aperture as f32;
    let aperture_y = sample.vertical_aperture as f32;
    let film_aspect = aperture_x / aperture_y;
    camera.lens = sample.focal_length as f32;
    camera.sensor_x = aperture_x * 10.0;
    camera.sensor_y = aperture_y * 10.0;
    camera.shiftx = sample.horizontal_film_offset as f32 / aperture_x;
    camera.shifty = sample.vertical_film_offset as f32 / aperture_y / film_aspect;
    camera.clip_start = MIN_CLIP_START.max(sample.near_clipping_plane as f32);
    camera.clip_end = sample.far_clipping_plane as f32;
    camera.focus_distance = sample.focus_distance as f32;
    camera.aperture_fstop = sample.f_stop as f32;
}
#[derive(Clone, Debug)]
pub struct AbcCameraReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub iobject_path: String,
    pub object_id: Option<u64>,
    pub camera: CameraData,
    pub schema_valid: bool,
    pub refcount: i32,
}
impl AbcCameraReader {
    pub fn new<P: AbcCameraReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self {
            name: args.object_name.clone(),
            object_name: args.object_name.clone(),
            data_name: if args.data_name.is_empty() { args.object_name.clone() } else { args.data_name.clone() },
            iobject_path: args.object_path.clone(),
            object_id: None,
            camera: CameraData::default(),
            schema_valid: provider.schema_valid(&args.object_path),
            refcount: 0,
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcCameraReaderProvider>(
        &self,
        provider: &P,
        schema_name: &str,
        object_type: &str,
    ) -> Result<(), String> {
        if !provider.camera_matches(schema_name) {
            return Err("Object type mismatch, Alembic object path pointed to Camera when importing, but not any more".into());
        }
        if object_type != "CAMERA" {
            return Err("Object type mismatch, Alembic object path points to Camera".into());
        }
        Ok(())
    }
    pub fn read_object_data<P: AbcCameraReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        let camera_id = provider.add_camera(&self.data_name.clone());
        read_camera_sample(provider, &self.iobject_path.clone(), selector, &mut self.camera);
        self.object_id = Some(provider.add_camera_object(&self.object_name.clone(), camera_id));
    }
    pub fn has_keyframing_helper<P: AbcCameraReaderProvider>(&self, provider: &P) -> bool {
        !provider.schema_is_constant(&self.iobject_path)
    }
}
/// Tracks which camera members changed so constant curves can be removed.
#[derive(Clone, Debug)]
pub struct CameraFCurveCreationHelper {
    pub object_path: String,
    pub camera: CameraData,
    pub member_modified: [bool; 11],
}
impl CameraFCurveCreationHelper {
    pub fn new(object_path: &str, camera: CameraData) -> Self {
        Self { object_path: object_path.to_string(), camera, member_modified: [false; 11] }
    }
    pub fn create_fcurves<P: AbcCameraReaderProvider>(&mut self, provider: &mut P, sample_count: i32) {
        for (_, rna_path) in CAMERA_PROPERTIES {
            provider.create_fcurve(rna_path, sample_count);
        }
    }
    pub fn set_fcurves_sample<P: AbcCameraReaderProvider>(
        &mut self,
        provider: &mut P,
        sample_index: i64,
        frame: f32,
        selector: SampleSelector,
    ) {
        let last = self.camera.property_values();
        read_camera_sample(provider, &self.object_path.clone(), selector, &mut self.camera);
        let current = self.camera.property_values();
        for (i, (_, rna_path)) in CAMERA_PROPERTIES.iter().enumerate() {
            provider.set_fcurve_sample(rna_path, sample_index, frame, current[i]);
            self.member_modified[i] |= last[i] != current[i];
        }
    }
    pub fn remove_unnecessary_fcurves<P: AbcCameraReaderProvider>(&mut self, provider: &mut P) {
        for (i, (_, rna_path)) in CAMERA_PROPERTIES.iter().enumerate() {
            if !self.member_modified[i] {
                provider.remove_fcurve(rna_path);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        constant: bool,
        removed: Vec<String>,
        created: u32,
    }
    impl AbcCameraReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn schema_is_constant(&self, _p: &str) -> bool { self.constant }
        fn camera_matches(&self, schema_name: &str) -> bool { schema_name == "Camera" }
        fn read_sample(&self, _p: &str, selector: SampleSelector) -> CameraSample {
            CameraSample {
                focal_length: 50.0 + selector.time,
                horizontal_aperture: 3.6,
                vertical_aperture: 2.4,
                horizontal_film_offset: 0.36,
                vertical_film_offset: 0.36,
                near_clipping_plane: 0.01,
                far_clipping_plane: 100.0,
                focus_distance: 5.0,
                f_stop: 2.8,
            }
        }
        fn stereo_properties(&self, _p: &str, _s: SampleSelector) -> Option<(f32, f32)> {
            Some((10.0, 0.065))
        }
        fn add_camera(&mut self, _n: &str) -> u64 { 1 }
        fn add_camera_object(&mut self, _n: &str, _c: u64) -> u64 { 2 }
        fn create_fcurve(&mut self, _r: &str, _n: i32) { self.created += 1; }
        fn set_fcurve_sample(&mut self, _r: &str, _i: i64, _f: f32, _v: f32) {}
        fn remove_fcurve(&mut self, rna_path: &str) { self.removed.push(rna_path.to_string()); }
    }
    #[test]
    fn sample_conversion() {
        let args = AbcReaderConstructorArgs { object_path: "/Cam".into(), object_name: "Cam".into(),
            data_name: "CamData".into(), schema_name: "Camera".into(), is_sequence: false };
        let mut provider = Fake::default();
        let mut reader = AbcCameraReader::new(&provider, &args);
        assert!(reader.valid());
        assert!(reader.accepts_object_type(&provider, "Camera", "CAMERA").is_ok());
        assert!(reader.accepts_object_type(&provider, "Camera", "MESH").is_err());
        reader.read_object_data(&mut provider, SampleSelector { time: 0.0 });
        assert_eq!(reader.object_id, Some(2));
        assert!((reader.camera.sensor_x - 36.0).abs() < 1e-4);
        assert!((reader.camera.shiftx - 0.1).abs() < 1e-4);
        assert!((reader.camera.shifty - 0.1).abs() < 1e-4);
        assert_eq!(reader.camera.clip_start, MIN_CLIP_START);
        assert_eq!(reader.camera.convergence_distance, 10.0);
        assert!(reader.has_keyframing_helper(&provider));
    }
    #[test]
    fn keyframing_removes_constant() {
        let mut provider = Fake::default();
        // Upstream flow: read_object_data already read the first sample into
        // the camera before the keyframing helper is created, so the first
        // set_fcurves_sample compares equal for constant properties.
        let mut camera = CameraData::default();
        read_camera_sample(&provider, "/Cam", SampleSelector { time: 0.0 }, &mut camera);
        let mut helper = CameraFCurveCreationHelper::new("/Cam", camera);
        helper.create_fcurves(&mut provider, 3);
        assert_eq!(provider.created, 11);
        helper.set_fcurves_sample(&mut provider, 0, 1.0, SampleSelector { time: 0.0 });
        helper.set_fcurves_sample(&mut provider, 1, 2.0, SampleSelector { time: 1.0 });
        helper.remove_unnecessary_fcurves(&mut provider);
        // Only lens changed between the two samples.
        assert_eq!(provider.removed.len(), 10);
        assert!(!provider.removed.contains(&"lens".to_string()));
    }
}
