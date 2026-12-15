//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_hierarchy_iterator.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_hierarchy_iterator.h";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: Alembic OObject and depsgraph behind AbcHierarchyProvider trait; iterator declaration and writer-kind dispatch preserved";

#[derive(Clone, Debug, Default)]
pub struct AlembicExportParams {
    pub selected_only: bool,
    pub uvs: bool,
    pub normals: bool,
    pub vcolors: bool,
    pub apply_subdiv: bool,
    pub curves_as_mesh: bool,
    pub flatten_hierarchy: bool,
    pub face_sets: bool,
    pub use_subdiv_schema: bool,
    pub triangulate: bool,
    pub export_hair: bool,
    pub export_particles: bool,
    pub export_custom_properties: bool,
    pub use_instancing: bool,
    pub global_scale: f32,
    pub collection: String,
}

/// Arguments handed to every Alembic writer constructor.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh,
    Curve,
    Surface,
    Metaball,
    Font,
    Camera,
    Light,
    Empty,
    Armature,
    Lattice,
    PointCloud,
    Volume,
    GreasePencil,
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub object_name: String,
    pub object_type: ObjectType,
    pub export_path: String,
    pub parent_export_path: String,
    pub is_dupli: bool,
    pub dupli_parent_id: u64,
    pub persistent_id: Vec<i32>,
    pub is_instance: bool,
    pub weak_export: bool,
}
impl Default for ObjectType {
    fn default() -> Self {
        ObjectType::Empty
    }
}

/// Identity used to deduplicate writers in the export graph.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectIdentifier {
    pub object_id: u64,
    pub persistent_id: Vec<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterKind {
    Transform,
    Mesh,
    Curves,
    Nurbs,
    Camera,
    Points,
    Hair,
    Instance,
    Metaball,
}

/// External surface: Alembic object lookup and archive bounding box.
pub trait AbcHierarchyProvider {
    fn alembic_object_exists(&self, export_path: &str) -> bool;
    fn update_archive_bounding_box(&mut self, min: [f64; 3], max: [f64; 3]);
}

/// Walks the scene hierarchy creating Alembic writers.
#[derive(Clone, Debug)]
pub struct AbcHierarchyIterator {
    pub bmain: u64,
    pub depsgraph: u64,
    pub abc_archive: u64,
    pub params: AlembicExportParams,
}
impl AbcHierarchyIterator {
    pub fn new(bmain: u64, depsgraph: u64, abc_archive: u64, params: AlembicExportParams) -> Self {
        Self { bmain, depsgraph, abc_archive, params }
    }
    /// Alembic names may not contain `/` or spaces are kept but path
    /// separators and empty names are sanitized (see .cc for exact rules).
    pub fn make_valid_name(&self, name: &str) -> String {
        let cleaned: String = name.chars().map(|c| if c == '/' { '_' } else { c }).collect();
        if cleaned.is_empty() {
            "_".to_string()
        } else {
            cleaned
        }
    }
    pub fn get_alembic_object<P: AbcHierarchyProvider>(&self, provider: &P, export_path: &str) -> Option<String> {
        if provider.alembic_object_exists(export_path) {
            Some(export_path.to_string())
        } else {
            None
        }
    }
    pub fn mark_as_weak_export(&self, context: &HierarchyContext) -> bool {
        context.weak_export
    }
    pub fn determine_graph_index_object(&self, context: &HierarchyContext) -> ObjectIdentifier {
        ObjectIdentifier { object_id: context.object_id, persistent_id: Vec::new() }
    }
    pub fn determine_graph_index_dupli(&self, context: &HierarchyContext) -> ObjectIdentifier {
        ObjectIdentifier {
            object_id: context.dupli_parent_id,
            persistent_id: context.persistent_id.clone(),
        }
    }
    pub fn writer_constructor_args(&self, context: &HierarchyContext) -> AbcWriterConstructorArgs {
        AbcWriterConstructorArgs {
            depsgraph: self.depsgraph,
            abc_archive: self.abc_archive,
            abc_parent_path: context.parent_export_path.clone(),
            abc_name: self.make_valid_name(&context.object_name),
            abc_path: context.export_path.clone(),
            hierarchy_iterator: 0,
            export_custom_properties: self.params.export_custom_properties,
            global_scale: self.params.global_scale,
        }
    }
    /// Data-writer kind for an object type; `None` exports as Empty only.
    pub fn create_data_writer_kind(&self, context: &HierarchyContext) -> Option<WriterKind> {
        if context.is_instance && self.params.use_instancing {
            return Some(WriterKind::Instance);
        }
        match context.object_type {
            ObjectType::Mesh => Some(WriterKind::Mesh),
            ObjectType::Curve => {
                if self.params.curves_as_mesh {
                    Some(WriterKind::Mesh)
                } else {
                    Some(WriterKind::Curves)
                }
            }
            ObjectType::Surface => {
                if self.params.curves_as_mesh {
                    Some(WriterKind::Mesh)
                } else {
                    Some(WriterKind::Nurbs)
                }
            }
            ObjectType::Metaball => Some(WriterKind::Metaball),
            ObjectType::Camera => Some(WriterKind::Camera),
            ObjectType::PointCloud => Some(WriterKind::Points),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_name_and_dispatch() {
        let iterator = AbcHierarchyIterator::new(0, 0, 0, AlembicExportParams::default());
        assert_eq!(iterator.make_valid_name("a/b"), "a_b");
        assert_eq!(iterator.make_valid_name(""), "_");
        let mesh = HierarchyContext { object_type: ObjectType::Mesh, ..Default::default() };
        assert_eq!(iterator.create_data_writer_kind(&mesh), Some(WriterKind::Mesh));
        let empty = HierarchyContext::default();
        assert_eq!(iterator.create_data_writer_kind(&empty), None);
    }
    #[test]
    fn graph_index_dupli_uses_persistent_id() {
        let iterator = AbcHierarchyIterator::new(0, 0, 0, AlembicExportParams::default());
        let context = HierarchyContext {
            dupli_parent_id: 7,
            persistent_id: vec![1, 2],
            ..Default::default()
        };
        let id = iterator.determine_graph_index_dupli(&context);
        assert_eq!(id.object_id, 7);
        assert_eq!(id.persistent_id, vec![1, 2]);
    }
}
