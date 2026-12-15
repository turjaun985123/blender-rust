//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_camera.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_camera.h";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: Alembic OCamera/OCameraSchema and float properties behind AbcCameraProvider trait; writer declaration preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_archive: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub hierarchy_iterator: u64,
    pub export_custom_properties: bool,
    pub global_scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType {
    Perspective,
    Orthographic,
    Panoramic,
}

#[derive(Clone, Debug)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub camera_type: CameraType,
    pub has_custom_properties: bool,
    pub is_stereo: bool,
}
impl Default for HierarchyContext {
    fn default() -> Self {
        Self { object_id: 0, camera_type: CameraType::Perspective, has_custom_properties: false, is_stereo: false }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CameraSample {
    pub focal_length: f64,
    pub horizontal_aperture: f64,
    pub vertical_aperture: f64,
    pub horizontal_film_offset: f64,
    pub vertical_film_offset: f64,
    pub lens_squeeze_ratio: f64,
    pub overscan_left: f64,
    pub overscan_right: f64,
    pub overscan_top: f64,
    pub overscan_bottom: f64,
    pub f_stop: f64,
    pub focus_distance: f64,
    pub shutter_open: f64,
    pub shutter_close: f64,
    pub near_clipping_plane: f64,
    pub far_clipping_plane: f64,
}

pub trait AbcCameraProvider {
    fn create_camera(&mut self, parent_path: &str, name: &str) -> String;
    fn write_camera_sample(&mut self, abc_path: &str, sample: &CameraSample);
    fn write_stereo_properties(&mut self, abc_path: &str, stereo_distance: f32, eye_separation: f32);
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
}

#[derive(Clone, Debug)]
pub struct AbcCameraWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_camera_path: String,
    pub has_custom_data_container: bool,
    pub has_stereo_distance_property: bool,
    pub has_eye_separation_property: bool,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcCameraWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self {
            args,
            abc_camera_path: String::new(),
            has_custom_data_container: false,
            has_stereo_distance_property: false,
            has_eye_separation_property: false,
            frame_has_been_written: false,
            is_animated: false,
            timesample_index: 0,
        }
    }
    pub fn create_alembic_objects<P: AbcCameraProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_camera_path = provider.create_camera(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str {
        &self.abc_camera_path
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        context.camera_type == CameraType::Perspective
    }
    pub fn abc_prop_for_custom_props<P: AbcCameraProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_camera_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeProvider;
    impl AbcCameraProvider for FakeProvider {
        fn create_camera(&mut self, parent_path: &str, name: &str) -> String {
            format!("{parent_path}/{name}")
        }
        fn write_camera_sample(&mut self, _p: &str, _s: &CameraSample) {}
        fn write_stereo_properties(&mut self, _p: &str, _d: f32, _e: f32) {}
        fn custom_props_compound(&mut self, abc_path: &str) -> Option<String> {
            Some(format!("{abc_path}.userProperties"))
        }
    }
    #[test]
    fn panoramic_unsupported() {
        let writer = AbcCameraWriter::new(AbcWriterConstructorArgs::default());
        let pano = HierarchyContext { camera_type: CameraType::Panoramic, ..Default::default() };
        assert!(!writer.is_supported(&pano));
        assert!(writer.is_supported(&HierarchyContext::default()));
    }
    #[test]
    fn creates_camera() {
        let args = AbcWriterConstructorArgs {
            abc_parent_path: "/root".into(),
            abc_name: "Camera".into(),
            ..Default::default()
        };
        let mut writer = AbcCameraWriter::new(args);
        writer.create_alembic_objects(&mut FakeProvider, &HierarchyContext::default());
        assert_eq!(writer.alembic_object_path(), "/root/Camera");
    }
}
