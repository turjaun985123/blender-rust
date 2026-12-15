//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_hierarchy_iterator.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_hierarchy_iterator.cc";
pub const ORIGINAL_LINES: u32 = 270;
pub const STATUS: &str = "written-partial: Alembic OObject lookup and writer construction behind AbcHierarchyProvider trait; dispatch, weak-export and bbox recursion preserved";

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct AlembicExportParams {
    pub selected_only: bool,
    pub flatten_hierarchy: bool,
    pub curves_as_mesh: bool,
    pub export_hair: bool,
    pub export_particles: bool,
    pub use_instancing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh, Camera, CurvesLegacy, Curves, Surface, Metaball, PointCloud,
    Empty, Lamp, Font, Speaker, LightProbe, Lattice, Armature,
    GreasePencilLegacy, Volume, GreasePencil, TypeMax,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterKind {
    Transform, Mesh, Camera, Curves, CurveMesh, Nurbs, Metaball,
    PointCloud, Instance, Hair, Points,
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_type: Option<ObjectType>,
    pub export_name: String,
    pub export_path: String,
    pub higher_up_export_path: String,
    pub is_instance: bool,
    pub selected: bool,
    pub supported: bool,
    pub children: Vec<HierarchyContext>,
}
#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub depsgraph: u64,
    pub abc_archive: u64,
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
}
#[derive(Clone, Copy, Debug)]
pub struct Box3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub empty: bool,
}
impl Default for Box3d {
    fn default() -> Self { Self { min: [0.0; 3], max: [0.0; 3], empty: true } }
}
impl Box3d {
    pub fn extend_by(&mut self, other: &Box3d) {
        if other.empty { return; }
        if self.empty {
            *self = *other;
            return;
        }
        for i in 0..3 {
            self.min[i] = self.min[i].min(other.min[i]);
            self.max[i] = self.max[i].max(other.max[i]);
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectIdentifier {
    pub graph_root: bool,
    pub object_id: u64,
    pub persistent_id: Vec<i32>,
}
impl ObjectIdentifier {
    pub fn for_graph_root() -> Self {
        Self { graph_root: true, object_id: 0, persistent_id: Vec::new() }
    }
}
pub trait AbcHierarchyProvider {
    fn iterate_and_write_base(&mut self);
    fn writer_bounding_box(&self, export_path: &str) -> Option<Box3d>;
    fn update_archive_bounding_box(&mut self, bounds: &Box3d);
    fn create_writer(&mut self, kind: WriterKind, args: &AbcWriterConstructorArgs) -> bool;
    fn get_valid_abc_name(&self, name: &str) -> String;
}
#[derive(Clone, Debug)]
pub struct AbcHierarchyIterator {
    pub bmain: u64,
    pub depsgraph: u64,
    pub abc_archive: u64,
    pub params: AlembicExportParams,
    /// Export path -> Alembic object path for created writers.
    pub writers: BTreeMap<String, String>,
}
impl AbcHierarchyIterator {
    pub fn new(bmain: u64, depsgraph: u64, abc_archive: u64, params: AlembicExportParams) -> Self {
        Self { bmain, depsgraph, abc_archive, params, writers: BTreeMap::new() }
    }
    pub fn iterate_and_write<P: AbcHierarchyProvider>(&mut self, provider: &mut P, root: &HierarchyContext) {
        provider.iterate_and_write_base();
        self.update_archive_bounding_box(provider, root);
    }
    pub fn update_archive_bounding_box<P: AbcHierarchyProvider>(&mut self, provider: &mut P, root: &HierarchyContext) {
        let mut bounds = Box3d::default();
        self.update_bounding_box_recursive(provider, &mut bounds, Some(root));
        provider.update_archive_bounding_box(&bounds);
    }
    fn update_bounding_box_recursive<P: AbcHierarchyProvider>(
        &self,
        provider: &P,
        bounds: &mut Box3d,
        context: Option<&HierarchyContext>,
    ) {
        let Some(context) = context else { return };
        if let Some(writer_bounds) = provider.writer_bounding_box(&context.export_path) {
            bounds.extend_by(&writer_bounds);
        }
        for child in &context.children {
            self.update_bounding_box_recursive(provider, bounds, Some(child));
        }
    }
    pub fn mark_as_weak_export(&self, selected: bool) -> bool {
        self.params.selected_only && !selected
    }
    pub fn make_valid_name<P: AbcHierarchyProvider>(&self, provider: &P, name: &str) -> String {
        provider.get_valid_abc_name(name)
    }
    pub fn determine_graph_index_object(&self, object_id: u64) -> ObjectIdentifier {
        if self.params.flatten_hierarchy {
            return ObjectIdentifier::for_graph_root();
        }
        ObjectIdentifier { graph_root: false, object_id, persistent_id: Vec::new() }
    }
    pub fn determine_graph_index_dupli(&self, parent_id: u64, persistent_id: Vec<i32>) -> ObjectIdentifier {
        if self.params.flatten_hierarchy {
            return ObjectIdentifier::for_graph_root();
        }
        ObjectIdentifier { graph_root: false, object_id: parent_id, persistent_id }
    }
    pub fn get_alembic_object(&self, export_path: &str) -> Option<String> {
        if export_path.is_empty() {
            return None;
        }
        self.writers.get(export_path).cloned()
    }
    /// Invalid parent translates to the archive top object (empty path).
    pub fn get_alembic_parent(&self, context: &HierarchyContext) -> String {
        self.get_alembic_object(&context.higher_up_export_path).unwrap_or_default()
    }
    pub fn writer_constructor_args(&self, context: &HierarchyContext) -> AbcWriterConstructorArgs {
        AbcWriterConstructorArgs {
            depsgraph: self.depsgraph,
            abc_archive: self.abc_archive,
            abc_parent_path: self.get_alembic_parent(context),
            abc_name: context.export_name.clone(),
            abc_path: context.export_path.clone(),
        }
    }
    pub fn create_transform_writer<P: AbcHierarchyProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> bool {
        let args = self.writer_constructor_args(context);
        let created = provider.create_writer(WriterKind::Transform, &args);
        if created {
            self.writers.insert(context.export_path.clone(), context.export_path.clone());
        }
        created
    }
    pub fn create_data_writer_kind(&self, context: &HierarchyContext) -> Option<WriterKind> {
        if self.params.use_instancing && context.is_instance {
            return Some(WriterKind::Instance);
        }
        self.create_data_writer_for_object_type(context.object_type?)
    }
    pub fn create_data_writer_for_object_type(&self, object_type: ObjectType) -> Option<WriterKind> {
        match object_type {
            ObjectType::Mesh => Some(WriterKind::Mesh),
            ObjectType::Camera => Some(WriterKind::Camera),
            ObjectType::CurvesLegacy | ObjectType::Curves => {
                if self.params.curves_as_mesh { Some(WriterKind::CurveMesh) } else { Some(WriterKind::Curves) }
            }
            ObjectType::Surface => {
                if self.params.curves_as_mesh { Some(WriterKind::CurveMesh) } else { Some(WriterKind::Nurbs) }
            }
            ObjectType::Metaball => Some(WriterKind::Metaball),
            ObjectType::PointCloud => Some(WriterKind::PointCloud),
            ObjectType::Empty | ObjectType::Lamp | ObjectType::Font | ObjectType::Speaker
            | ObjectType::LightProbe | ObjectType::Lattice | ObjectType::Armature
            | ObjectType::GreasePencilLegacy | ObjectType::Volume | ObjectType::GreasePencil
            | ObjectType::TypeMax => None,
        }
    }
    pub fn create_data_writer<P: AbcHierarchyProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> bool {
        let Some(kind) = self.create_data_writer_kind(context) else { return false };
        if !context.supported {
            return false;
        }
        let args = self.writer_constructor_args(context);
        provider.create_writer(kind, &args)
    }
    pub fn create_hair_writer<P: AbcHierarchyProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> bool {
        if !self.params.export_hair || !context.supported {
            return false;
        }
        let args = self.writer_constructor_args(context);
        provider.create_writer(WriterKind::Hair, &args)
    }
    pub fn create_particle_writer<P: AbcHierarchyProvider>(&mut self, provider: &mut P, context: &HierarchyContext) -> bool {
        if !self.params.export_particles || !context.supported {
            return false;
        }
        let args = self.writer_constructor_args(context);
        provider.create_writer(WriterKind::Points, &args)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { created: Vec<WriterKind>, archive_bounds: Option<Box3d> }
    impl AbcHierarchyProvider for Fake {
        fn iterate_and_write_base(&mut self) {}
        fn writer_bounding_box(&self, path: &str) -> Option<Box3d> {
            if path == "/Cube" {
                Some(Box3d { min: [-1.0; 3], max: [1.0; 3], empty: false })
            } else {
                None
            }
        }
        fn update_archive_bounding_box(&mut self, bounds: &Box3d) { self.archive_bounds = Some(*bounds); }
        fn create_writer(&mut self, kind: WriterKind, _args: &AbcWriterConstructorArgs) -> bool {
            self.created.push(kind);
            true
        }
        fn get_valid_abc_name(&self, name: &str) -> String { name.replace('/', "_") }
    }
    #[test]
    fn dispatch_and_weak_export() {
        let params = AlembicExportParams { selected_only: true, curves_as_mesh: true,
            export_hair: true, use_instancing: true, ..Default::default() };
        let mut iter = AbcHierarchyIterator::new(0, 0, 0, params);
        assert!(iter.mark_as_weak_export(false));
        assert!(!iter.mark_as_weak_export(true));
        let surf = HierarchyContext { object_type: Some(ObjectType::Surface), supported: true, ..Default::default() };
        assert_eq!(iter.create_data_writer_kind(&surf), Some(WriterKind::CurveMesh));
        let font = HierarchyContext { object_type: Some(ObjectType::Font), supported: true, ..Default::default() };
        assert_eq!(iter.create_data_writer_kind(&font), None);
        let inst = HierarchyContext { object_type: Some(ObjectType::Mesh), is_instance: true, supported: true, ..Default::default() };
        assert_eq!(iter.create_data_writer_kind(&inst), Some(WriterKind::Instance));
        let mut provider = Fake::default();
        assert!(!iter.create_particle_writer(&mut provider, &surf));
        assert!(iter.create_hair_writer(&mut provider, &surf));
        assert_eq!(provider.created, vec![WriterKind::Hair]);
    }
    #[test]
    fn flatten_and_bbox() {
        let params = AlembicExportParams { flatten_hierarchy: true, ..Default::default() };
        let mut iter = AbcHierarchyIterator::new(0, 0, 0, params);
        assert!(iter.determine_graph_index_object(5).graph_root);
        assert!(iter.determine_graph_index_dupli(5, vec![1]).graph_root);
        let root = HierarchyContext {
            export_path: String::new(),
            children: vec![HierarchyContext { export_path: "/Cube".into(), ..Default::default() }],
            ..Default::default()
        };
        let mut provider = Fake::default();
        iter.iterate_and_write(&mut provider, &root);
        assert_eq!(provider.archive_bounds.unwrap().max, [1.0; 3]);
        assert_eq!(iter.get_alembic_object(""), None);
        assert_eq!(iter.get_alembic_parent(&root), "");
    }
}
