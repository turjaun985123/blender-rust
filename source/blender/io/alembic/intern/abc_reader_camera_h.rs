//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_camera.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_camera.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: Alembic ICameraSchema behind AbcCameraReaderProvider trait; reader declaration preserved";

#[derive(Clone, Debug, Default)]
pub struct ImportSettings {
    pub blender_archive_version_prior_44: bool,
    pub scale: f32,
    pub is_sequence: bool,
    pub velocity_name: String,
    pub velocity_scale: f32,
    pub validate_meshes: bool,
}
#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub schema_name: String,
    pub settings: ImportSettings,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
    pub index: i64,
}
#[derive(Clone, Debug, Default)]
pub struct AbcReadGeometryParams {
    pub velocity_name: String,
    pub read_flag: i32,
    pub velocity_scale: f32,
}
/// Shared reader state (stand-in AbcObjectReader members).
#[derive(Clone, Debug, Default)]
pub struct AbcObjectReaderBase {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub object_id: Option<u64>,
    pub iobject_path: String,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
    pub inherits_xform: bool,
    pub has_visibility_keyframes: bool,
    pub parent_reader: Option<usize>,
}
impl AbcObjectReaderBase {
    pub fn new(args: &AbcReaderConstructorArgs) -> Self {
        Self { name: args.object_name.clone(), object_name: args.object_name.clone(),
               data_name: args.object_name.clone(), iobject_path: args.object_path.clone(),
               is_reading_a_file_sequence: args.settings.is_sequence, refcount: 0,
               ..Default::default() }
    }
    pub fn incref(&mut self) { self.refcount += 1; }
    pub fn decref(&mut self) { self.refcount -= 1; }
}

pub trait AbcCameraReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn read_camera_data(&mut self, object_path: &str, selector: SampleSelector);
}
#[derive(Clone, Debug)]
pub struct AbcCameraReader {
    pub base: AbcObjectReaderBase,
    pub schema_valid: bool,
}
impl AbcCameraReader {
    pub fn new<P: AbcCameraReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self { base: AbcObjectReaderBase::new(args), schema_valid: provider.schema_valid(&args.object_path) }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "Camera" {
            return Err("not a camera schema".into());
        }
        match object_type {
            None | Some("CAMERA") => Ok(()),
            Some(other) => Err(format!("cannot read camera into {other} object")),
        }
    }
    pub fn read_object_data<P: AbcCameraReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        provider.read_camera_data(&self.base.iobject_path.clone(), selector);
    }
    /// Cameras provide a keyframing helper for animated lens properties.
    pub fn has_keyframing_helper(&self) -> bool { true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcCameraReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn read_camera_data(&mut self, _p: &str, _s: SampleSelector) {}
    }
    #[test]
    fn accepts_only_camera() {
        let args = AbcReaderConstructorArgs { object_path: "/Cam".into(), object_name: "Cam".into(), ..Default::default() };
        let reader = AbcCameraReader::new(&Fake, &args);
        assert!(reader.valid());
        assert!(reader.accepts_object_type("Camera", Some("CAMERA")).is_ok());
        assert!(reader.accepts_object_type("Camera", Some("MESH")).is_err());
        assert!(reader.accepts_object_type("PolyMesh", None).is_err());
    }
}
