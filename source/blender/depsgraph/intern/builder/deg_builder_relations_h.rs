//! Relation builder declaration: the full build_* surface, key-based
//! relation helpers, and builder state (built map, RNA query, stack).
//! Implementations live in the relations .cc ports; here each entry
//! point records its invocation so pipelines can be exercised.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations.h";
pub const ORIGINAL_LINES: usize = 394;
pub const STATUS: &str =
    "written-partial: build_* bodies are in companion .cc ports; this header port records calls and implements key/relation helpers";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeType {
    Undefined, Parameters, Animation, Transform, Geometry, Sequencer,
    Compositor, LayerCollections, CopyOnEval, ObjectFromLayer, Hierarchy,
    Audio, Armature, GenericDatablock, Scene, Visibility, EvalPose, Bone,
    ParticleSystem, ParticleSettings, Shading, PointCache, ImageAnimation,
    Cache, BatchCache, Instancing, Synchronization, NtreeOutput,
    NtreeGeometryPreprocess,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationCode {
    Operation, ParametersExit, Driver, TransformEval, BoneLocal, BoneDone,
    NtreeOutput,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComponentKey { pub id: u64, pub node_type: NodeType, pub subdata: String }
impl ComponentKey {
    pub fn new(id: u64, node_type: NodeType) -> Self {
        Self { id, node_type, subdata: String::new() }
    }
    pub fn named(id: u64, node_type: NodeType, subdata: &str) -> Self {
        Self { id, node_type, subdata: subdata.to_string() }
    }
    pub fn identifier(&self) -> String {
        format!("{}:{:?}:{}", self.id, self.node_type, self.subdata)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: u64, pub node_type: NodeType, pub subdata: String,
    pub operation_code: OperationCode, pub operation_name: String,
    pub operation_name_tag: i32,
}
impl OperationKey {
    pub fn new(id: u64, node_type: NodeType, operation_code: OperationCode) -> Self {
        Self { id, node_type, subdata: String::new(), operation_code,
               operation_name: String::new(), operation_name_tag: -1 }
    }
    pub fn identifier(&self) -> String {
        format!("{}:{:?}:{:?}:{}:{}", self.id, self.node_type,
                self.operation_code, self.operation_name, self.operation_name_tag)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimeSourceKey;
impl TimeSourceKey {
    pub fn identifier(&self) -> String { "TimeSource".into() }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RnaPathKey { pub id: u64, pub rna_path: String }
impl RnaPathKey {
    pub fn identifier(&self) -> String { format!("{}:{}", self.id, self.rna_path) }
}

/// A key that resolves to a graph node index through the builder.
pub trait BuilderKey {
    fn identifier(&self) -> String;
}
impl BuilderKey for ComponentKey {
    fn identifier(&self) -> String { ComponentKey::identifier(self) }
}
impl BuilderKey for OperationKey {
    fn identifier(&self) -> String { OperationKey::identifier(self) }
}
impl BuilderKey for TimeSourceKey {
    fn identifier(&self) -> String { TimeSourceKey::identifier(self) }
}
impl BuilderKey for RnaPathKey {
    fn identifier(&self) -> String { RnaPathKey::identifier(self) }
}

#[derive(Clone, Debug)]
pub struct DepsNodeHandle {
    pub builder: u64,
    pub node: usize,
    pub default_name: String,
}
impl DepsNodeHandle {
    pub fn new(builder: u64, node: usize, default_name: &str) -> Self {
        Self { builder, node, default_name: default_name.to_string() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks(pub u64);

/// Once-only build tags keyed by (id, tag).
#[derive(Clone, Debug, Default)]
pub struct BuilderMap {
    built: HashSet<(u64, u32)>,
    built_ids: HashSet<u64>,
}
impl BuilderMap {
    pub const TAG_PARAMETERS: u32 = 1;
    pub const TAG_SCENE_COMPOSITOR: u32 = 2;
    pub fn check_is_built_and_tag(&mut self, id: u64, tag: u32) -> bool {
        self.built_ids.insert(id);
        !self.built.insert((id, tag))
    }
    pub fn built_ids(&self) -> HashSet<u64> { self.built_ids.clone() }
}

/// Minimal node arena the key helpers resolve against.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub component_nodes: HashMap<ComponentKey, usize>,
    pub operation_nodes: HashMap<OperationKey, usize>,
    pub entry_operation: HashMap<usize, usize>,
    pub exit_operation: HashMap<usize, usize>,
    pub time_source: Option<usize>,
    pub relations: Vec<(usize, usize, String, u32)>,
    pub next_node: usize,
}
impl Graph {
    pub fn add_component(&mut self, key: ComponentKey) -> usize {
        let node = self.next_node;
        self.next_node += 1;
        self.component_nodes.insert(key, node);
        node
    }
    pub fn add_operation(&mut self, key: OperationKey) -> usize {
        let node = self.next_node;
        self.next_node += 1;
        self.operation_nodes.insert(key, node);
        node
    }
}

#[derive(Clone, Debug, Default)]
pub struct BuilderStack {
    pub entries: Vec<String>,
}
impl BuilderStack {
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn trace(&mut self, entry: &str) { self.entries.push(entry.to_string()); }
    pub fn pop(&mut self) { self.entries.pop(); }
    pub fn backtrace(&self) -> String { self.entries.join("\n") }
}

pub struct DepsgraphRelationBuilder {
    pub bmain: u64,
    pub graph_id: u64,
    pub cache: u64,
    pub dynamic_override_ctx: u64,
    pub graph: Graph,
    pub scene: Option<u64>,
    pub built_map: BuilderMap,
    pub stack: BuilderStack,
    pub calls: Vec<String>,
    pub customdata_masks: Vec<(u64, CustomDataMeshMasks)>,
    pub special_eval_flags: Vec<(u64, u32)>,
}
impl DepsgraphRelationBuilder {
    pub fn new(bmain: u64, graph_id: u64, cache: u64,
               dynamic_override_ctx: u64) -> Self {
        Self { bmain, graph_id, cache, dynamic_override_ctx,
               graph: Graph::default(), scene: None,
               built_map: BuilderMap::default(), stack: BuilderStack::default(),
               calls: Vec::new(), customdata_masks: Vec::new(),
               special_eval_flags: Vec::new() }
    }
    pub fn begin_build(&mut self) {}
    pub fn get_graph(&self) -> u64 { self.graph_id }
    pub fn get_built_ids(&self) -> HashSet<u64> { self.built_map.built_ids() }

    pub fn get_component_node(&self, key: &ComponentKey) -> Option<usize> {
        self.graph.component_nodes.get(key).copied()
    }
    pub fn get_operation_node(&self, key: &OperationKey) -> Option<usize> {
        self.graph.operation_nodes.get(key).copied()
    }
    pub fn get_time_source_node(&self, _key: &TimeSourceKey) -> Option<usize> {
        self.graph.time_source
    }
    pub fn has_component_node(&self, key: &ComponentKey) -> bool {
        self.get_component_node(key).is_some()
    }
    pub fn has_operation_node(&self, key: &OperationKey) -> bool {
        self.get_operation_node(key).is_some()
    }
    fn exit_of(&self, node: usize) -> usize {
        self.graph.exit_operation.get(&node).copied().unwrap_or(node)
    }
    fn entry_of(&self, node: usize) -> usize {
        self.graph.entry_operation.get(&node).copied().unwrap_or(node)
    }
    pub fn find_operation_node(&self, key: &OperationKey) -> Option<usize> {
        self.get_operation_node(key).map(|n| self.exit_of(n))
    }

    pub fn add_operation_relation(&mut self, from: usize, to: usize,
                                  description: &str, flags: u32) -> usize {
        self.graph.relations.push((from, to, description.to_string(), flags));
        self.graph.relations.len() - 1
    }
    /// Generic key-to-key relation; missing ends are reported in `calls`
    /// with the builder backtrace, mirroring the upstream error print.
    pub fn add_relation(&mut self, from: Option<usize>, to: Option<usize>,
                        from_id: &str, to_id: &str, description: &str,
                        flags: u32) -> Option<usize> {
        match (from, to) {
            (Some(from), Some(to)) => {
                let (from, to) = (self.exit_of(from), self.entry_of(to));
                Some(self.add_operation_relation(from, to, description, flags))
            }
            _ => {
                let mut message =
                    format!("Failed to add relation \"{description}\"\n");
                if from.is_none() {
                    message.push_str(&format!("Could not find op_from: {from_id}\n"));
                }
                if to.is_none() {
                    message.push_str(&format!("Could not find op_to: {to_id}\n"));
                }
                if !self.stack.is_empty() {
                    message.push_str(&format!("\nTrace:\n\n{}\n",
                                              self.stack.backtrace()));
                }
                self.calls.push(message);
                None
            }
        }
    }
    pub fn add_time_relation(&mut self, to: Option<usize>, description: &str,
                             flags: u32) -> Option<usize> {
        match (self.graph.time_source, to) {
            (Some(from), Some(to)) => {
                let to = self.entry_of(to);
                Some(self.add_operation_relation(from, to, description, flags))
            }
            _ => None,
        }
    }
    pub fn add_node_handle_relation(&mut self, from: Option<usize>,
                                    handle: &DepsNodeHandle,
                                    description: &str, flags: u32)
        -> Option<usize>
    {
        let to = self.entry_of(handle.node);
        match from {
            Some(from) => {
                let from = self.exit_of(from);
                Some(self.add_operation_relation(from, to, description, flags))
            }
            None => {
                self.calls.push(format!(
                    "add_node_handle_relation({description}) - missing op_from"));
                None
            }
        }
    }
    pub fn add_visibility_relation(&mut self, id_from: u64, id_to: u64) {
        let from = self.get_component_node(
            &ComponentKey::new(id_from, NodeType::Visibility));
        let to = self.get_component_node(
            &ComponentKey::new(id_to, NodeType::Visibility));
        self.add_relation(from, to, "visibility-from", "visibility-to",
                          "Visibility", 0);
    }
    pub fn create_node_handle(&self, node: usize, default_name: &str)
        -> DepsNodeHandle
    {
        DepsNodeHandle::new(self.graph_id, node, default_name)
    }
    pub fn add_customdata_mask(&mut self, object: u64, masks: CustomDataMeshMasks) {
        self.customdata_masks.push((object, masks));
    }
    pub fn add_special_eval_flag(&mut self, id: u64, flag: u32) {
        self.special_eval_flags.push((id, flag));
    }
    pub fn add_particle_collision_relations(&mut self, _key: &OperationKey,
                                            object: u64, _collection: Option<u64>,
                                            name: &str) {
        self.calls.push(format!("particle_collision:{object}:{name}"));
    }
    pub fn add_particle_forcefield_relations(&mut self, _key: &OperationKey,
                                             object: u64, psys: u64,
                                             _add_absorption: bool, name: &str) {
        self.calls.push(format!("particle_forcefield:{object}:{psys}:{name}"));
    }

    fn record(&mut self, name: &str, id: u64) {
        self.built_map.built_ids.insert(id);
        self.calls.push(format!("{name}:{id}"));
    }
}

// The build_* surface. Each records the call; real bodies are the
// companion .cc ports in this batch and neighbouring batches.
macro_rules! build_methods {
    ($($name:ident),+ $(,)?) => {
        impl DepsgraphRelationBuilder {
            $(
                pub fn $name(&mut self, id: u64) {
                    self.record(stringify!($name), id);
                }
            )+
        }
    };
}
build_methods!(
    build_id, build_generic_id, build_scene_camera, build_scene_parameters,
    build_scene_compositor, build_collection, build_object,
    build_object_from_view_layer_base, build_object_layer_component_relations,
    build_object_modifiers, build_object_data, build_object_data_camera,
    build_object_data_geometry, build_object_data_geometry_datablock,
    build_object_data_empty, build_object_data_light,
    build_object_data_lightprobe, build_object_data_speaker,
    build_object_parent, build_object_pointcache,
    build_object_instance_collection, build_object_shading,
    build_object_light_linking, build_constraints, build_animdata,
    build_animdata_curves, build_drivers_and_dynamic_overrides,
    build_animdata_force, build_animation_images, build_action,
    build_parameters, build_dimensions, build_world, build_rigidbody,
    build_particle_systems, build_particle_settings, build_rig,
    build_shapekeys, build_armature, build_camera, build_light,
    build_nodetree, build_material, build_texture, build_image,
    build_cachefile, build_mask, build_movieclip, build_lightprobe,
    build_speaker, build_sound, build_scene_sequencer, build_scene_audio,
    build_vfont, build_dynamic_override, build_copy_on_write_relations,
    build_driver_relations, build_scene_audio_cache_invalidation_relations
);

impl DepsgraphRelationBuilder {
    pub fn build_idproperties(&mut self, id_property: Option<u64>) {
        self.calls.push(format!("build_idproperties:{id_property:?}"));
    }
    pub fn build_scene_render(&mut self, scene: u64, view_layer: u64) {
        self.scene = Some(scene);
        self.record("build_scene_render", scene);
        self.calls.push(format!("view_layer:{view_layer}"));
    }
    pub fn build_view_layer(&mut self, scene: u64, view_layer: u64,
                            linked_state: i32) {
        self.scene = Some(scene);
        self.record("build_view_layer", scene);
        self.calls.push(format!("view_layer:{view_layer}:{linked_state}"));
    }
    pub fn build_layer_collections(&mut self, layer_collection: u64,
                                   _parent: &ComponentKey) {
        self.record("build_layer_collections", layer_collection);
    }
    pub fn build_view_layer_collections(&mut self, view_layer: u64) {
        self.record("build_view_layer_collections", view_layer);
    }
    pub fn build_light_linking_collection(&mut self, emitter: u64,
                                          collection: u64) {
        self.record("build_light_linking_collection", emitter);
        self.calls.push(format!("collection:{collection}"));
    }
    pub fn build_driver(&mut self, id: u64, _fcurve: u64) {
        self.record("build_driver", id);
    }
    pub fn build_driven_data(&mut self, id: u64, rna_path: &str,
                             _driver_key: &OperationKey) {
        self.record("build_driven_data", id);
        self.calls.push(format!("rna_path:{rna_path}"));
    }
    pub fn build_driver_variables(&mut self, id: u64, _fcurve: u64) {
        self.record("build_driver_variables", id);
    }
    pub fn build_materials(&mut self, owner: u64, materials: &[Option<u64>]) {
        self.record("build_materials", owner);
        for material in materials.iter().flatten() {
            self.build_material(*material);
        }
    }
    pub fn build_freestyle_lineset(&mut self, lineset: u64) {
        self.record("build_freestyle_lineset", lineset);
    }
    pub fn build_freestyle_linestyle(&mut self, linestyle: u64) {
        self.record("build_freestyle_linestyle", linestyle);
    }
    pub fn build_scene_speakers(&mut self, scene: u64, view_layer: u64) {
        self.record("build_scene_speakers", scene);
        self.calls.push(format!("view_layer:{view_layer}"));
    }
    pub fn build_nested_datablock(&mut self, owner: u64, id: u64,
                                  flush_cow_changes: bool) {
        self.record("build_nested_datablock", owner);
        self.calls.push(format!("nested:{id}:{flush_cow_changes}"));
    }
    pub fn build_nested_nodetree(&mut self, owner: u64, node_tree: u64) {
        self.record("build_nested_nodetree", owner);
        self.build_nodetree(node_tree);
    }
    pub fn build_nested_shapekey(&mut self, owner: u64, key: u64) {
        self.record("build_nested_shapekey", owner);
        self.build_shapekeys(key);
    }
    pub fn build_copy_on_write_relations_for_id(&mut self, id_node: u64) {
        self.record("build_copy_on_write_relations_id", id_node);
    }
    pub fn build_driver_relations_for_id(&mut self, id_node: u64) {
        self.record("build_driver_relations_id", id_node);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_relation_and_missing_end_report() {
        let mut b = DepsgraphRelationBuilder::new(1, 2, 3, 4);
        let from_key = ComponentKey::new(10, NodeType::Transform);
        let to_key = ComponentKey::new(11, NodeType::Geometry);
        let from = b.graph.add_component(from_key.clone());
        let to = b.graph.add_component(to_key.clone());
        let rel = b.add_relation(Some(from), Some(to), "f", "t", "Link", 0);
        assert_eq!(rel, Some(0));
        b.stack.trace("Object Cube");
        assert!(b.add_relation(None, Some(to), "missing", "t", "Link", 0).is_none());
        assert!(b.calls.last().unwrap().contains("Could not find op_from"));
        assert!(b.calls.last().unwrap().contains("Object Cube"));
    }
    #[test]
    fn build_surface_records_and_built_ids() {
        let mut b = DepsgraphRelationBuilder::new(1, 2, 3, 4);
        b.build_object(10);
        b.build_materials(10, &[Some(20), None, Some(21)]);
        assert!(b.get_built_ids().contains(&10));
        assert!(b.calls.contains(&"build_material:20".to_string()));
        assert!(!b.built_map.check_is_built_and_tag(10, BuilderMap::TAG_PARAMETERS));
        assert!(b.built_map.check_is_built_and_tag(10, BuilderMap::TAG_PARAMETERS));
    }
}
