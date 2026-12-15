//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_curves.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_curves.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: Alembic ICurvesSchema behind AbcCurveReaderProvider trait; reader declaration preserved";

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
pub struct CurvesSample {
    pub positions: Vec<[f32; 3]>,
    pub curve_vertex_counts: Vec<i32>,
    pub widths: Vec<f32>,
}
pub trait AbcCurveReaderProvider {
    fn schema_valid(&self, object_path: &str) -> bool;
    fn read_curves_sample(&mut self, object_path: &str, selector: SampleSelector) -> CurvesSample;
}
#[derive(Clone, Debug)]
pub struct AbcCurveReader {
    pub base: AbcObjectReaderBase,
    pub schema_valid: bool,
}
impl AbcCurveReader {
    pub fn new<P: AbcCurveReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        Self { base: AbcObjectReaderBase::new(args), schema_valid: provider.schema_valid(&args.object_path) }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type(&self, schema_name: &str, object_type: Option<&str>) -> Result<(), String> {
        if schema_name != "Curves" {
            return Err("not a curves schema".into());
        }
        match object_type {
            None | Some("CURVES") | Some("CURVE") => Ok(()),
            Some(other) => Err(format!("cannot read curves into {other} object")),
        }
    }
    pub fn read_object_data<P: AbcCurveReaderProvider>(&mut self, provider: &mut P, selector: SampleSelector) -> CurvesSample {
        provider.read_curves_sample(&self.base.iobject_path.clone(), selector)
    }
    pub fn read_geometry<P: AbcCurveReaderProvider>(
        &mut self,
        provider: &mut P,
        selector: SampleSelector,
        _params: &AbcReadGeometryParams,
    ) -> Result<CurvesSample, String> {
        if !self.valid() {
            return Err("invalid curves schema".into());
        }
        Ok(provider.read_curves_sample(&self.base.iobject_path.clone(), selector))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcCurveReaderProvider for Fake {
        fn schema_valid(&self, _p: &str) -> bool { true }
        fn read_curves_sample(&mut self, _p: &str, _s: SampleSelector) -> CurvesSample {
            CurvesSample { positions: vec![[0.0; 3], [1.0; 3]], curve_vertex_counts: vec![2], widths: vec![] }
        }
    }
    #[test]
    fn reads_curves() {
        let args = AbcReaderConstructorArgs { object_path: "/Hair".into(), object_name: "Hair".into(), ..Default::default() };
        let mut reader = AbcCurveReader::new(&Fake, &args);
        assert!(reader.accepts_object_type("Curves", Some("CURVES")).is_ok());
        let sample = reader.read_geometry(&mut Fake, SampleSelector::default(), &AbcReadGeometryParams::default()).unwrap();
        assert_eq!(sample.curve_vertex_counts, vec![2]);
    }
}
