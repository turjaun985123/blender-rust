//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_curves.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_curves.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: Alembic OCurves/OCurvesSchema behind AbcCurvesProvider trait; curve and curve-mesh writer declarations preserved";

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

/// Stand-in curves geometry summary.
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub curve_count: usize,
    pub point_count: usize,
    pub attribute_names: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct ExportMesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub needs_free: bool,
}
pub trait AbcCurvesProvider {
    fn create_curves(&mut self, parent_path: &str, name: &str) -> String;
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
    fn write_arb_geo_params(&mut self, abc_path: &str, curves: &CurvesGeometry, num_geom_samples: usize);
    fn evaluate_curve_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
}
#[derive(Clone, Debug)]
pub struct AbcCurveWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_curve_path: String,
    pub has_attribute_maps: bool,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcCurveWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_curve_path: String::new(), has_attribute_maps: false,
               frame_has_been_written: false, is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcCurvesProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_curve_path = provider.create_curves(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_curve_path }
    pub fn abc_prop_for_custom_props<P: AbcCurvesProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_curve_path)
    }
    pub fn write_arb_geo_params<P: AbcCurvesProvider>(&mut self, provider: &mut P, curves: &CurvesGeometry, num_geom_samples: usize) {
        self.has_attribute_maps = true;
        provider.write_arb_geo_params(&self.abc_curve_path, curves, num_geom_samples);
    }
}
/// Curves exported as mesh (generic mesh writer subclass upstream).
#[derive(Clone, Debug)]
pub struct AbcCurveMeshWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_mesh_path: String,
}
impl AbcCurveMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_mesh_path: String::new() }
    }
    pub fn get_export_mesh<P: AbcCurvesProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> Option<ExportMesh> {
        provider.evaluate_curve_mesh(context.object_id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcCurvesProvider for Fake {
        fn create_curves(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn custom_props_compound(&mut self, p: &str) -> Option<String> { Some(format!("{p}.userProperties")) }
        fn write_arb_geo_params(&mut self, _p: &str, _c: &CurvesGeometry, _n: usize) {}
        fn evaluate_curve_mesh(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
    }
    #[test]
    fn creates_curves() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/root".into(), abc_name: "Hair".into(), ..Default::default() };
        let mut w = AbcCurveWriter::new(args);
        w.create_alembic_objects(&mut Fake, &HierarchyContext::default());
        assert_eq!(w.alembic_object_path(), "/root/Hair");
        w.write_arb_geo_params(&mut Fake, &CurvesGeometry::default(), 1);
        assert!(w.has_attribute_maps);
    }
}
