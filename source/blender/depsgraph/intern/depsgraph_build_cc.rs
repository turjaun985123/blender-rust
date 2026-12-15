//! External build API: relation helpers for dependency callbacks plus
//! graph-build entry points per pipeline and relations-update tagging.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_build.cc";
pub const ORIGINAL_LINES: usize = 367;
pub const STATUS: &str =
    "written-partial: pipeline construction and collection object enumeration are injected; builder is a recording trait";

pub const RELATION_FLAG_NO_FLUSH: u32 = 1 << 1;
pub const RELATION_FLAG_FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
/// Recalc bits verified in DNA_ID.h.
pub const ID_RECALC_BASE_FLAGS: u32 = 1 << 10;
pub const ID_RECALC_HIERARCHY: u32 = 1 << 26;
pub const OB_CAMERA: i32 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneComponent { Parameters, Animation, Sequencer, Compositor }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectComponent {
    Any, Parameters, Animation, Transform, Geometry, EvalPose, Bone,
    Shading, Cache,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeType {
    Undefined, Parameters, Animation, Transform, Geometry, Sequencer,
    Compositor, EvalPose, Bone, Shading, Cache, PointCache, NtreeOutput,
    NtreeGeometryPreprocess, Audio, GenericDatablock,
}

pub fn node_type_from_scene_component(component: SceneComponent) -> NodeType {
    match component {
        SceneComponent::Parameters => NodeType::Parameters,
        SceneComponent::Animation => NodeType::Animation,
        SceneComponent::Sequencer => NodeType::Sequencer,
        SceneComponent::Compositor => NodeType::Compositor,
    }
}
pub fn node_type_from_object_component(component: ObjectComponent) -> NodeType {
    match component {
        ObjectComponent::Any => NodeType::Undefined,
        ObjectComponent::Parameters => NodeType::Parameters,
        ObjectComponent::Animation => NodeType::Animation,
        ObjectComponent::Transform => NodeType::Transform,
        ObjectComponent::Geometry => NodeType::Geometry,
        ObjectComponent::EvalPose => NodeType::EvalPose,
        ObjectComponent::Bone => NodeType::Bone,
        ObjectComponent::Shading => NodeType::Shading,
        ObjectComponent::Cache => NodeType::Cache,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub id: u64,
    pub node_type: NodeType,
    pub subdata: String,
    pub operation: Option<&'static str>,
}
impl Key {
    pub fn component(id: u64, node_type: NodeType) -> Self {
        Self { id, node_type, subdata: String::new(), operation: None }
    }
    pub fn component_named(id: u64, node_type: NodeType, subdata: &str) -> Self {
        Self { id, node_type, subdata: subdata.to_string(), operation: None }
    }
    pub fn operation(id: u64, node_type: NodeType, operation: &'static str) -> Self {
        Self { id, node_type, subdata: String::new(), operation: Some(operation) }
    }
}

/// Symbolic reference to the node a dependency callback is building for.
#[derive(Clone, Debug)]
pub struct DepsNodeHandle {
    pub builder: u64,
    pub node: usize,
    pub owner_id: u64,
    pub graph: u64,
    pub default_name: String,
}

pub trait RelationBuilder {
    /// Returns relation index when both ends resolved.
    fn add_node_handle_relation(&mut self, key_from: Key, handle: &DepsNodeHandle,
                                description: &str, flags: u32) -> Option<usize>;
    fn add_relation(&mut self, key_from: Key, key_to: Key,
                    description: &str) -> Option<usize>;
    fn set_relation_flags(&mut self, relation: usize, flags: u32);
    fn add_depends_on_transform_relation(&mut self, handle: &DepsNodeHandle,
                                         description: &str);
    fn add_special_eval_flag(&mut self, id: u64, flag: u32);
    fn add_customdata_mask(&mut self, object: u64, masks: CustomDataMeshMasks);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks(pub u64);

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub id: u64,
    pub camera: Option<ObjectRef>,
    pub marker_cameras: Vec<Option<ObjectRef>>,
}
#[derive(Clone, Copy, Debug)]
pub struct ObjectRef {
    pub id: u64,
    pub object_type: i32,
    pub data_id: Option<u64>,
    pub instance_collection: Option<u64>,
}

pub fn deg_add_scene_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, scene: &Scene,
    component: SceneComponent, description: &str,
) {
    let key = Key::component(scene.id, node_type_from_scene_component(component));
    builder.add_node_handle_relation(key, handle, description, 0);
}

fn add_camera_parameters_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, camera_data_id: u64, description: &str,
) {
    let key = Key::component(camera_data_id, NodeType::Parameters);
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_object_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, object: &ObjectRef,
    component: ObjectComponent, description: &str,
) {
    let key = Key::component(object.id, node_type_from_object_component(component));
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_scene_camera_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, scene: &Scene,
    component: ObjectComponent, description: &str,
) {
    let mut add_camera = |builder: &mut B, camera: &ObjectRef| {
        deg_add_object_relation(builder, handle, camera, component, description);
        if camera.object_type == OB_CAMERA {
            if let Some(data) = camera.data_id {
                add_camera_parameters_relation(builder, handle, data, description);
            }
        }
    };
    if let Some(camera) = &scene.camera { add_camera(builder, camera); }
    for marker_camera in &scene.marker_cameras {
        if let Some(camera) = marker_camera {
            if scene.camera.map(|c| c.id) != Some(camera.id) {
                add_camera(builder, camera);
            }
        }
    }
}

pub fn deg_object_has_geometry_component(geometry_component: NodeType) -> bool {
    geometry_component == NodeType::Geometry
}

pub fn deg_add_collection_geometry_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, collection_id: u64, description: &str,
) {
    let key = Key::operation(collection_id, NodeType::Geometry, "GEOMETRY_EVAL_DONE");
    builder.add_node_handle_relation(key, handle, description, 0);
}

/// Recursive collection walk supplied as (object, nested collection
/// objects) pairs; empty instancers recurse into their collection.
pub fn deg_add_collection_geometry_customdata_mask<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle,
    objects: &[(ObjectRef, Vec<ObjectRef>)], masks: CustomDataMeshMasks,
) {
    for (object, nested) in objects {
        deg_add_customdata_mask(builder, handle, object.id, masks);
        if object.object_type == 0 && object.instance_collection.is_some() {
            for nested_object in nested {
                deg_add_customdata_mask(builder, handle, nested_object.id, masks);
            }
        }
    }
}

pub fn deg_add_node_tree_output_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, node_tree_id: u64, description: &str,
) {
    let output = Key::operation(node_tree_id, NodeType::NtreeOutput, "NTREE_OUTPUT");
    builder.add_node_handle_relation(output, handle, description, 0);
    let preprocess = Key::operation(node_tree_id, NodeType::NtreeGeometryPreprocess,
                                    "NTREE_GEOMETRY_PREPROCESS");
    builder.add_node_handle_relation(preprocess, handle, description,
                                     RELATION_FLAG_NO_FLUSH);
}

pub fn deg_add_object_cache_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, cache_file_id: u64,
    component: ObjectComponent, description: &str,
) {
    let key = Key::component(cache_file_id, node_type_from_object_component(component));
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_bone_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, object_id: u64, bone_name: &str,
    component: ObjectComponent, description: &str,
) {
    let key = Key::component_named(object_id,
                                   node_type_from_object_component(component), bone_name);
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_vfont_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, vfont_id: u64, description: &str,
) {
    let key = Key::operation(vfont_id, NodeType::Parameters, "PARAMETERS_EXIT");
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_sound_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, sound_id: u64, description: &str,
) {
    let key = Key::operation(sound_id, NodeType::Audio, "SOUND_EVAL");
    builder.add_node_handle_relation(key, handle, description, 0);
}

/// Returns an error message when the point-cache relation cannot form.
pub fn deg_add_object_pointcache_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, object: &ObjectRef,
    object_name: &str, owner_name: &str,
    component: ObjectComponent, description: &str,
) -> Option<String> {
    let key = Key::component(object.id, node_type_from_object_component(component));
    builder.add_node_handle_relation(key.clone(), handle, description, 0);
    let point_cache_key = Key::component(handle.owner_id, NodeType::PointCache);
    match builder.add_relation(key, point_cache_key, "Point Cache") {
        Some(relation) => {
            builder.set_relation_flags(relation, RELATION_FLAG_FLUSH_USER_EDIT_ONLY);
            None
        }
        None => Some(format!(
            "Error in point cache relation from {object_name} to ^{owner_name}.\n")),
    }
}

pub fn deg_add_generic_id_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, id: u64, description: &str,
) {
    let key = Key::operation(id, NodeType::GenericDatablock,
                             "GENERIC_DATABLOCK_UPDATE");
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_depends_on_transform_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, description: &str,
) {
    builder.add_depends_on_transform_relation(handle, description);
}

pub fn deg_add_time_source_relation<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, description: &str,
) {
    // Time-source key is represented by id 0 / Undefined in this port.
    let key = Key::component(0, NodeType::Undefined);
    builder.add_node_handle_relation(key, handle, description, 0);
}

pub fn deg_add_special_eval_flag<B: RelationBuilder>(
    builder: &mut B, handle: &DepsNodeHandle, id: u64, flag: u32,
) {
    let _ = handle;
    builder.add_special_eval_flag(id, flag);
}

pub fn deg_add_customdata_mask<B: RelationBuilder>(
    builder: &mut B, _handle: &DepsNodeHandle, object_id: u64,
    masks: CustomDataMeshMasks,
) {
    builder.add_customdata_mask(object_id, masks);
}

pub fn deg_get_id_from_handle(handle: &DepsNodeHandle) -> u64 { handle.owner_id }
pub fn deg_get_graph_from_handle(handle: &DepsNodeHandle) -> u64 { handle.graph }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipelineKind {
    ViewLayer, AllObjects, Render, CompositorPreview, FromIds, FromCollection,
}

/// Graph-build entry points dispatch to the matching pipeline.
pub fn deg_graph_build(graph: u64, kind: PipelineKind,
                       build: &mut dyn FnMut(u64, PipelineKind)) {
    build(graph, kind);
}
pub fn deg_graph_build_from_view_layer(graph: u64,
                                       build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::ViewLayer, build);
}
pub fn deg_graph_build_for_all_objects(graph: u64,
                                       build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::AllObjects, build);
}
pub fn deg_graph_build_for_render_pipeline(graph: u64,
                                           build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::Render, build);
}
pub fn deg_graph_build_for_compositor_preview(graph: u64,
                                              build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::CompositorPreview, build);
}
pub fn deg_graph_build_from_ids(graph: u64, _ids: &[u64],
                                build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::FromIds, build);
}
pub fn deg_graph_build_from_collection(graph: u64, _collection: u64,
                                       build: &mut dyn FnMut(u64, PipelineKind)) {
    deg_graph_build(graph, PipelineKind::FromCollection, build);
}

#[derive(Clone, Debug)]
pub struct GraphState {
    pub scene_id: u64,
    pub need_update_relations: bool,
    pub has_scene_id_node: bool,
}
pub fn deg_graph_tag_relations_update(
    graph: &mut GraphState,
    tag_scene: &mut dyn FnMut(u64, u32),
) {
    graph.need_update_relations = true;
    if graph.has_scene_id_node {
        tag_scene(graph.scene_id, ID_RECALC_BASE_FLAGS | ID_RECALC_HIERARCHY);
    }
}
pub fn deg_graph_relations_update(
    graph: &mut GraphState,
    build_from_view_layer: &mut dyn FnMut(),
) {
    if !graph.need_update_relations { return; }
    build_from_view_layer();
}
pub fn deg_relations_tag_update(
    graphs: &mut [GraphState],
    tag_scene: &mut dyn FnMut(u64, u32),
) {
    for graph in graphs {
        deg_graph_tag_relations_update(graph, tag_scene);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Rec { relations: Vec<(Key, String, u32)>, flags: Vec<(usize, u32)> }
    impl RelationBuilder for Rec {
        fn add_node_handle_relation(&mut self, key: Key, _h: &DepsNodeHandle,
                                    d: &str, flags: u32) -> Option<usize> {
            self.relations.push((key, d.into(), flags));
            Some(self.relations.len() - 1)
        }
        fn add_relation(&mut self, key: Key, _to: Key, d: &str) -> Option<usize> {
            self.relations.push((key, d.into(), 0));
            Some(self.relations.len() - 1)
        }
        fn set_relation_flags(&mut self, relation: usize, flags: u32) {
            self.flags.push((relation, flags));
        }
        fn add_depends_on_transform_relation(&mut self, _h: &DepsNodeHandle, _d: &str) {}
        fn add_special_eval_flag(&mut self, _id: u64, _flag: u32) {}
        fn add_customdata_mask(&mut self, _o: u64, _m: CustomDataMeshMasks) {}
    }
    fn handle() -> DepsNodeHandle {
        DepsNodeHandle { builder: 1, node: 2, owner_id: 3, graph: 4,
                         default_name: String::new() }
    }
    #[test]
    fn scene_camera_and_marker_relations() {
        let camera = ObjectRef { id: 10, object_type: OB_CAMERA,
                                 data_id: Some(11), instance_collection: None };
        let marker = ObjectRef { id: 12, object_type: OB_CAMERA,
                                 data_id: Some(13), instance_collection: None };
        let scene = Scene { id: 1, camera: Some(camera),
                            marker_cameras: vec![Some(camera), Some(marker)] };
        let mut rec = Rec::default();
        deg_add_scene_camera_relation(&mut rec, &handle(), &scene,
                                      ObjectComponent::Transform, "Camera");
        // Object + parameters for scene camera and distinct marker camera.
        assert_eq!(rec.relations.len(), 4);
        assert_eq!(rec.relations[1].0.id, 11);
        assert_eq!(rec.relations[3].0.id, 13);
    }
    #[test]
    fn nodetree_output_flags_and_pointcache() {
        let mut rec = Rec::default();
        deg_add_node_tree_output_relation(&mut rec, &handle(), 20, "Tree");
        assert_eq!(rec.relations[1].2, RELATION_FLAG_NO_FLUSH);
        let object = ObjectRef { id: 30, object_type: 1, data_id: None,
                                 instance_collection: None };
        let error = deg_add_object_pointcache_relation(
            &mut rec, &handle(), &object, "OBCube", "OBOwner",
            ObjectComponent::Geometry, "Cache");
        assert!(error.is_none());
        assert_eq!(rec.flags[0].1, RELATION_FLAG_FLUSH_USER_EDIT_ONLY);
    }
    #[test]
    fn relations_update_only_when_tagged() {
        let mut graph = GraphState { scene_id: 1, need_update_relations: false,
                                     has_scene_id_node: true };
        let mut builds = 0;
        deg_graph_relations_update(&mut graph, &mut || builds += 1);
        assert_eq!(builds, 0);
        let mut tagged = Vec::new();
        deg_graph_tag_relations_update(&mut graph,
                                       &mut |id, flags| tagged.push((id, flags)));
        assert!(graph.need_update_relations);
        assert_eq!(tagged, vec![(1, ID_RECALC_BASE_FLAGS | ID_RECALC_HIERARCHY)]);
        deg_graph_relations_update(&mut graph, &mut || builds += 1);
        assert_eq!(builds, 1);
    }
}
