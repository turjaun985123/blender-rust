//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_object.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_object.h";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: Alembic IObject/IXformSchema and cache-file modifier behind AbcObjectReaderProvider trait; settings, reader state and virtual surface preserved";

#[derive(Clone, Debug)]
pub struct ImportSettings {
    pub blender_archive_version_prior_44: bool,
    pub do_convert_mat: bool,
    pub conversion_mat: [[f32; 4]; 4],
    pub from_up: i32,
    pub from_forward: i32,
    pub scale: f32,
    pub is_sequence: bool,
    pub set_frame_range: bool,
    pub sequence_min_frame: i32,
    pub sequence_max_frame: i32,
    pub read_flag: i32,
    pub velocity_name: String,
    pub velocity_scale: f32,
    pub validate_meshes: bool,
    pub always_add_cache_reader: bool,
    pub cache_file: Option<u64>,
}
impl Default for ImportSettings {
    fn default() -> Self {
        Self {
            blender_archive_version_prior_44: false,
            do_convert_mat: false,
            conversion_mat: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
            from_up: 0,
            from_forward: 0,
            scale: 1.0,
            is_sequence: false,
            set_frame_range: false,
            sequence_min_frame: 0,
            sequence_max_frame: 1,
            read_flag: 0,
            velocity_name: String::new(),
            velocity_scale: 1.0,
            validate_meshes: false,
            always_add_cache_reader: false,
            cache_file: None,
        }
    }
}
/// Animated when reading a sequence or the schema is not constant.
pub fn has_animations(schema_is_constant: bool, settings: &ImportSettings) -> bool {
    settings.is_sequence || !schema_is_constant
}
#[derive(Clone, Debug)]
pub struct AbcReadGeometryParams {
    pub velocity_name: String,
    pub read_flag: i32,
    pub velocity_scale: f32,
}
impl Default for AbcReadGeometryParams {
    fn default() -> Self {
        Self { velocity_name: String::new(), read_flag: 0, velocity_scale: 1.0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub object_name: String,
    pub schema_name: String,
    pub settings: ImportSettings,
}
pub fn create_reader_constructor_args(object_path: &str, object_name: &str, schema_name: &str, settings: ImportSettings) -> AbcReaderConstructorArgs {
    AbcReaderConstructorArgs {
        object_path: object_path.to_string(),
        object_name: object_name.to_string(),
        schema_name: schema_name.to_string(),
        settings,
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
    pub index: i64,
}
/// External Alembic/Blender surface for object readers.
pub trait AbcObjectReaderProvider {
    fn xform_matrix(&self, object_path: &str, time: f64) -> Option<[[f64; 4]; 4]>;
    fn xform_inherits(&self, object_path: &str) -> bool;
    fn visibility_at(&self, object_path: &str, time: f64) -> Option<bool>;
    fn add_cache_modifier(&mut self, object_id: u64, object_path: &str);
}
#[derive(Clone, Debug)]
pub struct AbcObjectReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub object_id: Option<u64>,
    pub iobject_path: String,
    pub settings: ImportSettings,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
    pub inherits_xform: bool,
    pub has_visibility_keyframes: bool,
    pub parent_reader: Option<usize>,
}
impl AbcObjectReader {
    pub fn new(args: &AbcReaderConstructorArgs) -> Self {
        Self {
            name: args.object_name.clone(),
            object_name: args.object_name.clone(),
            data_name: args.object_name.clone(),
            object_id: None,
            iobject_path: args.object_path.clone(),
            settings: args.settings.clone(),
            is_reading_a_file_sequence: args.settings.is_sequence,
            refcount: 0,
            inherits_xform: true,
            has_visibility_keyframes: false,
            parent_reader: None,
        }
    }
    pub fn iobject(&self) -> &str { &self.iobject_path }
    pub fn object(&self) -> Option<u64> { self.object_id }
    pub fn set_object(&mut self, object_id: u64) { self.object_id = Some(object_id); }
    pub fn name(&self) -> &str { &self.name }
    pub fn object_name(&self) -> &str { &self.object_name }
    pub fn data_name(&self) -> &str { &self.data_name }
    pub fn inherits_xform(&self) -> bool { self.inherits_xform }
    pub fn has_visibility_keyframes(&self) -> bool { self.has_visibility_keyframes }
    pub fn refcount(&self) -> i32 { self.refcount }
    pub fn incref(&mut self) { self.refcount += 1; }
    pub fn decref(&mut self) { self.refcount -= 1; }
    pub fn determine_inherits_xform<P: AbcObjectReaderProvider>(&mut self, provider: &P) {
        self.inherits_xform = provider.xform_inherits(&self.iobject_path);
    }
    pub fn add_cache_modifier<P: AbcObjectReaderProvider>(&mut self, provider: &mut P) {
        if let Some(object_id) = self.object_id {
            provider.add_cache_modifier(object_id, &self.iobject_path.clone());
        }
    }
}
/// Virtual surface of a concrete reader.
pub trait AbcObjectReaderKind {
    fn base(&self) -> &AbcObjectReader;
    fn valid(&self) -> bool;
    fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String>;
    fn read_object_data(&mut self, selector: SampleSelector);
    fn read_geometry(&mut self, _selector: SampleSelector, _params: &AbcReadGeometryParams) -> Result<(), String> {
        Ok(())
    }
    fn topology_changed(&self, _selector: SampleSelector) -> bool { false }
    fn has_keyframing_helper(&self) -> bool { false }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_refcount() {
        let settings = ImportSettings::default();
        assert_eq!(settings.scale, 1.0);
        assert_eq!(settings.sequence_max_frame, 1);
        assert!(!has_animations(true, &settings));
        assert!(has_animations(false, &settings));
        let args = create_reader_constructor_args("/Cube", "Cube", "PolyMesh", settings);
        let mut reader = AbcObjectReader::new(&args);
        assert_eq!(reader.refcount(), 0);
        reader.incref();
        assert_eq!(reader.refcount(), 1);
        reader.decref();
        assert_eq!(reader.refcount(), 0);
        assert_eq!(reader.iobject(), "/Cube");
    }
}
