//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_mball.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_mball.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: metaball basis lookup and mesh evaluation behind AbcMetaballProvider trait; support/animation rules preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub export_custom_properties: bool,
    pub global_scale: f32,
    pub frame_start: f64,
    pub frame_end: f64,
    pub time_sampling_index_shapes: u32,
    pub time_sampling_index_transforms: u32,
}

#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub generic_supported: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ExportMesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub needs_free: bool,
}
pub trait AbcMetaballProvider {
    fn basis_ball_id(&self, object_id: u64) -> u64;
    /// Evaluated mesh when generative modifiers are in use.
    fn evaluated_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn mesh_new_from_object(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn free_mesh(&mut self, mesh: ExportMesh);
}
#[derive(Clone, Debug)]
pub struct AbcMetaballWriter {
    pub args: AbcWriterConstructorArgs,
}
impl AbcMetaballWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self { Self { args } }
    pub fn is_basis_ball<P: AbcMetaballProvider>(&self, provider: &P, object_id: u64) -> bool {
        provider.basis_ball_id(object_id) == object_id
    }
    pub fn is_supported<P: AbcMetaballProvider>(&self, provider: &P, context: &HierarchyContext) -> bool {
        self.is_basis_ball(provider, context.object_id) && context.generic_supported
    }
    /// Another ball in the group may move even if this one does not.
    pub fn check_is_animated(&self, _context: &HierarchyContext) -> bool { true }
    /// Metaballs export as subdivision surfaces if options allow.
    pub fn export_as_subdivision_surface(&self) -> bool { true }
    pub fn get_export_mesh<P: AbcMetaballProvider>(&mut self, provider: &mut P, object_id: u64) -> Option<ExportMesh> {
        if let Some(mut mesh) = provider.evaluated_mesh(object_id) {
            mesh.needs_free = false;
            return Some(mesh);
        }
        provider.mesh_new_from_object(object_id).map(|mut mesh| {
            mesh.needs_free = true;
            mesh
        })
    }
    pub fn free_export_mesh<P: AbcMetaballProvider>(&mut self, provider: &mut P, mesh: ExportMesh) {
        provider.free_mesh(mesh);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { has_evaluated: bool, freed: u32 }
    impl AbcMetaballProvider for Fake {
        fn basis_ball_id(&self, _id: u64) -> u64 { 1 }
        fn evaluated_mesh(&mut self, _id: u64) -> Option<ExportMesh> {
            if self.has_evaluated { Some(ExportMesh::default()) } else { None }
        }
        fn mesh_new_from_object(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
        fn free_mesh(&mut self, _m: ExportMesh) { self.freed += 1; }
    }
    #[test]
    fn basis_and_mesh_ownership() {
        let mut w = AbcMetaballWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let basis = HierarchyContext { object_id: 1, generic_supported: true };
        assert!(w.is_supported(&provider, &basis));
        let member = HierarchyContext { object_id: 2, generic_supported: true };
        assert!(!w.is_supported(&provider, &member));
        assert!(w.check_is_animated(&member));
        assert!(w.export_as_subdivision_surface());
        let mesh = w.get_export_mesh(&mut provider, 1).unwrap();
        assert!(mesh.needs_free);
        provider.has_evaluated = true;
        let mesh = w.get_export_mesh(&mut provider, 1).unwrap();
        assert!(!mesh.needs_free);
    }
}
