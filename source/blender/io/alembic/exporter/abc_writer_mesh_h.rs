//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_mesh.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_mesh.h";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: Alembic OPolyMesh/OSubD schemas and modifier evaluation behind AbcMeshProvider trait; generic and mesh writer declarations preserved";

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
/// Custom-data streaming configuration (stand-in CDStreamConfig flags).
#[derive(Clone, Copy, Debug, Default)]
pub struct CdStreamConfig {
    pub export_uvs: bool,
    pub export_normals: bool,
    pub export_vertex_colors: bool,
    pub export_orcos: bool,
}
pub trait AbcMeshProvider {
    fn create_poly_mesh(&mut self, parent_path: &str, name: &str) -> String;
    fn create_subd(&mut self, parent_path: &str, name: &str) -> String;
    fn custom_props_compound(&mut self, abc_path: &str) -> Option<String>;
    fn write_subdiv_levels(&mut self, abc_path: &str, render_levels: i32, viewport_levels: i32);
    fn evaluate_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn free_export_mesh(&mut self, mesh: ExportMesh);
}
/// Geometry writer not assuming a mesh object; poly-mesh or subdivision
/// surface depending on `is_subd` (export option plus a subdiv modifier).
#[derive(Clone, Debug)]
pub struct AbcGenericMeshWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_poly_mesh_path: String,
    pub abc_subdiv_path: String,
    pub has_custom_data_container: bool,
    pub has_subdiv_render_levels: bool,
    pub has_subdiv_viewport_levels: bool,
    pub is_subd: bool,
    /// Stand-in subdivision modifier id.
    pub subsurf_modifier: Option<u64>,
    pub custom_data_config: CdStreamConfig,
    pub has_attribute_maps: bool,
    /// Face-set names created so far, across frames.
    pub face_set_names: Vec<String>,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcGenericMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { args, abc_poly_mesh_path: String::new(), abc_subdiv_path: String::new(),
               has_custom_data_container: false, has_subdiv_render_levels: false,
               has_subdiv_viewport_levels: false, is_subd: false, subsurf_modifier: None,
               custom_data_config: CdStreamConfig::default(), has_attribute_maps: false,
               face_set_names: Vec::new(), frame_has_been_written: false,
               is_animated: false, timesample_index: 0 }
    }
    pub fn create_alembic_objects<P: AbcMeshProvider>(&mut self, provider: &mut P, _c: &HierarchyContext) {
        if self.is_subd {
            self.abc_subdiv_path = provider.create_subd(&self.args.abc_parent_path, &self.args.abc_name);
        } else {
            self.abc_poly_mesh_path = provider.create_poly_mesh(&self.args.abc_parent_path, &self.args.abc_name);
        }
    }
    pub fn alembic_object_path(&self) -> &str {
        if self.is_subd { &self.abc_subdiv_path } else { &self.abc_poly_mesh_path }
    }
    pub fn abc_prop_for_custom_props<P: AbcMeshProvider>(&mut self, provider: &mut P) -> Option<String> {
        let path = self.alembic_object_path().to_string();
        provider.custom_props_compound(&path)
    }
    pub fn is_supported(&self, has_geometry: bool) -> bool { has_geometry }
    pub fn export_as_subdivision_surface(&self, use_subdiv_schema: bool) -> bool {
        use_subdiv_schema && self.subsurf_modifier.is_some()
    }
    pub fn free_export_mesh<P: AbcMeshProvider>(&mut self, provider: &mut P, mesh: ExportMesh) {
        if mesh.needs_free { provider.free_export_mesh(mesh); }
    }
    /// Remember a face-set name once, across frames.
    pub fn note_face_set(&mut self, name: &str) -> bool {
        if self.face_set_names.iter().any(|n| n == name) { return false; }
        self.face_set_names.push(name.to_string());
        true
    }
}
/// Mesh-object writer.
#[derive(Clone, Debug)]
pub struct AbcMeshWriter {
    pub generic: AbcGenericMeshWriter,
}
impl AbcMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { generic: AbcGenericMeshWriter::new(args) }
    }
    pub fn get_export_mesh<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> Option<ExportMesh> {
        provider.evaluate_mesh(context.object_id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { freed: u32 }
    impl AbcMeshProvider for Fake {
        fn create_poly_mesh(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn create_subd(&mut self, p: &str, n: &str) -> String { format!("{p}/{n}") }
        fn custom_props_compound(&mut self, p: &str) -> Option<String> { Some(format!("{p}.userProperties")) }
        fn write_subdiv_levels(&mut self, _p: &str, _r: i32, _v: i32) {}
        fn evaluate_mesh(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
        fn free_export_mesh(&mut self, _m: ExportMesh) { self.freed += 1; }
    }
    #[test]
    fn subd_requires_modifier_and_option() {
        let args = AbcWriterConstructorArgs { abc_parent_path: "/root".into(), abc_name: "Cube".into(), ..Default::default() };
        let mut w = AbcGenericMeshWriter::new(args);
        assert!(!w.export_as_subdivision_surface(true));
        w.subsurf_modifier = Some(3);
        assert!(w.export_as_subdivision_surface(true));
        assert!(!w.export_as_subdivision_surface(false));
        w.is_subd = true;
        w.create_alembic_objects(&mut Fake::default(), &HierarchyContext::default());
        assert_eq!(w.alembic_object_path(), "/root/Cube");
        assert!(w.note_face_set("top"));
        assert!(!w.note_face_set("top"));
    }
}
