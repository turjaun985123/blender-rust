//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/abstract_hierarchy_iterator.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/abstract_hierarchy_iterator.cc";
pub const ORIGINAL_LINES: u32 = 862;
pub const STATUS: &str = "written-partial: depsgraph iteration, duplilist generation and visibility evaluation replaced by stand-in scene records; graph construction/pruning/paths/writer logic preserved";

use std::collections::{HashMap, HashSet};

pub const MAX_DUPLI_RECUR: usize = 8;
pub type ObjectId = u64;
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub const OB_EMPTY: i32 = 0;
pub const OB_SURF: i32 = 3;
pub const OB_FONT: i32 = 4;
pub const OB_MBALL: i32 = 5;
pub const PARSKEL: i32 = 4;
pub const PARVERT1: i32 = 5;
pub const PARVERT3: i32 = 6;
pub const PARBONE: i32 = 7;
pub const PARTYPE_MASK: i32 = (1 << 4) - 1;
pub const MODIFIER_TYPE_SUBSURF: i32 = 1;
pub const RBO_TYPE_ACTIVE: i32 = 0;
pub const RBO_FLAG_USE_DEFORM: i32 = 1 << 7;
pub const PART_EMITTER: i32 = 0;
pub const PART_HAIR: i32 = 2;
// Fluid particle types 4..=12 also get particle writers.
pub fn is_particle_writer_type(t: i32) -> bool { t == PART_EMITTER || (4..=12).contains(&t) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersistentId(pub [i32; MAX_DUPLI_RECUR]);
impl Default for PersistentId {
    fn default() -> Self { Self([i32::MAX; MAX_DUPLI_RECUR]) }
}
impl PersistentId {
    pub fn instancer_pid(&self) -> Self {
        if self.0[0] == i32::MAX { return Self::default(); }
        let mut v = [i32::MAX; MAX_DUPLI_RECUR];
        v[..MAX_DUPLI_RECUR - 1].copy_from_slice(&self.0[1..]);
        Self(v)
    }
    pub fn is_from_same_instancer_as(&self, other: &Self) -> bool {
        if self.0[0] == i32::MAX || other.0[0] == i32::MAX { return false; }
        for i in 1..MAX_DUPLI_RECUR {
            if self.0[i] != other.0[i] { return false; }
            if self.0[i] == i32::MAX { break; }
        }
        true
    }
    pub fn as_object_name_suffix(&self) -> String {
        let mut end = 0;
        while end < MAX_DUPLI_RECUR && self.0[end] < i32::MAX { end += 1; }
        (0..end).rev().map(|i| self.0[i].to_string()).collect::<Vec<_>>().join("-")
    }
}

#[derive(Clone, Debug, Default)]
pub struct ParticleSystemRecord {
    pub id: u64,
    pub name: String,
    pub particle_type: i32,
    pub enabled: bool,
}
#[derive(Clone, Debug)]
pub struct DupliRecord {
    pub object: ObjectId,
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
    pub matrix: Mat4,
    /// Depsgraph-iterator visibility for the evaluation mode.
    pub visible: bool,
}
/// Stand-in evaluated object.
#[derive(Clone, Debug)]
pub struct ObjectRecord {
    pub id: ObjectId,
    /// ID name including its two-character type prefix, e.g. "OBCube".
    pub id_name: String,
    pub data: Option<(u64, String)>,
    pub parent: Option<ObjectId>,
    pub object_type: i32,
    pub partype: i32,
    pub matrix_world: Mat4,
    pub visible_self: bool,
    pub data_animated: bool,
    pub has_shape_key: bool,
    pub modifier_types: Vec<i32>,
    pub rigidbody: Option<(i32, i32)>,
    pub instance_collection: bool,
    pub geometry_has_instances: bool,
    pub particle_systems: Vec<ParticleSystemRecord>,
    pub duplis: Vec<DupliRecord>,
}
impl ObjectRecord {
    pub fn new(id: ObjectId, id_name: &str) -> Self {
        Self {
            id, id_name: id_name.to_string(), data: None, parent: None,
            object_type: 1, partype: 0, matrix_world: MAT4_IDENTITY,
            visible_self: true, data_animated: false, has_shape_key: false,
            modifier_types: Vec::new(), rigidbody: None, instance_collection: false,
            geometry_has_instances: false, particle_systems: Vec::new(), duplis: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct HierarchyContext {
    pub object: Option<ObjectId>,
    pub export_parent: Option<ObjectId>,
    pub duplicator: Option<ObjectId>,
    pub persistent_id: PersistentId,
    pub matrix_world: Mat4,
    pub export_name: String,
    pub weak_export: bool,
    pub animation_check_include_parent: bool,
    pub is_object_data_context: bool,
    pub is_parent: bool,
    pub is_duplisource: bool,
    pub is_point_instance: bool,
    pub is_point_proto: bool,
    pub has_point_instance_ancestor: bool,
    pub parent_matrix_inv_world: Mat4,
    pub export_path: String,
    pub particle_system: Option<u64>,
    pub original_export_path: String,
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
    pub fn root() -> Option<&'static HierarchyContext> { None }
    pub fn is_instance(&self) -> bool { !self.original_export_path.is_empty() }
    pub fn mark_as_instance_of(&mut self, path: &str) {
        self.original_export_path = path.to_string();
    }
    pub fn mark_as_not_instanced(&mut self) { self.original_export_path.clear(); }
    pub fn is_prototype(&self) -> bool {
        self.is_duplisource || (self.duplicator.is_some() && !self.is_instance())
    }
    /// Duplis inherit the duplicator's base flags for the visibility
    /// check upstream; here the duplicator's visibility stands in.
    pub fn is_object_visible(&self, objects: &HashMap<ObjectId, ObjectRecord>) -> bool {
        let Some(object) = self.object.and_then(|id| objects.get(&id)) else { return false };
        match self.duplicator.and_then(|id| objects.get(&id)) {
            Some(duplicator) => duplicator.visible_self,
            None => object.visible_self,
        }
    }
    pub fn is_point_instancer(&self, objects: &HashMap<ObjectId, ObjectRecord>) -> bool {
        let Some(object) = self.object.and_then(|id| objects.get(&id)) else { return false };
        // Collection instancers are handled as scene instancing.
        if object.object_type == OB_EMPTY && object.instance_collection { return false; }
        object.geometry_has_instances
    }
}

pub trait AbstractHierarchyWriter {
    fn write(&mut self, context: &mut HierarchyContext);
}
/// Animation checks from the writer base class.
pub fn check_has_physics(object: &ObjectRecord) -> bool {
    matches!(object.rigidbody, Some((t, _)) if t == RBO_TYPE_ACTIVE)
}
pub fn check_has_deforming_physics(object: &ObjectRecord) -> bool {
    matches!(object.rigidbody, Some((t, f)) if t == RBO_TYPE_ACTIVE && f & RBO_FLAG_USE_DEFORM != 0)
}
pub fn check_is_animated(object: &ObjectRecord) -> bool {
    if object.data_animated || object.has_shape_key { return true; }
    if check_has_deforming_physics(object) { return true; }
    // Any non-subdiv modifier counts (depsgraph time check is a TODO upstream).
    object.modifier_types.iter().any(|&t| t != MODIFIER_TYPE_SUBSURF)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSubset { pub transforms: bool, pub shapes: bool }
impl Default for ExportSubset {
    fn default() -> Self { Self { transforms: true, shapes: true } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnsuredWriter { pub writer_index: Option<usize>, pub newly_created: bool }
impl EnsuredWriter {
    pub fn empty() -> Self { Self { writer_index: None, newly_created: false } }
    pub fn existing(i: usize) -> Self { Self { writer_index: Some(i), newly_created: false } }
    pub fn newly_created(i: usize) -> Self { Self { writer_index: Some(i), newly_created: true } }
    pub fn is_newly_created(&self) -> bool { self.newly_created }
    pub fn is_some(&self) -> bool { self.writer_index.is_some() }
}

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
    pub fn for_duplicated_object(dupli: &DupliRecord, duplicated_by: ObjectId) -> Self {
        Self {
            object: Some(dupli.object), duplicated_by: Some(duplicated_by),
            persistent_id: PersistentId(dupli.persistent_id),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterKind { Transform, Data, Hair, Particle }

pub trait HierarchyWriterFactory {
    fn create_writer(&mut self, kind: WriterKind, context: &HierarchyContext)
        -> Option<Box<dyn AbstractHierarchyWriter>>;
    fn mark_as_weak_export(&mut self, _object: &ObjectRecord) -> bool { false }
    fn should_visit_dupli_object(&mut self, _dupli: &DupliRecord, _duplicator: ObjectId) -> bool { true }
    fn make_valid_name(&mut self, name: &str) -> String { name.to_string() }
    fn include_data_writers(&mut self, _context: &HierarchyContext) -> bool { true }
    fn include_child_writers(&mut self, _context: &HierarchyContext) -> bool { true }
    fn path_concatenate(&mut self, parent: &str, child: &str) -> String {
        format!("{parent}/{child}")
    }
}

fn mat4_invert(m: &Mat4) -> Mat4 {
    // Gauss-Jordan on the column-major matrix, viewed as rows.
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col][row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs() < 1e-12 { return MAT4_IDENTITY; }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in &mut a[col] { *v /= div; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 { let sub = factor * a[col][k]; a[row][k] -= sub; }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col]; }
    }
    out
}

pub struct AbstractHierarchyIterator<F: HierarchyWriterFactory> {
    pub factory: F,
    pub objects: HashMap<ObjectId, ObjectRecord>,
    pub object_order: Vec<ObjectId>,
    contexts: Vec<HierarchyContext>,
    graph: HashMap<ObjectIdentifier, Vec<usize>>,
    writers: Vec<Option<Box<dyn AbstractHierarchyWriter>>>,
    writer_map: HashMap<String, usize>,
    export_subset: ExportSubset,
    duplisources: HashSet<u64>,
    duplisource_export_path: HashMap<u64, String>,
    used_names: HashMap<String, HashSet<String>>,
}
impl<F: HierarchyWriterFactory> AbstractHierarchyIterator<F> {
    pub fn new(factory: F, objects: Vec<ObjectRecord>) -> Self {
        let object_order = objects.iter().map(|o| o.id).collect();
        Self {
            factory,
            objects: objects.into_iter().map(|o| (o.id, o)).collect(),
            object_order,
            contexts: Vec::new(), graph: HashMap::new(), writers: Vec::new(),
            writer_map: HashMap::new(), export_subset: ExportSubset::default(),
            duplisources: HashSet::new(), duplisource_export_path: HashMap::new(),
            used_names: HashMap::new(),
        }
    }
    pub fn set_export_subset(&mut self, subset: ExportSubset) { self.export_subset = subset; }
    /// Release all writers; call after all frames are exported.
    /// (Upstream asserts this happened before destruction.)
    pub fn release_writers(&mut self) {
        self.writers.clear();
        self.writer_map.clear();
    }
    pub fn writers_len(&self) -> usize { self.writer_map.len() }

    /// Main entry point, called for every exported (sub)frame.
    pub fn iterate_and_write(&mut self) {
        self.export_graph_construct();
        self.connect_loose_objects();
        self.export_graph_prune();
        self.determine_export_paths(None);
        self.determine_duplication_references(None);
        self.make_writers(None);
        self.export_graph_clear();
    }

    fn make_unique_name(&mut self, original: &str, used: &mut HashSet<String>) -> String {
        if original.is_empty() { return String::new(); }
        let base = self.factory.make_valid_name(original);
        let mut name = base.clone();
        let mut counter = 1;
        while used.contains(&name) {
            name = format!("{base}_{counter:03}");
            counter += 1;
        }
        used.insert(name.clone());
        name
    }
    fn get_id_name(&mut self, id_name: Option<&str>) -> String {
        match id_name {
            None => String::new(),
            Some(name) => {
                let stripped = if name.len() > 2 { &name[2..] } else { "" };
                self.factory.make_valid_name(stripped)
            }
        }
    }
    fn get_object_name(&mut self, object: ObjectId) -> String {
        let name = self.objects.get(&object).map(|o| o.id_name.clone());
        self.get_id_name(name.as_deref())
    }
    fn get_object_name_unique(&mut self, object: ObjectId, parent: Option<ObjectId>) -> String {
        let parent_key = parent
            .and_then(|p| self.objects.get(&p))
            .map(|o| o.id_name.clone())
            .unwrap_or_default();
        let raw = self.objects.get(&object)
            .map(|o| if o.id_name.len() > 2 { o.id_name[2..].to_string() } else { String::new() })
            .unwrap_or_default();
        let mut used = self.used_names.remove(&parent_key).unwrap_or_default();
        let name = self.make_unique_name(&raw, &mut used);
        self.used_names.insert(parent_key, used);
        name
    }
    fn get_object_data_name(&mut self, object: ObjectId) -> String {
        let name = self.objects.get(&object)
            .and_then(|o| o.data.as_ref().map(|(_, n)| n.clone()));
        self.get_id_name(name.as_deref())
    }
    fn get_object_data_path(&mut self, context: &HierarchyContext) -> String {
        debug_assert!(!context.export_path.is_empty());
        let object = context.object.expect("data path needs an object");
        debug_assert!(self.objects.get(&object).is_some_and(|o| o.data.is_some()));
        let data_name = self.get_object_data_name(object);
        self.factory.path_concatenate(&context.export_path.clone(), &data_name)
    }

    pub fn debug_print_export_graph(&self) -> String {
        let mut out = String::new();
        let mut total = 0;
        for (key, children) in &self.graph {
            let parent_name = key.object
                .and_then(|id| self.objects.get(&id))
                .map(|o| o.id_name[2.min(o.id_name.len())..].to_string())
                .unwrap_or_else(|| "-null-".to_string());
            match key.duplicated_by.and_then(|id| self.objects.get(&id)) {
                Some(dup) => out.push_str(&format!(
                    "    DU {} (as dupped by {}):\n", parent_name, &dup.id_name[2.min(dup.id_name.len())..])),
                None => out.push_str(&format!("    OB {parent_name}:\n")),
            }
            total += children.len();
            for &child in children {
                let ctx = &self.contexts[child];
                out.push_str(&format!(
                    "       - {}{}{}\n", ctx.export_name,
                    if ctx.weak_export { " (weak)" } else { "" },
                    if ctx.original_export_path.is_empty() {
                        String::new()
                    } else {
                        format!("ref {}", ctx.original_export_path)
                    }));
            }
        }
        out.push_str(&format!("    (Total graph size: {total} objects)\n"));
        out
    }

    fn export_graph_construct(&mut self) {
        // Root node, in case the top-most node is not exported.
        self.graph.insert(ObjectIdentifier::for_real_object(None), Vec::new());
        for object_id in self.object_order.clone() {
            let (weak, parent, duplis) = {
                let object = &self.objects[&object_id];
                (self.factory.mark_as_weak_export(object), object.parent, object.duplis.clone())
            };
            self.visit_object(object_id, parent, weak);
            if weak { continue; } // Weak duplicator: skip its duplis too.
            if duplis.is_empty() { continue; }
            let visited: Vec<DupliRecord> = duplis.into_iter()
                .filter(|d| self.should_visit_dupli_object(d, object_id))
                .collect();
            for dupli in &visited {
                self.visit_dupli_object(dupli, object_id, &visited);
            }
        }
    }
    fn should_visit_dupli_object(&mut self, dupli: &DupliRecord, duplicator: ObjectId) -> bool {
        // Skip duplis the depsgraph iterator would hide.
        if !dupli.visible { return false; }
        // Meta-ball/text/NURBS self-duplis merely re-expose the
        // duplicator's own mesh conversion; skip only that case.
        if dupli.object == duplicator {
            if let Some(object) = self.objects.get(&dupli.object) {
                if [OB_MBALL, OB_FONT, OB_SURF].contains(&object.object_type) {
                    return false;
                }
            }
        }
        self.factory.should_visit_dupli_object(dupli, duplicator)
    }
    fn connect_loose_objects(&mut self) {
        // Keys that never appear as a child are loose; re-attach them
        // by walking up parents, adding weak contexts, until a parent
        // already in the graph is found (root guarantees termination).
        let child_ids: HashSet<ObjectIdentifier> = self.graph.values()
            .flat_map(|children| children.iter())
            .map(|&i| ObjectIdentifier::for_hierarchy_context(Some(&self.contexts[i])))
            .collect();
        let loose: Vec<ObjectIdentifier> = self.graph.keys()
            .filter(|k| !child_ids.contains(k) && !k.is_root())
            .copied()
            .collect();
        for key in loose {
            let mut object = key.object.expect("loose objects are real");
            loop {
                let parent = self.objects.get(&object).and_then(|o| o.parent);
                let found = self.graph.contains_key(&ObjectIdentifier::for_real_object(parent));
                self.visit_object(object, parent, true);
                if found { break; }
                object = parent.expect("root is in the graph, so parent exists");
            }
        }
    }
    fn export_graph_prune(&mut self) {
        let input = self.graph.clone();
        self.remove_weak_subtrees(None, &input);
    }
    /// Returns whether the whole subtree is weak (and was removed).
    fn remove_weak_subtrees(
        &mut self,
        context: Option<usize>,
        input: &HashMap<ObjectIdentifier, Vec<usize>>,
    ) -> bool {
        let mut all_weak = context.is_some_and(|i| self.contexts[i].weak_export);
        let map_key = ObjectIdentifier::for_hierarchy_context(
            context.map(|i| &self.contexts[i]));
        if let Some(children) = input.get(&map_key).cloned() {
            for child in children {
                let child_weak = self.remove_weak_subtrees(Some(child), input);
                all_weak &= child_weak;
                if child_weak {
                    if let Some(siblings) = self.graph.get_mut(&map_key) {
                        siblings.retain(|&i| i != child);
                    }
                }
            }
        }
        if all_weak { self.graph.remove(&map_key); }
        all_weak
    }
    fn export_graph_clear(&mut self) {
        self.graph.clear();
        self.contexts.clear();
        self.used_names.clear();
    }
    fn visit_object(&mut self, object: ObjectId, export_parent: Option<ObjectId>, weak: bool) {
        let mut context = HierarchyContext {
            object: Some(object),
            export_name: self.get_object_name_unique(object, export_parent),
            export_parent,
            weak_export: weak,
            matrix_world: self.objects.get(&object).map(|o| o.matrix_world).unwrap_or(MAT4_IDENTITY),
            ..HierarchyContext::default()
        };
        let graph_index = ObjectIdentifier::for_real_object(context.export_parent);
        self.context_update_for_graph_index(&mut context, &graph_index);
        let index = self.contexts.len();
        self.contexts.push(context);
        self.graph.entry(graph_index).or_default().push(index);
        // Indicator entry: this object is part of the export.
        self.graph.entry(ObjectIdentifier::for_real_object(Some(object))).or_default();
    }
    fn visit_dupli_object(&mut self, dupli: &DupliRecord, duplicator: ObjectId, siblings: &[DupliRecord]) {
        let mut context = HierarchyContext {
            object: Some(dupli.object),
            duplicator: Some(duplicator),
            persistent_id: PersistentId(dupli.persistent_id),
            matrix_world: dupli.matrix,
            ..HierarchyContext::default()
        };
        let base_name = format!(
            "{}-{}", self.get_object_name(dupli.object),
            context.persistent_id.as_object_name_suffix());
        let valid = self.factory.make_valid_name(&base_name);
        let duplicator_key = self.objects.get(&duplicator)
            .map(|o| o.id_name.clone()).unwrap_or_default();
        let mut used = self.used_names.remove(&duplicator_key).unwrap_or_default();
        context.export_name = self.make_unique_name(&valid, &mut used);
        self.used_names.insert(duplicator_key, used);
        let graph_index = self.determine_graph_index_dupli(&context, dupli, siblings);
        self.context_update_for_graph_index(&mut context, &graph_index);
        let index = self.contexts.len();
        self.contexts.push(context);
        self.graph.entry(graph_index).or_default().push(index);
        self.duplisources.insert(dupli.object);
    }
    fn determine_graph_index_dupli(
        &self, context: &HierarchyContext, dupli: &DupliRecord, siblings: &[DupliRecord],
    ) -> ObjectIdentifier {
        match find_suitable_export_parent(dupli, siblings, &self.objects) {
            Some(parent) => ObjectIdentifier::for_duplicated_object(parent, context.duplicator.unwrap()),
            None => ObjectIdentifier::for_real_object(context.duplicator),
        }
    }
    fn context_update_for_graph_index(
        &self, context: &mut HierarchyContext, graph_index: &ObjectIdentifier,
    ) {
        context.export_parent = graph_index.object;
        if let Some(object) = context.object.and_then(|id| self.objects.get(&id)) {
            // Parent types that cannot be exported: check parent animation.
            if [PARBONE, PARVERT1, PARVERT3, PARSKEL].contains(&(object.partype & PARTYPE_MASK)) {
                context.animation_check_include_parent = true;
            }
            if context.export_parent != object.parent {
                context.animation_check_include_parent = true;
            }
        }
    }
    fn graph_children(&self, context: Option<usize>) -> Option<Vec<usize>> {
        let key = ObjectIdentifier::for_hierarchy_context(context.map(|i| &self.contexts[i]));
        self.graph.get(&key).cloned()
    }
    fn determine_export_paths(&mut self, parent: Option<usize>) {
        let parent_path = parent.map(|i| self.contexts[i].export_path.clone()).unwrap_or_default();
        let Some(children) = self.graph_children(parent) else { return };
        for child in children {
            let name = self.contexts[child].export_name.clone();
            self.contexts[child].export_path = self.factory.path_concatenate(&parent_path, &name);
            if self.contexts[child].duplicator.is_none() {
                if let Some(object_id) = self.contexts[child].object {
                    let path = self.contexts[child].export_path.clone();
                    self.duplisource_export_path.insert(object_id, path);
                    let has_data = self.objects.get(&object_id)
                        .and_then(|o| o.data.as_ref().map(|(id, _)| *id));
                    if let Some(data_id) = has_data {
                        let ctx = self.contexts[child].clone();
                        let data_path = self.get_object_data_path(&ctx);
                        self.duplisource_export_path.insert(data_id, data_path);
                    }
                }
            }
            self.determine_export_paths(Some(child));
        }
    }
    /// Returns true if a descendant was designated a prototype proxy.
    fn determine_duplication_references(&mut self, parent: Option<usize>) -> bool {
        let Some(children) = self.graph_children(parent) else { return false };
        let mut contains_proxy_prototype = false;
        for child in children {
            let object_id = self.contexts[child].object;
            if self.contexts[child].duplicator.is_some() {
                if let Some(object_id) = object_id {
                    match self.duplisource_export_path.get(&object_id).cloned() {
                        None => {
                            // Original not exported: this instance is the original.
                            self.contexts[child].mark_as_not_instanced();
                            let path = self.contexts[child].export_path.clone();
                            self.duplisource_export_path.insert(object_id, path);
                            contains_proxy_prototype = true;
                        }
                        Some(source_path) => {
                            self.contexts[child].mark_as_instance_of(&source_path);
                        }
                    }
                    let data_id = self.objects.get(&object_id)
                        .and_then(|o| o.data.as_ref().map(|(id, _)| *id));
                    if let Some(data_id) = data_id {
                        if !self.duplisource_export_path.contains_key(&data_id) {
                            let ctx = self.contexts[child].clone();
                            let data_path = self.get_object_data_path(&ctx);
                            self.contexts[child].mark_as_not_instanced();
                            let path = self.contexts[child].export_path.clone();
                            self.duplisource_export_path.insert(object_id, path);
                            self.duplisource_export_path.insert(data_id, data_path);
                        }
                    }
                }
            } else if let Some(object_id) = object_id {
                if self.duplisources.contains(&object_id) {
                    self.contexts[child].is_duplisource = true;
                }
            }
            if self.determine_duplication_references(Some(child)) {
                if self.contexts[child].is_instance() {
                    self.contexts[child].mark_as_not_instanced();
                    if let Some(object_id) = object_id {
                        let path = self.contexts[child].export_path.clone();
                        self.duplisource_export_path.insert(object_id, path);
                    }
                }
                contains_proxy_prototype = true;
            }
        }
        contains_proxy_prototype
    }
    fn make_writers(&mut self, parent: Option<usize>) {
        let parent_inv = match parent {
            Some(i) => mat4_invert(&self.contexts[i].matrix_world),
            None => MAT4_IDENTITY,
        };
        let Some(children) = self.graph_children(parent) else { return };
        let has_point_ancestor = parent.is_some_and(|i| {
            self.contexts[i].is_point_instance || self.contexts[i].has_point_instance_ancestor
        });
        for child in children {
            self.contexts[child].has_point_instance_ancestor = has_point_ancestor;
            self.contexts[child].parent_matrix_inv_world = parent_inv;
            if let Some(p) = parent {
                self.contexts[child].higher_up_export_path = self.contexts[p].export_path.clone();
            }
            let ctx = self.contexts[child].clone();
            let transform_writer = self.ensure_writer(&ctx, WriterKind::Transform);
            let Some(writer_index) = transform_writer.writer_index else {
                continue; // Nothing to attach children to; abort branch.
            };
            let need_writers = ctx.is_point_proto
                || (!ctx.is_point_instance && !ctx.has_point_instance_ancestor);
            if (transform_writer.is_newly_created() || self.export_subset.transforms) && need_writers {
                let mut write_ctx = self.contexts[child].clone();
                if let Some(writer) = &mut self.writers[writer_index] {
                    writer.write(&mut write_ctx);
                }
                self.contexts[child] = write_ctx;
            }
            let ctx = self.contexts[child].clone();
            if !ctx.weak_export && need_writers && self.factory.include_data_writers(&ctx) {
                self.make_writers_particle_systems(child);
                self.make_writer_object_data(child);
            }
            let ctx = self.contexts[child].clone();
            if self.factory.include_child_writers(&ctx) {
                self.make_writers(Some(child));
            }
        }
    }
    fn context_for_object_data(&mut self, object_context: usize) -> HierarchyContext {
        let mut data_context = self.contexts[object_context].clone();
        data_context.is_object_data_context = true;
        data_context.higher_up_export_path = self.contexts[object_context].export_path.clone();
        let object = data_context.object.expect("data context needs object");
        data_context.export_name = self.get_object_data_name(object);
        data_context.export_path = self.factory.path_concatenate(
            &data_context.higher_up_export_path.clone(), &data_context.export_name.clone());
        let key = ObjectIdentifier::for_hierarchy_context(Some(&data_context));
        data_context.is_parent = self.graph.get(&key).is_some_and(|c| !c.is_empty());
        data_context
    }
    fn make_writer_object_data(&mut self, context_index: usize) {
        let object = self.contexts[context_index].object;
        let has_data = object
            .and_then(|id| self.objects.get(&id))
            .is_some_and(|o| o.data.is_some());
        if !has_data { return; }
        let mut data_context = self.context_for_object_data(context_index);
        if data_context.is_instance() {
            let data_id = object
                .and_then(|id| self.objects.get(&id))
                .and_then(|o| o.data.as_ref().map(|(id, _)| *id));
            if let Some(path) = data_id.and_then(|id| self.duplisource_export_path.get(&id).cloned()) {
                data_context.original_export_path = path;
            }
            debug_assert!(data_context.is_instance());
        }
        let ensured = self.ensure_writer(&data_context.clone(), WriterKind::Data);
        if let Some(index) = ensured.writer_index {
            if ensured.is_newly_created() || self.export_subset.shapes {
                if let Some(writer) = &mut self.writers[index] {
                    writer.write(&mut data_context);
                }
            }
        }
    }
    fn make_writers_particle_systems(&mut self, transform_context: usize) {
        let Some(object_id) = self.contexts[transform_context].object else { return };
        let systems = self.objects.get(&object_id)
            .map(|o| o.particle_systems.clone()).unwrap_or_default();
        for psys in systems {
            if !psys.enabled { continue; }
            let mut hair_context = self.contexts[transform_context].clone();
            hair_context.export_name = self.factory.make_valid_name(&psys.name);
            hair_context.export_path = self.factory.path_concatenate(
                &self.contexts[transform_context].export_path.clone(),
                &hair_context.export_name.clone());
            hair_context.higher_up_export_path =
                self.contexts[transform_context].export_path.clone();
            hair_context.particle_system = Some(psys.id);
            let kind = if psys.particle_type == PART_HAIR {
                WriterKind::Hair
            } else if is_particle_writer_type(psys.particle_type) {
                WriterKind::Particle
            } else {
                continue;
            };
            let ensured = self.ensure_writer(&hair_context.clone(), kind);
            if let Some(index) = ensured.writer_index {
                if ensured.is_newly_created() || self.export_subset.shapes {
                    if let Some(writer) = &mut self.writers[index] {
                        writer.write(&mut hair_context);
                    }
                }
            }
        }
    }
    pub fn get_writer(&self, export_path: &str) -> Option<usize> {
        self.writer_map.get(export_path).copied()
    }
    fn ensure_writer(&mut self, context: &HierarchyContext, kind: WriterKind) -> EnsuredWriter {
        if let Some(index) = self.get_writer(&context.export_path) {
            return EnsuredWriter::existing(index);
        }
        match self.factory.create_writer(kind, context) {
            None => EnsuredWriter::empty(),
            Some(writer) => {
                let index = self.writers.len();
                self.writers.push(Some(writer));
                self.writer_map.insert(context.export_path.clone(), index);
                EnsuredWriter::newly_created(index)
            }
        }
    }
}

/// DupliParentFinder logic over one duplicator's visited duplis.
fn find_suitable_export_parent<'a>(
    dupli: &DupliRecord,
    siblings: &'a [DupliRecord],
    objects: &HashMap<ObjectId, ObjectRecord>,
) -> Option<&'a DupliRecord> {
    let parent_object = objects.get(&dupli.object).and_then(|o| o.parent);
    if let Some(parent_object) = parent_object {
        let pid = PersistentId(dupli.persistent_id);
        let instancer = pid.instancer_pid();
        for candidate in siblings {
            if candidate.object != parent_object { continue; }
            let candidate_pid = PersistentId(candidate.persistent_id);
            if candidate_pid.instancer_pid() == instancer
                && candidate_pid.is_from_same_instancer_as(&pid)
            {
                return Some(candidate);
            }
        }
    }
    let parent_pid = PersistentId(dupli.persistent_id).instancer_pid();
    siblings.iter().find(|c| PersistentId(c.persistent_id) == parent_pid)
}
