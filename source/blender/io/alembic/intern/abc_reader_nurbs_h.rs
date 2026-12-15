//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_nurbs.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_nurbs.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: Alembic INuPatchSchema/IObject behind AbcNurbsReaderProvider trait; reader declaration preserved";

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

pub trait AbcNurbsReaderProvider {
    /// Child patch objects under `object_path` (path, schema-valid pairs).
    fn nurbs_patches(&self, object_path: &str) -> Vec<(String, bool)>;
    fn read_nurbs_data(&mut self, patch_path: &str, selector: SampleSelector);
}
#[derive(Clone, Debug)]
pub struct AbcNurbsReader {
    pub base: AbcObjectReaderBase,
    /// (patch object path, schema valid) per NuPatch.
    pub schemas: Vec<(String, bool)>,
}
impl AbcNurbsReader {
    pub fn new<P: AbcNurbsReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        let mut reader = Self { base: AbcObjectReaderBase::new(args), schemas: Vec::new() };
        reader.get_nurbs_patches(provider, &args.object_path);
        reader
    }
    pub fn valid(&self) -> bool {
        !self.schemas.is_empty() && self.schemas.iter().all(|(_, valid)| *valid)
    }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "NuPatch" && self.schemas.is_empty() {
            return Err("no nurbs patches found".into());
        }
        match object_type {
            None | Some("SURFACE") => Ok(()),
            Some(other) => Err(format!("cannot read nurbs into {other} object")),
        }
    }
    pub fn read_object_data<P: AbcNurbsReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        for (path, _) in self.schemas.clone() {
            provider.read_nurbs_data(&path, selector);
        }
    }
    fn get_nurbs_patches<P: AbcNurbsReaderProvider>(&mut self, provider: &P, object_path: &str) {
        self.schemas = provider.nurbs_patches(object_path);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcNurbsReaderProvider for Fake {
        fn nurbs_patches(&self, _p: &str) -> Vec<(String, bool)> {
            vec![("/Surf/patch0".into(), true), ("/Surf/patch1".into(), true)]
        }
        fn read_nurbs_data(&mut self, _p: &str, _s: SampleSelector) {}
    }
    #[test]
    fn collects_patches() {
        let args = AbcReaderConstructorArgs { object_path: "/Surf".into(), object_name: "Surf".into(), ..Default::default() };
        let reader = AbcNurbsReader::new(&Fake, &args);
        assert!(reader.valid());
        assert_eq!(reader.schemas.len(), 2);
        assert!(reader.accepts_object_type("NuPatch", Some("SURFACE")).is_ok());
    }
}
