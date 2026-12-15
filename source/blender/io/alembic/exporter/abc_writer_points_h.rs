//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_points.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_points.h";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: Alembic OPoints/OPointsSchema behind AbcPointsProvider trait; particle and point-cloud writer declarations preserved";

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

#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub point_count: usize,
    pub attribute_names: Vec<String>,
}
pub trait AbcPointsProvider {
    fn create_points(&mut self, parent_path: &str, name: &str) -> String;
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
    fn write_arb_geo_params(&mut self, abc_path: &str, cloud: &PointCloud, num_geom_samples: usize);
}
/// Particle-system points writer.
#[derive(Clone, Debug)]
pub struct AbcPointsWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_points_path: String,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcPointsWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_points_path: String::new(), frame_has_been_written: false,
               is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcPointsProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_points_path = provider.create_points(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_points_path }
    pub fn abc_prop_for_custom_props<P: AbcPointsProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_points_path)
    }
    pub fn is_supported(&self, has_particle_system: bool) -> bool { has_particle_system }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool { context.is_animated }
}
/// Point-cloud object writer, with arbitrary geometry parameters.
#[derive(Clone, Debug)]
pub struct AbcPointCloudWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_points_path: String,
    pub has_attribute_maps: bool,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcPointCloudWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_points_path: String::new(), has_attribute_maps: false,
               frame_has_been_written: false, is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcPointsProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        self.abc_points_path = provider.create_points(&self.args.abc_parent_path, &self.args.abc_name);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_points_path }
    pub fn abc_prop_for_custom_props<P: AbcPointsProvider>(&mut self, provider: &mut P) -> Option<String> {
        provider.custom_props_compound(&self.abc_points_path)
    }
    pub fn write_arb_geo_params<P: AbcPointsProvider>(&mut self, provider: &mut P, cloud: &PointCloud, num_geom_samples: usize) {
        self.has_attribute_maps = true;
        provider.write_arb_geo_params(&self.abc_points_path, cloud, num_geom_samples);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcPointsProvider for Fake {
        fn create_points(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn custom_props_compound(&mut self, p: &str) -> Option<String> { Some(format!("{p}.userProperties")) }
        fn write_arb_geo_params(&mut self, _p: &str, _c: &PointCloud, _n: usize) {}
    }
    #[test]
    fn points_writers_create() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/root".into(), abc_name: "Pts".into(), ..Default::default() };
        let mut w = AbcPointsWriter::new(args.clone());
        assert!(!w.is_supported(false));
        w.create_alembic_objects(&mut Fake, &HierarchyContext::default());
        assert_eq!(w.alembic_object_path(), "/root/Pts");
        let mut cloud = AbcPointCloudWriter::new(args);
        cloud.create_alembic_objects(&mut Fake, &HierarchyContext::default());
        cloud.write_arb_geo_params(&mut Fake, &PointCloud::default(), 1);
        assert!(cloud.has_attribute_maps);
    }
}
