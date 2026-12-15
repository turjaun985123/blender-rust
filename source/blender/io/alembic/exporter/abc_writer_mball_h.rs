//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_mball.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_mball.h";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: metaball tessellation/mesh evaluation behind AbcMetaballProvider trait; writer declaration preserved";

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
    pub is_metaball: bool,
    /// True when this object is the basis ball of its family; only the
    /// basis ball produces a mesh.
    pub is_basis_ball: bool,
    pub is_animated: bool,
}

/// Stand-in evaluated mesh handle.
#[derive(Clone, Debug, Default)]
pub struct ExportMesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<Vec<u32>>,
    pub needs_free: bool,
}

/// External surface: evaluating a metaball family into a mesh.
pub trait AbcMetaballProvider {
    fn evaluate_metaball_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn free_export_mesh(&mut self, mesh: ExportMesh);
}

/// Metaball writer: a generic mesh writer fed by tessellated metaballs.
#[derive(Clone, Debug)]
pub struct AbcMetaballWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_mesh_path: String,
    pub frame_has_been_written: bool,
    pub is_animated: bool,
    pub timesample_index: u32,
}
impl AbcMetaballWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self {
            args,
            abc_mesh_path: String::new(),
            frame_has_been_written: false,
            is_animated: false,
            timesample_index: 0,
        }
    }
    pub fn get_export_mesh<P: AbcMetaballProvider>(
        &mut self,
        provider: &mut P,
        context: &HierarchyContext,
    ) -> Option<ExportMesh> {
        if !self.is_basis_ball(context) {
            return None;
        }
        provider.evaluate_metaball_mesh(context.object_id)
    }
    pub fn free_export_mesh<P: AbcMetaballProvider>(&mut self, provider: &mut P, mesh: ExportMesh) {
        if mesh.needs_free {
            provider.free_export_mesh(mesh);
        }
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        context.is_metaball && context.is_basis_ball
    }
    pub fn check_is_animated(&self, context: &HierarchyContext) -> bool {
        context.is_animated
    }
    /// Metaballs export as subdivision surfaces if options allow.
    pub fn export_as_subdivision_surface(&self, _context: &HierarchyContext) -> bool {
        true
    }
    fn is_basis_ball(&self, context: &HierarchyContext) -> bool {
        context.is_basis_ball
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeProvider {
        freed: u32,
    }
    impl AbcMetaballProvider for FakeProvider {
        fn evaluate_metaball_mesh(&mut self, _id: u64) -> Option<ExportMesh> {
            Some(ExportMesh { positions: vec![[0.0; 3]], faces: vec![], needs_free: true })
        }
        fn free_export_mesh(&mut self, _mesh: ExportMesh) {
            self.freed += 1;
        }
    }
    #[test]
    fn only_basis_ball_exports() {
        let mut writer = AbcMetaballWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = FakeProvider::default();
        let member = HierarchyContext { is_metaball: true, is_basis_ball: false, ..Default::default() };
        assert!(!writer.is_supported(&member));
        assert!(writer.get_export_mesh(&mut provider, &member).is_none());
        let basis = HierarchyContext { is_metaball: true, is_basis_ball: true, ..Default::default() };
        assert!(writer.is_supported(&basis));
        let mesh = writer.get_export_mesh(&mut provider, &basis).unwrap();
        writer.free_export_mesh(&mut provider, mesh);
        assert_eq!(provider.freed, 1);
        assert!(writer.export_as_subdivision_surface(&basis));
    }
}
