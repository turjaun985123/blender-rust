//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_points.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_points.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: Alembic IPointsSchema/sample behind AbcPointsReaderProvider trait; reader declaration preserved";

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

#[derive(Clone, Debug, Default)]
pub struct PointsSample {
    pub positions: Vec<[f32; 3]>,
    pub ids: Vec<u64>,
}
pub trait AbcPointsReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn read_points_sample(&mut self, object_path: &str, selector: SampleSelector) -> PointsSample;
}
#[derive(Clone, Debug)]
pub struct AbcPointsReader {
    pub base: AbcObjectReaderBase,
    pub schema_valid: bool,
    pub sample: PointsSample,
}
impl AbcPointsReader {
    pub fn new<P: AbcPointsReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self { base: AbcObjectReaderBase::new(args), schema_valid: provider.schema_valid(&args.object_path),
               sample: PointsSample::default() }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "Points" {
            return Err("not a points schema".into());
        }
        match object_type {
            None | Some("POINTCLOUD") => Ok(()),
            Some(other) => Err(format!("cannot read points into {other} object")),
        }
    }
    pub fn read_object_data<P: AbcPointsReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) {
        self.sample = provider.read_points_sample(&self.base.iobject_path.clone(), selector);
    }
    pub fn read_geometry<P: AbcPointsReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        _params: &AbcReadGeometryParams,
    ) -> Result<PointsSample, String> {
        if !self.valid() {
            return Err("invalid points schema".into());
        }
        Ok(provider.read_points_sample(&self.base.iobject_path.clone(), selector))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcPointsReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn read_points_sample(&mut self, _p: &str, _s: SampleSelector) -> PointsSample {
            PointsSample { positions: vec![[0.0; 3]], ids: vec![1] }
        }
    }
    #[test]
    fn reads_points() {
        let args = AbcReaderConstructorArgs { object_path: "/Pts".into(), object_name: "Pts".into(), ..Default::default() };
        let mut reader = AbcPointsReader::new(&Fake, &args);
        assert!(reader.accepts_object_type("Points", Some("POINTCLOUD")).is_ok());
        reader.read_object_data(&mut Fake, SampleSelector::default());
        assert_eq!(reader.sample.positions.len(), 1);
    }
}
