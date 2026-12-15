//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_hair.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_hair.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: Alembic OCurves/OCurvesSchema and particle hair behind AbcHairProvider trait; hair writer declaration preserved";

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
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub object_name: String,
    pub visible: bool,
    pub has_custom_properties: bool,
    pub is_animated: bool,
}

/// Buffers filled for one hair sample.
#[derive(Clone, Debug, Default)]
pub struct HairSampleBuffers {
    pub verts: Vec<[f32; 3]>,
    pub norm_values: Vec<[f32; 3]>,
    pub uv_values: Vec<[f32; 2]>,
    pub hvertices: Vec<i32>,
}
pub trait AbcHairProvider {
    fn create_curves(&mut self, parent_path: &str, name: &str) -> String;
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
    fn write_curves_sample(&mut self, abc_path: &str, buffers: &HairSampleBuffers);
}
#[derive(Clone, Debug)]
pub struct AbcHairWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_curves_path: String,
    pub uv_warning_shown: bool,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcHairWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_curves_path: String::new(), uv_warning_shown: false,
               frame_has_been_written: false, is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcHairProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_curves_path = provider.create_curves(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_curves_path }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool { context.is_animated }
    pub fn abc_prop_for_custom_props<P: AbcHairProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_curves_path)
    }
    /// Warn once when UVs are requested but the emitter has none.
    pub fn note_missing_uvs(&mut self) -> bool {
        if self.uv_warning_shown { return false; }
        self.uv_warning_shown = true;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcHairProvider for Fake {
        fn create_curves(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn custom_props_compound(&mut self, p: &str) -> Option<String> { Some(format!("{p}.userProperties")) }
        fn write_curves_sample(&mut self, _p: &str, _b: &HairSampleBuffers) {}
    }
    #[test]
    fn uv_warning_once() {
        let mut w = AbcHairWriter::new(AbcWriterConstructorArgs::default());
        assert!(w.note_missing_uvs());
        assert!(!w.note_missing_uvs());
        w.create_alembic_objects(&mut Fake, &HierarchyContext::default());
    }
}
