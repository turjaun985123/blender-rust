//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_camera.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_camera.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: Alembic OCamera sample/property writes and scene resolution behind AbcCameraProvider trait; sample computation preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub export_custom_properties: bool,
    pub global_scale: f32,
    pub frame_start: f64,
    pub frame_end: f64,
    pub time_sampling_index_shapes: u32,
    pub time_sampling_index_transforms: u32,
}

pub const STEREO_DISTANCE_PROP: &str = "stereoDistance";
pub const EYE_SEPARATION_PROP: &str = "eyeSeparation";
pub const RENDER_RES_X_PROP: &str = "resx";
pub const RENDER_RES_Y_PROP: &str = "resy";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, Panoramic }
#[derive(Clone, Debug)]
pub struct CameraData {
    pub camera_type: CameraType,
    pub lens: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub focus_distance: f32,
    pub focus_object_location: Option<[f32; 3]>,
    pub aperture_fstop: f32,
    pub convergence_distance: f32,
    pub interocular_distance: f32,
}
impl Default for CameraData {
    fn default() -> Self {
        Self { camera_type: CameraType::Perspective, lens: 50.0, sensor_x: 36.0, sensor_y: 24.0,
               shiftx: 0.0, shifty: 0.0, clip_start: 0.1, clip_end: 100.0, focus_distance: 10.0,
               focus_object_location: None, aperture_fstop: 2.8, convergence_distance: 0.0,
               interocular_distance: 0.065 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub camera: CameraData,
    pub object_location: [f32; 3],
}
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
    pub lens_squeeze_ratio: f64,
}
pub trait AbcCameraProvider {
    fn create_camera(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn create_float_property(&mut self, abc_path: &str, name: &str, timesample_index: Option<u32>);
    fn set_float_property(&mut self, abc_path: &str, name: &str, value: f32);
    fn render_resolution(&self) -> (i32, i32);
    fn write_camera_sample(&mut self, abc_path: &str, sample: &CameraSample);
}
#[derive(Clone, Debug)]
pub struct AbcCameraWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_camera_path: String,
    pub timesample_index: u32,
}
impl AbcCameraWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_camera_path: String::new(), timesample_index }
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        context.camera.camera_type == CameraType::Perspective
    }
    pub fn create_alembic_objects<P: AbcCameraProvider>(&mut self, provider: &mut P) {
        self.abc_camera_path = provider.create_camera(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
        let path = self.abc_camera_path.clone();
        provider.create_float_property(&path, STEREO_DISTANCE_PROP, Some(self.timesample_index));
        provider.create_float_property(&path, EYE_SEPARATION_PROP, Some(self.timesample_index));
        provider.create_float_property(&path, RENDER_RES_X_PROP, None);
        provider.create_float_property(&path, RENDER_RES_Y_PROP, None);
        let (width, height) = provider.render_resolution();
        provider.set_float_property(&path, RENDER_RES_X_PROP, width as f32);
        provider.set_float_property(&path, RENDER_RES_Y_PROP, height as f32);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_camera_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_camera_path) }
    pub fn do_write<P: AbcCameraProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let cam = &context.camera;
        let path = self.abc_camera_path.clone();
        provider.set_float_property(&path, STEREO_DISTANCE_PROP, cam.convergence_distance);
        provider.set_float_property(&path, EYE_SEPARATION_PROP, cam.interocular_distance);
        let aperture_x = cam.sensor_x as f64 / 10.0;
        let aperture_y = cam.sensor_y as f64 / 10.0;
        let film_aspect = aperture_x / aperture_y;
        let focus_distance = match cam.focus_object_location {
            Some(loc) => {
                let d = [context.object_location[0] - loc[0],
                         context.object_location[1] - loc[1],
                         context.object_location[2] - loc[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() as f64
            }
            None => cam.focus_distance as f64,
        };
        let sample = CameraSample {
            focal_length: cam.lens as f64,
            horizontal_aperture: aperture_x,
            vertical_aperture: aperture_y,
            horizontal_film_offset: aperture_x * cam.shiftx as f64,
            vertical_film_offset: aperture_y * cam.shifty as f64 * film_aspect,
            near_clipping_plane: cam.clip_start as f64,
            far_clipping_plane: cam.clip_end as f64,
            focus_distance,
            f_stop: cam.aperture_fstop as f64,
            lens_squeeze_ratio: 1.0,
        };
        provider.write_camera_sample(&path, &sample);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { props: Vec<(String, f32)>, sample: Option<CameraSample> }
    impl AbcCameraProvider for Fake {
        fn create_camera(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn create_float_property(&mut self, _p: &str, _n: &str, _t: Option<u32>) {}
        fn set_float_property(&mut self, _p: &str, n: &str, v: f32) { self.props.push((n.to_string(), v)); }
        fn render_resolution(&self) -> (i32, i32) { (1920, 1080) }
        fn write_camera_sample(&mut self, _p: &str, s: &CameraSample) { self.sample = Some(*s); }
    }
    #[test]
    fn sample_computation() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/".into(), abc_name: "Cam".into(), ..Default::default() };
        let mut w = AbcCameraWriter::new(args);
        let mut provider = Fake::default();
        w.create_alembic_objects(&mut provider);
        assert!(provider.props.contains(&("resx".to_string(), 1920.0)));
        let mut context = HierarchyContext::default();
        context.camera.shiftx = 0.5;
        context.camera.shifty = 0.5;
        context.camera.focus_object_location = Some([3.0, 4.0, 0.0]);
        assert!(w.is_supported(&context));
        w.do_write(&mut provider, &context);
        let sample = provider.sample.unwrap();
        assert_eq!(sample.horizontal_aperture, 3.6);
        assert!((sample.horizontal_film_offset - 1.8).abs() < 1e-9);
        assert!((sample.vertical_film_offset - 1.8).abs() < 1e-9);
        assert_eq!(sample.focus_distance, 5.0);
        assert_eq!(sample.lens_squeeze_ratio, 1.0);
        context.camera.camera_type = CameraType::Orthographic;
        assert!(!w.is_supported(&context));
    }
}
