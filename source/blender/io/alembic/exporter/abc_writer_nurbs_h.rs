//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_nurbs.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_nurbs.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: Alembic ONuPatch/ONuPatchSchema behind AbcNurbsProvider trait; nurbs and nurbs-mesh writer declarations preserved";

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
pub struct ExportMesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub needs_free: bool,
}
pub trait AbcNurbsProvider {
    fn create_nu_patch(&mut self, parent_path: &str, name: &str) -> String;
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
    fn evaluate_nurbs_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
}
/// One ONuPatch is created per NURBS surface in the object.
#[derive(Clone, Debug)]
pub struct AbcNurbsWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_nurbs_paths: Vec<String>,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcNurbsWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_nurbs_paths: Vec::new(), frame_has_been_written: false,
               is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcNurbsProvider>(&mut self, provider: &mut P, _c: &HierarchyContext, surface_count: usize) {
        self.abc_nurbs_paths = (0..surface_count)
            .map(|i| provider.create_nu_patch(&self.args.abc_parent_path, &format!("{}_{}", self.args.abc_name, i)))
            .collect();
    }
    /// The first patch acts as the writer's Alembic object upstream.
    pub fn alembic_object_path(&self) -> Option<&str> {
        self.abc_nurbs_paths.first().map(|s| s.as_str())
    }
    pub fn is_supported(&self, surface_count: usize) -> bool { surface_count > 0 }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool { context.is_animated }
    pub fn abc_prop_for_custom_props<P: AbcNurbsProvider>(&mut self, provider: &mut P) -> Option<String> {
        let path = self.alembic_object_path()?.to_string();
        provider.custom_props_compound(&path)
    }
}
#[derive(Clone, Debug)]
pub struct AbcNurbsMeshWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_mesh_path: String,
}
impl AbcNurbsMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self { Self { args, abc_mesh_path: String::new() } }
    pub fn get_export_mesh<P: AbcNurbsProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> Option<ExportMesh> {
        provider.evaluate_nurbs_mesh(context.object_id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl AbcNurbsProvider for Fake {
        fn create_nu_patch(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn custom_props_compound(&mut self, p: &str) -> Option<String> { Some(format!("{p}.userProperties")) }
        fn evaluate_nurbs_mesh(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
    }
    #[test]
    fn one_patch_per_surface() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/root".into(), abc_name: "Surf".into(), ..Default::default() };
        let mut w = AbcNurbsWriter::new(args);
        assert!(!w.is_supported(0));
        w.create_alembic_objects(&mut Fake, &HierarchyContext::default(), 2);
        assert_eq!(w.abc_nurbs_paths.len(), 2);
        assert_eq!(w.alembic_object_path(), Some("/root/Surf_0"));
    }
}
