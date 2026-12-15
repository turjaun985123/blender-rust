//! Graph-building API: build entry points (view layer, render,
//! compositor, collection, explicit IDs) and the relation-adding
//! callbacks components use, modelled as a relation recorder.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_build.hh";
pub const ORIGINAL_LINES: usize = 196;
pub const STATUS: &str = "written-partial: declarations only upstream; build modes and relation recording implemented locally, actual node/relation construction in builder files omitted";

use std::collections::{HashMap, HashSet};

/// Scene component kinds, in upstream declaration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SceneComponentType {
    #[default]
    Parameters = 0,
    Animation = 1,
    Sequencer = 2,
    Compositor = 3,
}

/// Object component kinds, in upstream declaration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ObjectComponentType {
    #[default]
    Any = 0,
    Parameters = 1,
    Animation = 2,
    Transform = 3,
    Geometry = 4,
    EvalPose = 5,
    Bone = 6,
    Shading = 7,
    Cache = 8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}
impl std::ops::BitOrAssign for CustomDataMeshMasks {
    fn bitor_assign(&mut self, other: Self) {
        self.vert_mask |= other.vert_mask;
        self.edge_mask |= other.edge_mask;
        self.face_mask |= other.face_mask;
        self.loop_mask |= other.loop_mask;
        self.poly_mask |= other.poly_mask;
    }
}

/// What a relation points at.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RelationTarget {
    Scene { scene: u64, component: SceneComponentType },
    SceneCamera { scene: u64, component: ObjectComponentType },
    Object { object: u64, component: ObjectComponentType },
    CollectionGeometry { collection: u64 },
    NodeTreeOutput { node_tree: u64 },
    Bone { object: u64, bone: String, component: ObjectComponentType },
    ObjectCache { cache_file: u64, component: ObjectComponentType },
    VFont { vfont: u64 },
    Sound { sound: u64 },
    GenericId { id: u64 },
    OwnTransform,
    ObjectPointCache { object: u64, component: ObjectComponentType },
    TimeSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedRelation {
    pub target: RelationTarget,
    pub description: String,
}

/// Handle passed to dependency callbacks: identifies the node being
/// built and accumulates its relations/masks/flags.
#[derive(Clone, Debug, Default)]
pub struct DepsNodeHandle {
    pub graph_id: u64,
    pub id: u64,
    pub relations: Vec<RecordedRelation>,
    pub customdata_masks: HashMap<u64, CustomDataMeshMasks>,
    pub collection_masks: HashMap<u64, CustomDataMeshMasks>,
    pub special_eval_flags: HashMap<u64, u32>,
}

impl DepsNodeHandle {
    pub fn new(graph_id: u64, id: u64) -> Self {
        Self { graph_id, id, ..Self::default() }
    }
    fn push(&mut self, target: RelationTarget, description: &str) {
        self.relations.push(RecordedRelation {
            target,
            description: description.to_string(),
        });
    }
    pub fn add_scene_relation(&mut self, scene: u64, component: SceneComponentType, desc: &str) {
        self.push(RelationTarget::Scene { scene, component }, desc);
    }
    pub fn add_scene_camera_relation(
        &mut self,
        scene: u64,
        component: ObjectComponentType,
        desc: &str,
    ) {
        self.push(RelationTarget::SceneCamera { scene, component }, desc);
    }
    pub fn add_object_relation(&mut self, object: u64, component: ObjectComponentType, desc: &str) {
        self.push(RelationTarget::Object { object, component }, desc);
    }
    pub fn add_collection_geometry_relation(&mut self, collection: u64, desc: &str) {
        self.push(RelationTarget::CollectionGeometry { collection }, desc);
    }
    pub fn add_collection_geometry_customdata_mask(
        &mut self,
        collection: u64,
        masks: CustomDataMeshMasks,
    ) {
        *self.collection_masks.entry(collection).or_default() |= masks;
    }
    pub fn add_node_tree_output_relation(&mut self, node_tree: u64, desc: &str) {
        self.push(RelationTarget::NodeTreeOutput { node_tree }, desc);
    }
    pub fn add_bone_relation(
        &mut self,
        object: u64,
        bone: &str,
        component: ObjectComponentType,
        desc: &str,
    ) {
        self.push(
            RelationTarget::Bone { object, bone: bone.to_string(), component },
            desc,
        );
    }
    pub fn add_object_cache_relation(
        &mut self,
        cache_file: u64,
        component: ObjectComponentType,
        desc: &str,
    ) {
        self.push(RelationTarget::ObjectCache { cache_file, component }, desc);
    }
    pub fn add_vfont_relation(&mut self, vfont: u64, desc: &str) {
        self.push(RelationTarget::VFont { vfont }, desc);
    }
    pub fn add_sound_relation(&mut self, sound: u64, desc: &str) {
        self.push(RelationTarget::Sound { sound }, desc);
    }
    pub fn add_generic_id_relation(&mut self, id: u64, desc: &str) {
        self.push(RelationTarget::GenericId { id }, desc);
    }
    pub fn add_depends_on_transform_relation(&mut self, desc: &str) {
        self.push(RelationTarget::OwnTransform, desc);
    }
    pub fn add_object_pointcache_relation(
        &mut self,
        object: u64,
        component: ObjectComponentType,
        desc: &str,
    ) {
        self.push(RelationTarget::ObjectPointCache { object, component }, desc);
    }
    pub fn add_time_source_relation(&mut self, desc: &str) {
        self.push(RelationTarget::TimeSource, desc);
    }
    pub fn add_special_eval_flag(&mut self, id: u64, flag: u32) {
        *self.special_eval_flags.entry(id).or_insert(0) |= flag;
    }
    pub fn add_customdata_mask(&mut self, object: u64, masks: CustomDataMeshMasks) {
        *self.customdata_masks.entry(object).or_default() |= masks;
    }
    pub fn get_id(&self) -> u64 {
        self.id
    }
    pub fn get_graph(&self) -> u64 {
        self.graph_id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildKind {
    ViewLayer,
    AllObjects,
    RenderPipeline,
    CompositorPreview,
    FromCollection(u64),
    FromIds,
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub built_kind: Option<BuildKind>,
    pub included_ids: HashSet<u64>,
    pub relations_tagged_for_update: bool,
    pub relations_up_to_date: bool,
    /// Objects known to have a geometry component.
    pub geometry_objects: HashSet<u64>,
}

impl Depsgraph {
    fn build(&mut self, kind: BuildKind, ids: impl IntoIterator<Item = u64>) {
        self.built_kind = Some(kind);
        self.included_ids = ids.into_iter().collect();
        self.relations_up_to_date = true;
        self.relations_tagged_for_update = false;
    }
    pub fn build_from_view_layer(&mut self, visible_ids: &[u64]) {
        self.build(BuildKind::ViewLayer, visible_ids.iter().copied());
    }
    pub fn build_for_all_objects(&mut self, all_ids: &[u64]) {
        self.build(BuildKind::AllObjects, all_ids.iter().copied());
    }
    pub fn build_for_render_pipeline(&mut self, ids: &[u64]) {
        self.build(BuildKind::RenderPipeline, ids.iter().copied());
    }
    pub fn build_for_compositor_preview(&mut self, ids: &[u64]) {
        self.build(BuildKind::CompositorPreview, ids.iter().copied());
    }
    pub fn build_from_collection(&mut self, collection: u64, member_ids: &[u64]) {
        self.build(BuildKind::FromCollection(collection), member_ids.iter().copied());
    }
    pub fn build_from_ids(&mut self, ids: &[u64]) {
        self.build(BuildKind::FromIds, ids.iter().copied());
    }
    pub fn tag_relations_update(&mut self) {
        self.relations_tagged_for_update = true;
        self.relations_up_to_date = false;
    }
    pub fn relations_update(&mut self) {
        if self.relations_tagged_for_update {
            self.relations_tagged_for_update = false;
            self.relations_up_to_date = true;
        }
    }
    pub fn object_has_geometry_component(&self, object: u64) -> bool {
        self.geometry_objects.contains(&object)
    }
}

/// Tag relations in every graph (database-wide).
pub fn relations_tag_update(graphs: &mut [Depsgraph]) {
    for graph in graphs.iter_mut() {
        graph.tag_relations_update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_enum_order() {
        assert_eq!(SceneComponentType::Compositor as i32, 3);
        assert_eq!(ObjectComponentType::Any as i32, 0);
        assert_eq!(ObjectComponentType::Cache as i32, 8);
    }

    #[test]
    fn handle_records_relations_and_masks() {
        let mut handle = DepsNodeHandle::new(1, 10);
        handle.add_object_relation(20, ObjectComponentType::Geometry, "modifier target");
        handle.add_bone_relation(30, "spine", ObjectComponentType::Bone, "constraint");
        handle.add_time_source_relation("animated");
        handle.add_customdata_mask(20, CustomDataMeshMasks { vert_mask: 1, ..Default::default() });
        handle.add_customdata_mask(20, CustomDataMeshMasks { vert_mask: 2, ..Default::default() });
        handle.add_special_eval_flag(10, 1);
        assert_eq!(handle.relations.len(), 3);
        assert_eq!(handle.customdata_masks[&20].vert_mask, 3);
        assert_eq!(handle.get_id(), 10);
        assert_eq!(handle.get_graph(), 1);
    }

    #[test]
    fn build_kinds_and_relations_tagging() {
        let mut dg = Depsgraph::default();
        dg.build_from_ids(&[1, 2, 2, 3]);
        assert_eq!(dg.included_ids.len(), 3);
        assert_eq!(dg.built_kind, Some(BuildKind::FromIds));
        dg.tag_relations_update();
        assert!(!dg.relations_up_to_date);
        dg.relations_update();
        assert!(dg.relations_up_to_date);
        dg.geometry_objects.insert(9);
        assert!(dg.object_has_geometry_component(9));
        assert!(!dg.object_has_geometry_component(8));
    }
}
