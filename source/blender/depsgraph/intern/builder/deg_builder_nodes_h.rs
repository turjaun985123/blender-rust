//! Node builder declaration: index-based ID/component/operation
//! graph, builder state, and the full set of `build_*` entry
//! points. Implementations live in the `.cc` port; here the
//! methods record build steps and create the generic nodes so the
//! declared surface is usable on its own.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_nodes.h";
pub const ORIGINAL_LINES: usize = 380;
pub const STATUS: &str = "written-partial: DNA datablock types modelled as descriptors; declared builder surface and node graph implemented, detailed per-type construction in deg_builder_nodes.cc port";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}

/// Per-ID carry-over from the previous graph state.
#[derive(Clone, Debug, Default)]
pub struct IdInfo {
    pub id_cow: Option<u64>,
    pub previously_visible_components_mask: u64,
    pub previous_eval_flags: u32,
    pub previous_customdata_masks: CustomDataMeshMasks,
}

#[derive(Clone, Debug)]
pub struct OperationNode {
    pub component: usize,
    pub opcode: String,
    pub name: String,
    pub name_tag: i32,
    pub is_entry: bool,
    pub is_exit: bool,
    pub needs_update: bool,
}

#[derive(Clone, Debug)]
pub struct ComponentNode {
    pub owner_id: u64,
    pub node_type: String,
    pub name: String,
    pub operations: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct IdNode {
    pub id_orig: u64,
    pub session_uid: u32,
    pub id_cow: Option<u64>,
    pub id_type: String,
    pub linked_state: i32,
    pub has_base: bool,
    pub components: Vec<usize>,
    pub previously_visible_components_mask: u64,
    pub previous_eval_flags: u32,
    pub previous_customdata_masks: CustomDataMeshMasks,
}

/// Persistent operation identity across graph rebuilds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersistentOperationKey {
    pub id_orig: u64,
    pub component_type: String,
    pub component_name: String,
    pub opcode: String,
    pub name: String,
    pub name_tag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct BuilderGraph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<ComponentNode>,
    pub operations: Vec<OperationNode>,
    pub has_time_source: bool,
    pub entry_tags: Vec<usize>,
}

impl BuilderGraph {
    pub fn find_id_node(&self, id: u64) -> Option<usize> {
        self.id_nodes.iter().position(|n| n.id_orig == id)
    }
    pub fn get_cow_id(&self, id_orig: u64) -> Option<u64> {
        self.find_id_node(id_orig).and_then(|i| self.id_nodes[i].id_cow)
    }
}

/// Descriptor for a datablock being built (DNA stand-in).
#[derive(Clone, Debug, Default)]
pub struct IdDesc {
    pub id: u64,
    pub session_uid: u32,
    pub id_type: String,
    pub name: String,
    pub has_animdata: bool,
    pub has_id_properties: bool,
    pub child_ids: Vec<u64>,
}

pub struct DepsgraphNodeBuilder {
    pub main_id: u64,
    pub graph: BuilderGraph,
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub view_layer_index: i32,
    pub is_parent_collection_visible: bool,
    pub id_info: HashMap<u32, IdInfo>,
    pub built_ids: HashSet<u64>,
    pub saved_entry_tags: Vec<PersistentOperationKey>,
    pub needs_update_operations: Vec<PersistentOperationKey>,
    /// Ordered record of build steps taken.
    pub build_log: Vec<String>,
    next_cow_id: u64,
}

impl Default for DepsgraphNodeBuilder {
    fn default() -> Self {
        Self::new(0)
    }
}

impl DepsgraphNodeBuilder {
    pub fn new(main_id: u64) -> Self {
        Self {
            main_id,
            graph: BuilderGraph::default(),
            scene: None,
            view_layer: None,
            view_layer_index: -1,
            is_parent_collection_visible: true,
            id_info: HashMap::new(),
            built_ids: HashSet::new(),
            saved_entry_tags: Vec::new(),
            needs_update_operations: Vec::new(),
            build_log: Vec::new(),
            next_cow_id: 1_000_000,
        }
    }

    pub fn get_cow_id(&self, id_orig: u64) -> Option<u64> {
        self.graph.get_cow_id(id_orig)
    }
    pub fn ensure_cow_id(&mut self, desc: &IdDesc) -> u64 {
        if let Some(cow) = self.get_cow_id(desc.id) {
            return cow;
        }
        let node = self.add_id_node(desc);
        self.graph.id_nodes[node].id_cow.expect("cow assigned on creation")
    }
    pub fn get_orig_datablock(&self, id_cow: u64) -> Option<u64> {
        self.graph
            .id_nodes
            .iter()
            .find(|n| n.id_cow == Some(id_cow))
            .map(|n| n.id_orig)
    }

    pub fn add_id_node(&mut self, desc: &IdDesc) -> usize {
        if let Some(existing) = self.graph.find_id_node(desc.id) {
            return existing;
        }
        let info = self.id_info.get_mut(&desc.session_uid);
        let (mut id_cow, prev_mask, prev_flags, prev_masks) = match info {
            Some(info) => (
                info.id_cow.take(),
                info.previously_visible_components_mask,
                info.previous_eval_flags,
                info.previous_customdata_masks,
            ),
            None => (None, 0, 0, CustomDataMeshMasks::default()),
        };
        if id_cow.is_none() {
            id_cow = Some(self.next_cow_id);
            self.next_cow_id += 1;
        }
        self.graph.id_nodes.push(IdNode {
            id_orig: desc.id,
            session_uid: desc.session_uid,
            id_cow,
            id_type: desc.id_type.clone(),
            linked_state: 0,
            has_base: false,
            components: Vec::new(),
            previously_visible_components_mask: prev_mask,
            previous_eval_flags: prev_flags,
            previous_customdata_masks: prev_masks,
        });
        let index = self.graph.id_nodes.len() - 1;
        // Every ID gets copy-on-eval and visibility components.
        self.add_component_node(desc, "COPY_ON_EVAL", "");
        self.ensure_operation_node(desc, "COPY_ON_EVAL", "", "COPY_ON_EVAL", "", -1);
        self.add_component_node(desc, "VISIBILITY", "");
        self.ensure_operation_node(desc, "VISIBILITY", "", "VISIBILITY", "", -1);
        index
    }

    pub fn find_id_node(&self, id: u64) -> Option<usize> {
        self.graph.find_id_node(id)
    }
    pub fn add_time_source(&mut self) {
        self.graph.has_time_source = true;
    }

    pub fn add_component_node(&mut self, desc: &IdDesc, comp_type: &str, comp_name: &str) -> usize {
        let id_node = self.add_id_node(desc);
        if let Some(existing) = self.find_component_node(desc.id, comp_type, comp_name) {
            return existing;
        }
        self.graph.components.push(ComponentNode {
            owner_id: desc.id,
            node_type: comp_type.to_string(),
            name: comp_name.to_string(),
            operations: Vec::new(),
        });
        let index = self.graph.components.len() - 1;
        self.graph.id_nodes[id_node].components.push(index);
        index
    }

    pub fn find_component_node(&self, id: u64, comp_type: &str, comp_name: &str) -> Option<usize> {
        self.graph
            .components
            .iter()
            .position(|c| c.owner_id == id && c.node_type == comp_type && c.name == comp_name)
    }

    /// Add an operation; duplicates are an error upstream, so the
    /// existing node is returned and the clash is logged.
    pub fn add_operation_node(
        &mut self,
        desc: &IdDesc,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> usize {
        if let Some(existing) =
            self.find_operation_node(desc.id, comp_type, comp_name, opcode, name, name_tag)
        {
            self.build_log.push(format!("duplicate operation {opcode} on {}", desc.name));
            return existing;
        }
        let component = self.add_component_node(desc, comp_type, comp_name);
        self.graph.operations.push(OperationNode {
            component,
            opcode: opcode.to_string(),
            name: name.to_string(),
            name_tag,
            is_entry: false,
            is_exit: false,
            needs_update: false,
        });
        let index = self.graph.operations.len() - 1;
        self.graph.components[component].operations.push(index);
        index
    }

    pub fn ensure_operation_node(
        &mut self,
        desc: &IdDesc,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> usize {
        if let Some(existing) =
            self.find_operation_node(desc.id, comp_type, comp_name, opcode, name, name_tag)
        {
            return existing;
        }
        self.add_operation_node(desc, comp_type, comp_name, opcode, name, name_tag)
    }

    pub fn has_operation_node(
        &self,
        id: u64,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> bool {
        self.find_operation_node(id, comp_type, comp_name, opcode, name, name_tag).is_some()
    }

    pub fn find_operation_node(
        &self,
        id: u64,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> Option<usize> {
        let component = self.find_component_node(id, comp_type, comp_name)?;
        self.graph.components[component].operations.iter().copied().find(|&op| {
            let node = &self.graph.operations[op];
            node.opcode == opcode && node.name == name && node.name_tag == name_tag
        })
    }

    pub fn find_operation_by_key(&self, key: &PersistentOperationKey) -> Option<usize> {
        self.find_operation_node(
            key.id_orig,
            &key.component_type,
            &key.component_name,
            &key.opcode,
            &key.name,
            key.name_tag,
        )
    }

    fn persistent_key(&self, op: usize) -> PersistentOperationKey {
        let node = &self.graph.operations[op];
        let component = &self.graph.components[node.component];
        PersistentOperationKey {
            id_orig: component.owner_id,
            component_type: component.node_type.clone(),
            component_name: component.name.clone(),
            opcode: node.opcode.clone(),
            name: node.name.clone(),
            name_tag: node.name_tag,
        }
    }

    pub fn begin_build(&mut self) {
        for node in &self.graph.id_nodes {
            self.id_info.insert(
                node.session_uid,
                IdInfo {
                    id_cow: node.id_cow,
                    previously_visible_components_mask: node.previously_visible_components_mask,
                    previous_eval_flags: node.previous_eval_flags,
                    previous_customdata_masks: node.previous_customdata_masks,
                },
            );
        }
        self.saved_entry_tags =
            self.graph.entry_tags.iter().map(|&op| self.persistent_key(op)).collect();
        self.needs_update_operations = self
            .graph
            .operations
            .iter()
            .enumerate()
            .filter(|(_, op)| op.needs_update)
            .map(|(i, _)| self.persistent_key(i))
            .collect();
        self.graph = BuilderGraph::default();
        self.built_ids.clear();
    }

    pub fn end_build(&mut self) {
        self.tag_previously_tagged_nodes();
        self.update_invalid_cow_pointers();
    }

    pub fn tag_previously_tagged_nodes(&mut self) {
        let entry: Vec<PersistentOperationKey> = self.saved_entry_tags.clone();
        for key in &entry {
            if let Some(op) = self.find_operation_by_key(key) {
                self.graph.entry_tags.push(op);
                self.graph.operations[op].needs_update = true;
            }
        }
        let needs: Vec<PersistentOperationKey> = self.needs_update_operations.clone();
        for key in &needs {
            if let Some(op) = self.find_operation_by_key(key) {
                self.graph.operations[op].needs_update = true;
            }
        }
    }

    /// Drop COW ids whose original no longer exists in the graph.
    pub fn update_invalid_cow_pointers(&mut self) {
        let live: HashSet<u32> = self.graph.id_nodes.iter().map(|n| n.session_uid).collect();
        self.id_info.retain(|uid, _| live.contains(uid));
    }

    pub fn get_built_ids(&self) -> HashSet<u64> {
        self.built_ids.clone()
    }

    fn step(&mut self, what: &str, desc: &IdDesc) {
        self.build_log.push(format!("{what}:{}", desc.name));
        self.add_id_node(desc);
        self.built_ids.insert(desc.id);
    }

    // Declared build surface. Each records the step and ensures the
    // ID node exists; detailed construction is in the .cc port.
    pub fn build_id(&mut self, desc: &IdDesc) { self.step("build_id", desc); }
    pub fn build_generic_id(&mut self, desc: &IdDesc) { self.step("build_generic_id", desc); }
    pub fn build_scene_render(&mut self, desc: &IdDesc) { self.step("build_scene_render", desc); }
    pub fn build_scene_camera(&mut self, desc: &IdDesc) { self.step("build_scene_camera", desc); }
    pub fn build_scene_parameters(&mut self, desc: &IdDesc) { self.step("build_scene_parameters", desc); }
    pub fn build_scene_compositor(&mut self, desc: &IdDesc) { self.step("build_scene_compositor", desc); }
    pub fn build_empty_object(&mut self, desc: &IdDesc) { self.step("build_empty_object", desc); }
    pub fn build_collection(&mut self, desc: &IdDesc) { self.step("build_collection", desc); }
    pub fn build_object(&mut self, desc: &IdDesc) { self.step("build_object", desc); }
    pub fn build_object_modifiers(&mut self, desc: &IdDesc) { self.step("build_object_modifiers", desc); }
    pub fn build_object_data(&mut self, desc: &IdDesc) { self.step("build_object_data", desc); }
    pub fn build_object_transform(&mut self, desc: &IdDesc) { self.step("build_object_transform", desc); }
    pub fn build_object_constraints(&mut self, desc: &IdDesc) { self.step("build_object_constraints", desc); }
    pub fn build_object_pointcache(&mut self, desc: &IdDesc) { self.step("build_object_pointcache", desc); }
    pub fn build_object_shading(&mut self, desc: &IdDesc) { self.step("build_object_shading", desc); }
    pub fn build_object_light_linking(&mut self, desc: &IdDesc) { self.step("build_object_light_linking", desc); }
    pub fn build_light_linking_collection(&mut self, desc: &IdDesc) { self.step("build_light_linking_collection", desc); }
    pub fn build_pose_constraints(&mut self, desc: &IdDesc) { self.step("build_pose_constraints", desc); }
    pub fn build_rigidbody(&mut self, desc: &IdDesc) { self.step("build_rigidbody", desc); }
    pub fn build_particle_systems(&mut self, desc: &IdDesc) { self.step("build_particle_systems", desc); }
    pub fn build_particle_settings(&mut self, desc: &IdDesc) { self.step("build_particle_settings", desc); }
    pub fn build_animdata(&mut self, desc: &IdDesc) { self.step("build_animdata", desc); }
    pub fn build_animation_images(&mut self, desc: &IdDesc) { self.step("build_animation_images", desc); }
    pub fn build_action(&mut self, desc: &IdDesc) { self.step("build_action", desc); }
    pub fn build_drivers_and_dynamic_overrides(&mut self, desc: &IdDesc) { self.step("build_drivers_and_dynamic_overrides", desc); }
    pub fn build_driver(&mut self, desc: &IdDesc) { self.step("build_driver", desc); }
    pub fn build_parameters(&mut self, desc: &IdDesc) { self.step("build_parameters", desc); }
    pub fn build_dimensions(&mut self, desc: &IdDesc) { self.step("build_dimensions", desc); }
    pub fn build_ik_pose(&mut self, desc: &IdDesc) { self.step("build_ik_pose", desc); }
    pub fn build_splineik_pose(&mut self, desc: &IdDesc) { self.step("build_splineik_pose", desc); }
    pub fn build_rig(&mut self, desc: &IdDesc) { self.step("build_rig", desc); }
    pub fn build_armature(&mut self, desc: &IdDesc) { self.step("build_armature", desc); }
    pub fn build_shapekeys(&mut self, desc: &IdDesc) { self.step("build_shapekeys", desc); }
    pub fn build_camera(&mut self, desc: &IdDesc) { self.step("build_camera", desc); }
    pub fn build_light(&mut self, desc: &IdDesc) { self.step("build_light", desc); }
    pub fn build_nodetree(&mut self, desc: &IdDesc) { self.step("build_nodetree", desc); }
    pub fn build_material(&mut self, desc: &IdDesc) { self.step("build_material", desc); }
    pub fn build_freestyle_lineset(&mut self, desc: &IdDesc) { self.step("build_freestyle_lineset", desc); }
    pub fn build_freestyle_linestyle(&mut self, desc: &IdDesc) { self.step("build_freestyle_linestyle", desc); }
    pub fn build_texture(&mut self, desc: &IdDesc) { self.step("build_texture", desc); }
    pub fn build_image(&mut self, desc: &IdDesc) { self.step("build_image", desc); }
    pub fn build_world(&mut self, desc: &IdDesc) { self.step("build_world", desc); }
    pub fn build_cachefile(&mut self, desc: &IdDesc) { self.step("build_cachefile", desc); }
    pub fn build_mask(&mut self, desc: &IdDesc) { self.step("build_mask", desc); }
    pub fn build_movieclip(&mut self, desc: &IdDesc) { self.step("build_movieclip", desc); }
    pub fn build_lightprobe(&mut self, desc: &IdDesc) { self.step("build_lightprobe", desc); }
    pub fn build_speaker(&mut self, desc: &IdDesc) { self.step("build_speaker", desc); }
    pub fn build_sound(&mut self, desc: &IdDesc) { self.step("build_sound", desc); }
    pub fn build_scene_sequencer(&mut self, desc: &IdDesc) { self.step("build_scene_sequencer", desc); }
    pub fn build_scene_audio(&mut self, desc: &IdDesc) { self.step("build_scene_audio", desc); }
    pub fn build_scene_audio_cache(&mut self, desc: &IdDesc) { self.step("build_scene_audio_cache", desc); }
    pub fn build_scene_speakers(&mut self, desc: &IdDesc) { self.step("build_scene_speakers", desc); }
    pub fn build_vfont(&mut self, desc: &IdDesc) { self.step("build_vfont", desc); }
    pub fn build_dynamic_override(&mut self, desc: &IdDesc) { self.step("build_dynamic_override", desc); }
}

/// Walk callbacks: referenced IDs found through modifiers and
/// constraints are built (objects with linked-indirectly state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkReferenceKind {
    Modifier,
    Constraint,
}
pub fn walk_reference(
    builder: &mut DepsgraphNodeBuilder,
    kind: WalkReferenceKind,
    referenced: &IdDesc,
    is_object: bool,
) {
    match (kind, is_object) {
        (_, true) => builder.build_object(referenced),
        _ => builder.build_id(referenced),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desc(id: u64, name: &str) -> IdDesc {
        IdDesc {
            id,
            session_uid: id as u32,
            id_type: "OB".into(),
            name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn id_node_gets_cow_and_visibility() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let d = desc(10, "Cube");
        let node = b.add_id_node(&d);
        assert!(b.graph.id_nodes[node].id_cow.is_some());
        assert!(b.has_operation_node(10, "COPY_ON_EVAL", "", "COPY_ON_EVAL", "", -1));
        assert!(b.has_operation_node(10, "VISIBILITY", "", "VISIBILITY", "", -1));
        // Re-adding is idempotent.
        assert_eq!(b.add_id_node(&d), node);
        assert_eq!(b.ensure_cow_id(&d), b.get_cow_id(10).unwrap());
        assert_eq!(b.get_orig_datablock(b.get_cow_id(10).unwrap()), Some(10));
    }

    #[test]
    fn operation_ensure_and_duplicate_log() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let d = desc(10, "Cube");
        let a = b.ensure_operation_node(&d, "GEOMETRY", "", "MODIFIER", "Subdiv", 0);
        let again = b.ensure_operation_node(&d, "GEOMETRY", "", "MODIFIER", "Subdiv", 0);
        assert_eq!(a, again);
        let dup = b.add_operation_node(&d, "GEOMETRY", "", "MODIFIER", "Subdiv", 0);
        assert_eq!(dup, a);
        assert!(b.build_log.iter().any(|l| l.contains("duplicate")));
    }

    #[test]
    fn begin_build_preserves_tags_across_rebuild() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let d = desc(10, "Cube");
        let op = b.ensure_operation_node(&d, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1);
        b.graph.operations[op].needs_update = true;
        b.graph.entry_tags.push(op);
        let cow = b.get_cow_id(10).unwrap();
        b.begin_build();
        assert!(b.graph.id_nodes.is_empty());
        b.add_id_node(&d);
        assert_eq!(b.get_cow_id(10), Some(cow));
        b.ensure_operation_node(&d, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1);
        b.end_build();
        let op = b.find_operation_node(10, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1).unwrap();
        assert!(b.graph.operations[op].needs_update);
        assert!(b.graph.entry_tags.contains(&op));
    }

    #[test]
    fn build_surface_records_steps() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let d = desc(10, "Cube");
        b.build_object(&d);
        b.build_rig(&d);
        assert_eq!(b.build_log, vec!["build_object:Cube", "build_rig:Cube"]);
        assert!(b.get_built_ids().contains(&10));
    }
}
