//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_abstract_hierarchy_iterator.h`.
//! Export hierarchy iteration for whole-hierarchy formats (USD,
//! Alembic). Self-contained stand-in records; no copied upstream code.
//!
//! The iterator distinguishes the Blender object hierarchy (an object
//! can have both a duplicator and a parent) from the export hierarchy
//! (exactly one export-parent per object). It decides nothing about
//! *what* to export; selection is left to concrete subclasses.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_abstract_hierarchy_iterator.h";
pub const ORIGINAL_LINES: u32 = 404;
pub const STATUS: &str = "written-partial: depsgraph/object/particle types replaced by stand-in ids and records; subclassing expressed as traits";

use std::collections::{HashMap, HashSet};

pub const MAX_DUPLI_RECUR: usize = 8;
pub type ObjectId = u64;
pub type IdId = u64;
/// Column-major 4x4 matrix stand-in.
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersistentId(pub [i32; MAX_DUPLI_RECUR]);
impl Default for PersistentId {
    fn default() -> Self { Self([i32::MAX; MAX_DUPLI_RECUR]) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }

/// Everything needed to export a single object, created by the iterator.
#[derive(Clone, Debug)]
pub struct HierarchyContext {
    // Determined during hierarchy iteration.
    pub object: Option<ObjectId>,
    pub export_parent: Option<ObjectId>,
    pub duplicator: Option<ObjectId>,
    pub persistent_id: PersistentId,
    pub matrix_world: Mat4,
    pub export_name: String,
    /// Exported only as transform, and only if an ancestor of a
    /// non-weak object; all-weak subtrees are excluded entirely.
    pub weak_export: bool,
    /// Check parents for animation when deciding if animated (parent
    /// not part of the export).
    pub animation_check_include_parent: bool,
    /// This context targets object data rather than the object.
    pub is_object_data_context: bool,
    /// Within a data context, the object parents other objects.
    pub is_parent: bool,
    /// Duplisource object: an instance prototype.
    pub is_duplisource: bool,
    /// Valid point instance of other objects (has a reference path).
    pub is_point_instance: bool,
    /// Valid prototype of a point instancer.
    pub is_point_proto: bool,
    /// Descendant of a point-instance context.
    pub has_point_instance_ancestor: bool,
    // Determined during writer creation.
    pub parent_matrix_inv_world: Mat4,
    /// Hierarchical path, e.g. "/grandparent/parent/object_name".
    pub export_path: String,
    /// Only set for particle/hair writers.
    pub particle_system: Option<u64>,
    /// Path of the duplicated original, when stored as a reference.
    pub original_export_path: String,
    /// Export path of the higher-up exported data (parent transform,
    /// or the object's transform for object data).
    pub higher_up_export_path: String,
}
impl Default for HierarchyContext {
    fn default() -> Self {
        Self {
            object: None, export_parent: None, duplicator: None,
            persistent_id: PersistentId::default(), matrix_world: MAT4_IDENTITY,
            export_name: String::new(), weak_export: false,
            animation_check_include_parent: false, is_object_data_context: false,
            is_parent: false, is_duplisource: false, is_point_instance: false,
            is_point_proto: false, has_point_instance_ancestor: false,
            parent_matrix_inv_world: MAT4_IDENTITY, export_path: String::new(),
            particle_system: None, original_export_path: String::new(),
            higher_up_export_path: String::new(),
        }
    }
}
impl HierarchyContext {
    /// The root of the export hierarchy is represented by no context.
    pub fn root() -> Option<&'static HierarchyContext> { None }
    pub fn is_instance(&self) -> bool { !self.original_export_path.is_empty() }
    pub fn mark_as_instance_of(&mut self, reference_export_path: &str) {
        self.original_export_path = reference_export_path.to_string();
    }
    pub fn mark_as_not_instanced(&mut self) { self.original_export_path.clear(); }
    pub fn is_prototype(&self) -> bool {
        self.is_duplisource || (self.duplicator.is_some() && !self.is_instance())
    }
}

/// Abstract writer for objects; concrete subclasses write USD,
/// Alembic, etc. Created on the first frame an object exists;
/// `write` is called on every frame it should be exported.
pub trait AbstractHierarchyWriter {
    fn write(&mut self, context: &mut HierarchyContext);
    /// Whether the data written changes over time. Assumes an object
    /// data writer; transform writers implement their own logic.
    fn check_is_animated(&self, _context: &HierarchyContext) -> bool { false }
}

/// Which subset of writers actually gets to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSubset { pub transforms: bool, pub shapes: bool }
impl Default for ExportSubset {
    fn default() -> Self { Self { transforms: true, shapes: true } }
}

/// A writer plus whether it was newly created, from `ensure_writer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnsuredWriter {
    pub writer_index: Option<usize>,
    pub newly_created: bool,
}
impl EnsuredWriter {
    pub fn empty() -> Self { Self { writer_index: None, newly_created: false } }
    pub fn existing(index: usize) -> Self { Self { writer_index: Some(index), newly_created: false } }
    pub fn newly_created(index: usize) -> Self { Self { writer_index: Some(index), newly_created: true } }
    pub fn is_newly_created(&self) -> bool { self.newly_created }
    pub fn is_some(&self) -> bool { self.writer_index.is_some() }
}

/// Unique identifier for a (potentially duplicated) object; key in
/// the export graph.
#[derive(Clone, Copy, Debug)]
pub struct ObjectIdentifier {
    pub object: Option<ObjectId>,
    pub duplicated_by: Option<ObjectId>,
    pub persistent_id: PersistentId,
}
impl ObjectIdentifier {
    pub fn for_graph_root() -> Self {
        Self { object: None, duplicated_by: None, persistent_id: PersistentId::default() }
    }
    pub fn for_real_object(object: Option<ObjectId>) -> Self {
        Self { object, duplicated_by: None, persistent_id: PersistentId::default() }
    }
    pub fn for_hierarchy_context(context: Option<&HierarchyContext>) -> Self {
        match context {
            None => Self::for_graph_root(),
            Some(ctx) => match ctx.duplicator {
                Some(dup) => Self {
                    object: ctx.object, duplicated_by: Some(dup),
                    persistent_id: ctx.persistent_id,
                },
                None => Self::for_real_object(ctx.object),
            },
        }
    }
    pub fn is_root(&self) -> bool { self.object.is_none() }
}
impl PartialEq for ObjectIdentifier {
    fn eq(&self, other: &Self) -> bool {
        self.object == other.object
            && self.duplicated_by == other.duplicated_by
            && (self.duplicated_by.is_none() || self.persistent_id == other.persistent_id)
    }
}
impl Eq for ObjectIdentifier {}
impl std::hash::Hash for ObjectIdentifier {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.object.hash(state);
        self.duplicated_by.hash(state);
        if self.duplicated_by.is_some() { self.persistent_id.hash(state); }
    }
}

pub type WriterMap = HashMap<String, usize>;
pub type ExportChildren = Vec<usize>;
pub type ExportGraph = HashMap<ObjectIdentifier, ExportChildren>;
pub type ExportPathMap = HashMap<IdId, String>;
pub type ExportUsedNameMap = HashMap<String, HashSet<String>>;
pub type DupliSources = HashSet<IdId>;

/// Concrete-format hooks. Returning None from a create_* function
/// skips that writer (for data/hair/particle it does not prevent
/// the transform). Writers must not keep the context.
pub trait HierarchyWriterFactory {
    fn create_transform_writer(&mut self, context: &HierarchyContext)
        -> Option<Box<dyn AbstractHierarchyWriter>>;
    fn create_data_writer(&mut self, context: &HierarchyContext)
        -> Option<Box<dyn AbstractHierarchyWriter>>;
    fn create_hair_writer(&mut self, context: &HierarchyContext)
        -> Option<Box<dyn AbstractHierarchyWriter>>;
    fn create_particle_writer(&mut self, context: &HierarchyContext)
        -> Option<Box<dyn AbstractHierarchyWriter>>;
    /// Weak export: transform-only, pruned unless a descendant exports;
    /// its duplis are skipped too.
    fn mark_as_weak_export(&mut self, _object: ObjectId) -> bool { false }
    fn should_visit_dupli_object(&mut self, _object: ObjectId, _duplicator: ObjectId) -> bool { true }
    /// Make a name valid for the format; base implementation is a no-op.
    fn make_valid_name(&mut self, name: &str) -> String { name.to_string() }
    fn include_data_writers(&mut self, _context: &HierarchyContext) -> bool { true }
    fn include_child_writers(&mut self, _context: &HierarchyContext) -> bool { true }
    /// Join export path parts; '/' suits both Alembic and USD.
    fn path_concatenate(&mut self, parent: &str, child: &str) -> String {
        format!("{parent}/{child}")
    }
}
