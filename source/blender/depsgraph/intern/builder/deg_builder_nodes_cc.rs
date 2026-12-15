// Node construction for every datablock kind: ID/component/
// operation creation, build dispatch by ID type, object/collection/
// animation/driver/geometry construction, and rebuild carry-over
// (entry tags, needs-update, invalid COW pointers).
//
// Datablocks are descriptors in a registry; child references are
// by ID, mirroring how the upstream builder recurses through
// DNA pointers. Operation/component names and dispatch table are
// verified against the upstream source.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_nodes.cc";
pub const ORIGINAL_LINES: usize = 2697;
pub const STATUS: &str = "written-partial: DNA/BKE/RNA evaluation callbacks, modifier/constraint/animation internals and sequencer strip traversal modelled as descriptors; node construction, dispatch, guards and carry-over logic implemented";

use std::collections::{HashMap, HashSet};

// BuilderMap tags (deg_builder_map.h).
pub const TAG_ANIMATION: i32 = 1 << 0;
pub const TAG_PARAMETERS: i32 = 1 << 1;
pub const TAG_TRANSFORM: i32 = 1 << 2;
pub const TAG_GEOMETRY: i32 = 1 << 3;
pub const TAG_SCENE_COMPOSITOR: i32 = 1 << 4;
pub const TAG_SCENE_SEQUENCER: i32 = 1 << 5;
pub const TAG_SCENE_AUDIO: i32 = 1 << 6;
pub const TAG_COLLECTION_CHILDREN_HIERARCHY: i32 = 1 << 7;
pub const TAG_COLLECTION_PROPERTIES: i32 = 1 << 8;
pub const TAG_SCENE_AUDIO_CACHE: i32 = 1 << 9;
pub const TAG_COMPLETE: i32 = TAG_ANIMATION
    | TAG_PARAMETERS
    | TAG_TRANSFORM
    | TAG_GEOMETRY
    | TAG_SCENE_COMPOSITOR
    | TAG_SCENE_SEQUENCER
    | TAG_SCENE_AUDIO
    | TAG_COLLECTION_PROPERTIES
    | TAG_SCENE_AUDIO_CACHE;

// Linked states (deg_node_id.hh).
pub const DEG_ID_LINKED_INDIRECTLY: i32 = 0;
pub const DEG_ID_LINKED_VIA_SET: i32 = 1;
pub const DEG_ID_LINKED_DIRECTLY: i32 = 2;

// Collection flags (DNA_collection_types.h).
pub const COLLECTION_HIDE_VIEWPORT: i32 = 1 << 0;
pub const COLLECTION_HIDE_RENDER: i32 = 1 << 3;

#[derive(Clone, Debug, Default)]
pub struct BuilderMap {
    tags: HashMap<u64, i32>,
}
impl BuilderMap {
    pub fn check_is_built(&self, id: u64, tag: i32) -> bool {
        (self.tags.get(&id).copied().unwrap_or(0) & tag) == tag
    }
    pub fn tag_built(&mut self, id: u64, tag: i32) {
        *self.tags.entry(id).or_insert(0) |= tag;
    }
    pub fn check_is_built_and_tag(&mut self, id: u64, tag: i32) -> bool {
        let entry = self.tags.entry(id).or_insert(0);
        let result = (*entry & tag) == tag;
        *entry |= tag;
        result
    }
    pub fn get_ids(&self) -> HashSet<u64> {
        self.tags.keys().copied().collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}

#[derive(Clone, Debug, Default)]
pub struct IdInfo {
    pub id_cow: Option<u64>,
    pub previously_visible_components_mask: u64,
    pub previous_eval_flags: u32,
    pub previous_customdata_masks: CustomDataMeshMasks,
}

/// Datablock descriptor: everything the builder branches on.
#[derive(Clone, Debug, Default)]
pub struct IdDesc {
    pub id: u64,
    pub session_uid: u32,
    /// Two-letter DNA type code ("OB", "ME", "NT", ...).
    pub id_type: String,
    pub name: String,
    pub has_animdata: bool,
    pub has_drivers: bool,
    pub has_id_properties: bool,
    /// IDs referenced from ID properties.
    pub id_property_refs: Vec<u64>,
    /// Generic child IDs (nodetree inputs, materials, ...).
    pub child_ids: Vec<u64>,
    // Object-specific.
    pub object_type: String,
    pub data_id: Option<u64>,
    pub parent_id: Option<u64>,
    pub modifiers: Vec<String>,
    pub has_constraints: bool,
    pub has_pointcache: bool,
    pub particle_system_count: usize,
    pub material_ids: Vec<u64>,
    pub instance_collection: Option<u64>,
    pub light_linking_collection: Option<u64>,
    pub is_instancer: bool,
    // Collection-specific.
    pub collection_flag: i32,
    pub collection_objects: Vec<u64>,
    pub collection_children: Vec<u64>,
    // Scene-specific.
    pub camera_id: Option<u64>,
    pub world_id: Option<u64>,
    pub has_rigidbody_world: bool,
    pub speaker_objects: Vec<u64>,
    /// Driver target IDs.
    pub driver_target_ids: Vec<u64>,
    pub nla_strip_action_ids: Vec<u64>,
    pub animated_image_ids: Vec<u64>,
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
    pub pinned: bool,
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
    pub is_visible_on_build: bool,
    pub is_collection_fully_expanded: bool,
    pub visible_components_mask: u64,
    pub eval_flags: u32,
    pub customdata_masks: CustomDataMeshMasks,
    pub previously_visible_components_mask: u64,
    pub previous_eval_flags: u32,
    pub previous_customdata_masks: CustomDataMeshMasks,
    pub components: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersistentOperationKey {
    pub id_orig: u64,
    pub component_type: String,
    pub component_name: String,
    pub opcode: String,
    pub name: String,
    pub name_tag: i32,
}

pub struct DepsgraphNodeBuilder {
    pub main_id: u64,
    pub registry: HashMap<u64, IdDesc>,
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<ComponentNode>,
    pub operations: Vec<OperationNode>,
    pub entry_tags: Vec<usize>,
    pub has_time_source: bool,
    pub mode_is_render: bool,
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub view_layer_index: i32,
    pub is_parent_collection_visible: bool,
    pub id_info: HashMap<u32, IdInfo>,
    pub built_map: BuilderMap,
    pub saved_entry_tags: Vec<PersistentOperationKey>,
    pub needs_update_operations: Vec<PersistentOperationKey>,
    pub build_log: Vec<String>,
    next_cow_id: u64,
    /// Recursion guard for cyclic descriptor references.
    in_progress: HashSet<(String, u64)>,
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
            registry: HashMap::new(),
            id_nodes: Vec::new(),
            components: Vec::new(),
            operations: Vec::new(),
            entry_tags: Vec::new(),
            has_time_source: false,
            mode_is_render: false,
            scene: None,
            view_layer: None,
            view_layer_index: -1,
            is_parent_collection_visible: true,
            id_info: HashMap::new(),
            built_map: BuilderMap::default(),
            saved_entry_tags: Vec::new(),
            needs_update_operations: Vec::new(),
            build_log: Vec::new(),
            next_cow_id: 1_000_000,
            in_progress: HashSet::new(),
        }
    }

    pub fn register(&mut self, desc: IdDesc) {
        self.registry.insert(desc.id, desc);
    }
    fn desc(&self, id: u64) -> Option<IdDesc> {
        self.registry.get(&id).cloned()
    }
    fn children_of(&self, id: u64) -> Vec<u64> {
        self.registry.get(&id).map(|d| d.child_ids.clone()).unwrap_or_default()
    }
    /// Log a build step; returns false for unknown IDs so callers
    /// bail out like the upstream null checks.
    fn begin_step(&mut self, what: &str, id: u64) -> bool {
        match self.registry.get(&id) {
            Some(desc) => {
                self.build_log.push(format!("{what}:{}", desc.name));
                true
            }
            None => false,
        }
    }

    // ---- Node creation ----

    pub fn find_id_node(&self, id: u64) -> Option<usize> {
        self.id_nodes.iter().position(|n| n.id_orig == id)
    }

    pub fn add_id_node(&mut self, id: u64) -> Option<usize> {
        if let Some(existing) = self.find_id_node(id) {
            return Some(existing);
        }
        let desc = self.desc(id)?;
        assert_ne!(desc.session_uid, 0, "session_uid must be set");
        let (mut id_cow, prev_mask, prev_flags, prev_masks) =
            match self.id_info.get_mut(&desc.session_uid) {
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
        self.id_nodes.push(IdNode {
            id_orig: id,
            session_uid: desc.session_uid,
            id_cow,
            id_type: desc.id_type.clone(),
            linked_state: DEG_ID_LINKED_INDIRECTLY,
            has_base: false,
            is_visible_on_build: false,
            is_collection_fully_expanded: false,
            visible_components_mask: 0,
            eval_flags: 0,
            customdata_masks: CustomDataMeshMasks::default(),
            previously_visible_components_mask: prev_mask,
            previous_eval_flags: prev_flags,
            previous_customdata_masks: prev_masks,
            components: Vec::new(),
        });
        let index = self.id_nodes.len() - 1;
        // Copy-on-eval entry plus pinned visibility operation.
        self.ensure_operation(id, "COPY_ON_EVAL", "", "COPY_ON_EVAL", "", -1);
        let visibility = self.ensure_operation(id, "VISIBILITY", "", "VISIBILITY", "", -1);
        if let Some(op) = visibility {
            self.operations[op].pinned = true;
        }
        Some(index)
    }

    pub fn add_time_source(&mut self) {
        self.has_time_source = true;
    }

    pub fn find_component_node(&self, id: u64, comp_type: &str, comp_name: &str) -> Option<usize> {
        self.components
            .iter()
            .position(|c| c.owner_id == id && c.node_type == comp_type && c.name == comp_name)
    }

    pub fn add_component_node(&mut self, id: u64, comp_type: &str, comp_name: &str) -> Option<usize> {
        let id_node = self.add_id_node(id)?;
        if let Some(existing) = self.find_component_node(id, comp_type, comp_name) {
            return Some(existing);
        }
        self.components.push(ComponentNode {
            owner_id: id,
            node_type: comp_type.to_string(),
            name: comp_name.to_string(),
            operations: Vec::new(),
        });
        let index = self.components.len() - 1;
        self.id_nodes[id_node].components.push(index);
        Some(index)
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
        self.components[component].operations.iter().copied().find(|&op| {
            let node = &self.operations[op];
            node.opcode == opcode && node.name == name && node.name_tag == name_tag
        })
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

    /// Add an operation node. Duplicates are a builder bug upstream
    /// (assert); here the existing node is returned and logged.
    pub fn add_operation(
        &mut self,
        id: u64,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> Option<usize> {
        if let Some(existing) =
            self.find_operation_node(id, comp_type, comp_name, opcode, name, name_tag)
        {
            self.build_log.push(format!("duplicate operation {opcode} for id {id}"));
            return Some(existing);
        }
        let component = self.add_component_node(id, comp_type, comp_name)?;
        self.operations.push(OperationNode {
            component,
            opcode: opcode.to_string(),
            name: name.to_string(),
            name_tag,
            is_entry: false,
            is_exit: false,
            needs_update: false,
            pinned: false,
        });
        let index = self.operations.len() - 1;
        self.components[component].operations.push(index);
        Some(index)
    }

    pub fn ensure_operation(
        &mut self,
        id: u64,
        comp_type: &str,
        comp_name: &str,
        opcode: &str,
        name: &str,
        name_tag: i32,
    ) -> Option<usize> {
        if let Some(existing) =
            self.find_operation_node(id, comp_type, comp_name, opcode, name, name_tag)
        {
            return Some(existing);
        }
        self.add_operation(id, comp_type, comp_name, opcode, name, name_tag)
    }

    pub fn get_cow_id(&self, id_orig: u64) -> Option<u64> {
        self.find_id_node(id_orig).and_then(|i| self.id_nodes[i].id_cow)
    }
    pub fn ensure_cow_id(&mut self, id_orig: u64) -> Option<u64> {
        if let Some(cow) = self.get_cow_id(id_orig) {
            return Some(cow);
        }
        let node = self.add_id_node(id_orig)?;
        self.id_nodes[node].id_cow
    }

    // ---- Build lifecycle ----

    fn persistent_key(&self, op: usize) -> PersistentOperationKey {
        let node = &self.operations[op];
        let component = &self.components[node.component];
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
        for node in &self.id_nodes {
            self.id_info.insert(
                node.session_uid,
                IdInfo {
                    id_cow: node.id_cow,
                    previously_visible_components_mask: node.visible_components_mask,
                    previous_eval_flags: node.eval_flags,
                    previous_customdata_masks: node.customdata_masks,
                },
            );
        }
        self.saved_entry_tags = self.entry_tags.iter().map(|&op| self.persistent_key(op)).collect();
        self.needs_update_operations = self
            .operations
            .iter()
            .enumerate()
            .filter(|(_, op)| op.needs_update)
            .map(|(i, _)| self.persistent_key(i))
            .collect();
        self.id_nodes.clear();
        self.components.clear();
        self.operations.clear();
        self.entry_tags.clear();
        self.built_map = BuilderMap::default();
        self.has_time_source = false;
    }

    pub fn end_build(&mut self) {
        self.tag_previously_tagged_nodes();
        self.update_invalid_cow_pointers();
    }

    pub fn tag_previously_tagged_nodes(&mut self) {
        for key in self.saved_entry_tags.clone() {
            if let Some(op) = self.find_operation_node(
                key.id_orig,
                &key.component_type,
                &key.component_name,
                &key.opcode,
                &key.name,
                key.name_tag,
            ) {
                self.entry_tags.push(op);
                self.operations[op].needs_update = true;
            }
        }
        for key in self.needs_update_operations.clone() {
            if let Some(op) = self.find_operation_node(
                key.id_orig,
                &key.component_type,
                &key.component_name,
                &key.opcode,
                &key.name,
                key.name_tag,
            ) {
                self.operations[op].needs_update = true;
            }
        }
    }

    /// COW pointers of IDs no longer in the graph are invalid.
    pub fn update_invalid_cow_pointers(&mut self) -> Vec<u64> {
        let live: HashSet<u32> = self.id_nodes.iter().map(|n| n.session_uid).collect();
        let mut invalid = Vec::new();
        self.id_info.retain(|uid, info| {
            if live.contains(uid) {
                true
            } else {
                if let Some(cow) = info.id_cow {
                    invalid.push(cow);
                }
                false
            }
        });
        invalid
    }

    /// Whether an evaluated ID's pointers need flushing: it points
    /// at an evaluated ID that no longer exists, or at an original
    /// that now has an evaluated version.
    pub fn foreach_id_cow_detect_need_for_update(
        &self,
        referenced_ids: &[u64],
        referenced_are_evaluated: &[bool],
    ) -> bool {
        for (&referenced, &is_eval) in referenced_ids.iter().zip(referenced_are_evaluated) {
            if is_eval {
                let exists = self.id_nodes.iter().any(|n| n.id_cow == Some(referenced));
                if !exists {
                    return true;
                }
            } else if self.get_cow_id(referenced).is_some() {
                return true;
            }
        }
        false
    }

    pub fn get_built_ids(&self) -> HashSet<u64> {
        self.built_map.get_ids()
    }

    // ---- Dispatch ----

    pub fn build_id(&mut self, id: u64, force_be_visible: bool) {
        let Some(desc) = self.desc(id) else { return };
        match desc.id_type.as_str() {
            "AC" => self.build_action(id),
            "AR" => self.build_armature(id),
            "CA" => self.build_camera(id),
            "GR" => self.build_collection(None, id),
            "OB" => self.build_object(-1, id, DEG_ID_LINKED_INDIRECTLY, force_be_visible),
            "KE" => self.build_shapekeys(id),
            "LA" => self.build_light(id),
            "LP" => self.build_lightprobe(id),
            "NT" => self.build_nodetree(id),
            "MA" => self.build_material(id),
            "TE" => self.build_texture(id),
            "IM" => self.build_image(id),
            "WO" => self.build_world(id),
            "MSK" => self.build_mask(id),
            "LS" => self.build_freestyle_linestyle(id),
            "MC" => self.build_movieclip(id),
            "ME" | "MB" | "CU" | "LT" | "GD" | "CV" | "PT" | "VO" | "GP" => {
                self.build_object_data_geometry_datablock(id)
            }
            "SPK" => self.build_speaker(id),
            "SO" => self.build_sound(id),
            "TXT" => {} // Not part of the dependency graph.
            "CF" => self.build_cachefile(id),
            "SCE" => self.build_scene_parameters(id),
            "PA" => self.build_particle_settings(id),
            "VF" => self.build_vfont(id),
            "OV" => self.build_dynamic_override(id),
            _ => self.build_generic_id(id),
        }
    }

    pub fn build_idproperties(&mut self, id: u64) {
        let refs = self
            .registry
            .get(&id)
            .map(|d| d.id_property_refs.clone())
            .unwrap_or_default();
        for referenced in refs {
            self.build_id(referenced, false);
        }
    }

    pub fn build_parameters(&mut self, id: u64) {
        if !self.begin_step("build_parameters", id) {
            return;
        }
        self.add_id_node(id);
        for opcode in ["PARAMETERS_ENTRY", "PARAMETERS_EVAL", "PARAMETERS_EXIT"] {
            self.ensure_operation(id, "PARAMETERS", "", opcode, "", -1);
        }
    }

    pub fn build_animdata(&mut self, id: u64) {
        if !self.begin_step("build_animdata", id) {
            return;
        }
        let Some(desc) = self.desc(id) else { return };
        if desc.id_type == "SCE"
            && self.built_map.check_is_built_and_tag(id, TAG_ANIMATION)
        {
            return;
        }
        self.add_id_node(id);
        if desc.has_animdata {
            for opcode in ["ANIMATION_ENTRY", "ANIMATION_EVAL", "ANIMATION_EXIT"] {
                self.ensure_operation(id, "ANIMATION", "", opcode, "", -1);
            }
        }
        for action in desc.nla_strip_action_ids.clone() {
            self.build_action(action);
        }
        for image in desc.animated_image_ids.clone() {
            self.build_animation_images(image);
        }
        self.build_drivers_and_dynamic_overrides(id);
    }

    pub fn build_drivers_and_dynamic_overrides(&mut self, id: u64) {
        if !self.begin_step("build_drivers_and_dynamic_overrides", id) {
            return;
        }
        let Some(desc) = self.desc(id) else { return };
        if desc.has_drivers {
            self.ensure_operation(id, "PARAMETERS", "", "DRIVER_UNSHARE", "", -1);
            for (index, target) in desc.driver_target_ids.iter().enumerate() {
                self.build_driver(id, index as i32, *target);
            }
        }
    }

    pub fn build_driver(&mut self, id: u64, driver_index: i32, target_id: u64) {
        self.ensure_operation(id, "PARAMETERS", "", "DRIVER", "", driver_index);
        self.build_driver_variables(target_id);
    }

    pub fn build_driver_variables(&mut self, target_id: u64) {
        // The variable reads a property of the target datablock.
        self.build_rna_path_id_property(target_id, "");
    }

    pub fn build_driver_scene_camera_variable(&mut self, scene: u64, camera_path: &str) {
        if let Some(camera) = self.registry.get(&scene).and_then(|d| d.camera_id) {
            self.build_rna_path_id_property(camera, camera_path);
        }
    }

    pub fn build_rna_path_id_property(&mut self, target_id: u64, rna_path: &str) {
        // Upstream: empty path returns, and only ID (custom) properties
        // affect the parameters/bone ID_PROPERTY node
        // (rna_prop_affects_parameters_node: RNA_property_is_idprop,
        // NodesModifier excluded -- not modelled here). A regular RNA
        // property such as a pose bone's `.location` creates no such
        // operation. A custom property is a trailing `["name"]` segment,
        // and the operation name is that property identifier.
        if rna_path.is_empty() {
            return;
        }
        if let Some(rest) = rna_path.strip_prefix("pose.bones[\"") {
            // Bone custom properties live in the bone component.
            let Some((bone, after_bone)) = rest.split_once("\"]") else {
                return;
            };
            let Some(prop) = after_bone
                .strip_prefix("[\"")
                .and_then(|rest| rest.strip_suffix("\"]"))
            else {
                return;
            };
            if bone.is_empty() || prop.is_empty() || prop.contains('"') {
                return;
            }
            self.build_id(target_id, false);
            self.ensure_operation(target_id, "BONE", bone, "ID_PROPERTY", prop, -1);
            return;
        }
        // ID-level `["name"]` or sub-struct `...["name"]` custom property;
        // a lone collection index (e.g. `modifiers["Subdiv"]`) resolves
        // to a struct, not a property, upstream.
        if !rna_path.starts_with("[\"") && !rna_path.contains("\"][\"") {
            return;
        }
        let Some(prop) = rna_path
            .strip_suffix("\"]")
            .and_then(|rest| rest.rsplit("[\"").next())
        else {
            return;
        };
        if prop.is_empty() || prop.contains('"') {
            return;
        }
        self.build_id(target_id, false);
        self.ensure_operation(target_id, "PARAMETERS", "", "ID_PROPERTY", prop, -1);
    }

    pub fn build_dynamic_property_override_rule(&mut self, id: u64, rule_index: i32, target_id: u64) {
        self.ensure_operation(id, "PARAMETERS", "", "DRIVER", "", rule_index);
        self.build_rna_path_id_property(target_id, "");
    }

    pub fn build_dynamic_override(&mut self, id: u64) {
        if !self.begin_step("build_dynamic_override", id) {
            return;
        }
        self.build_animdata(id);
        self.build_idproperties(id);
        self.build_parameters(id);
        for child in self.children_of(id) {
            self.build_id(child, false);
        }
    }

    // ---- Collection / object ----

    pub fn build_collection(&mut self, from_layer_collection: Option<u64>, collection: u64) {
        if !self.begin_step("build_collection", collection) {
            return;
        }
        let Some(desc) = self.desc(collection) else { return };
        let visibility_flag = if self.mode_is_render {
            COLLECTION_HIDE_RENDER
        } else {
            COLLECTION_HIDE_VIEWPORT
        };
        let is_restricted = desc.collection_flag & visibility_flag != 0;
        let is_visible = !is_restricted && self.is_parent_collection_visible;
        let already = self.built_map.check_is_built_and_tag(collection, TAG_COMPLETE);
        if already {
            let node = self.find_id_node(collection);
            let needs_reexpand = node.is_some_and(|i| {
                (is_visible
                    && !self.id_nodes[i].is_visible_on_build
                    && self.id_nodes[i].is_collection_fully_expanded)
                    || (from_layer_collection.is_none()
                        && !self.id_nodes[i].is_collection_fully_expanded)
            });
            if !needs_reexpand {
                return;
            }
            if let Some(i) = node {
                self.id_nodes[i].is_visible_on_build = is_visible;
            }
        } else {
            let node = self.add_id_node(collection);
            if let Some(i) = node {
                self.id_nodes[i].is_visible_on_build = is_visible;
            }
            self.ensure_operation(collection, "HIERARCHY", "", "HIERARCHY", "", -1);
            self.build_idproperties(collection);
            self.build_parameters(collection);
            self.ensure_operation(collection, "GEOMETRY", "", "GEOMETRY_EVAL_DONE", "", -1);
        }
        if from_layer_collection.is_some() {
            return; // View-layer builder recurses instead.
        }
        let parent_visible = self.is_parent_collection_visible;
        self.is_parent_collection_visible = is_visible;
        for object in desc.collection_objects.clone() {
            self.build_object(-1, object, DEG_ID_LINKED_INDIRECTLY, is_visible);
        }
        for child in desc.collection_children.clone() {
            self.build_collection(None, child);
        }
        self.is_parent_collection_visible = parent_visible;
        if let Some(i) = self.find_id_node(collection) {
            self.id_nodes[i].is_collection_fully_expanded = true;
        }
    }

    pub fn build_object(
        &mut self,
        base_index: i32,
        object: u64,
        linked_state: i32,
        is_visible: bool,
    ) {
        if !self.begin_step("build_object", object) {
            return;
        }
        let Some(desc) = self.desc(object) else { return };
        let node = self.add_id_node(object);
        if let Some(i) = node {
            // Linked state only ever upgrades.
            if linked_state > self.id_nodes[i].linked_state {
                self.id_nodes[i].linked_state = linked_state;
            }
            if base_index >= 0 {
                self.id_nodes[i].has_base = true;
            }
            self.id_nodes[i].is_visible_on_build = is_visible;
        }
        if self.built_map.check_is_built_and_tag(object, TAG_COMPLETE) {
            // Already built: visibility/linked state were accumulated
            // above; instance collection still needs a revisit.
            self.build_object_instance_collection(object, is_visible);
            return;
        }
        self.ensure_operation(object, "HIERARCHY", "", "HIERARCHY", "", -1);
        if desc.is_instancer {
            self.ensure_operation(object, "INSTANCING", "", "INSTANCER", "", -1);
            self.ensure_operation(object, "INSTANCING", "", "INSTANCE", "", -1);
            self.ensure_operation(object, "INSTANCING", "", "INSTANCE_GEOMETRY", "", -1);
        }
        self.ensure_operation(
            object,
            "SYNCHRONIZATION",
            "",
            "SYNCHRONIZE_TO_ORIGINAL",
            "",
            -1,
        );
        self.build_animdata(object);
        self.build_idproperties(object);
        self.build_parameters(object);
        self.build_object_from_layer(base_index, object, linked_state);
        self.build_object_transform(object);
        self.build_object_data(object);
        self.build_object_modifiers(object);
        self.build_object_shading(object);
        self.build_object_light_linking(object);
        self.build_particle_systems(object, is_visible);
        if desc.instance_collection.is_some() {
            self.build_object_instance_collection(object, is_visible);
        }
        if let Some(parent) = desc.parent_id {
            self.build_object(-1, parent, DEG_ID_LINKED_INDIRECTLY, is_visible);
        }
    }

    pub fn build_object_from_layer(&mut self, base_index: i32, object: u64, _linked_state: i32) {
        self.ensure_operation(
            object,
            "OBJECT_FROM_LAYER",
            "",
            "OBJECT_FROM_LAYER_ENTRY",
            "",
            base_index,
        );
        self.build_object_flags(base_index, object);
        self.ensure_operation(
            object,
            "OBJECT_FROM_LAYER",
            "",
            "OBJECT_FROM_LAYER_EXIT",
            "",
            base_index,
        );
    }

    pub fn build_object_flags(&mut self, base_index: i32, object: u64) {
        self.ensure_operation(object, "OBJECT_FROM_LAYER", "", "OBJECT_BASE_FLAGS", "", base_index);
    }

    pub fn build_object_instance_collection(&mut self, object: u64, _is_visible: bool) {
        if let Some(collection) = self.registry.get(&object).and_then(|d| d.instance_collection) {
            self.build_collection(None, collection);
        }
    }

    pub fn build_object_modifiers(&mut self, object: u64) {
        if !self.begin_step("build_object_modifiers", object) {
            return;
        }
        let Some(desc) = self.desc(object) else { return };
        if desc.modifiers.is_empty() {
            return;
        }
        self.ensure_operation(object, "GEOMETRY", "", "VISIBILITY", "", -1);
        for (index, modifier) in desc.modifiers.iter().enumerate() {
            self.ensure_operation(object, "GEOMETRY", "", "MODIFIER", modifier, index as i32);
        }
    }

    pub fn build_object_data(&mut self, object: u64) {
        if !self.begin_step("build_object_data", object) {
            return;
        }
        let Some(desc) = self.desc(object) else { return };
        match desc.object_type.as_str() {
            "EMPTY" => self.build_empty_object(object),
            "CAMERA" => self.build_object_data_camera(object),
            "LIGHT" => self.build_object_data_light(object),
            "LIGHT_PROBE" => self.build_object_data_lightprobe(object),
            "SPEAKER" => self.build_object_data_speaker(object),
            "ARMATURE" => {
                if let Some(data) = desc.data_id {
                    self.build_armature(data);
                }
                self.build_rig(object);
            }
            "GREASE_PENCIL" => self.build_object_data_geometry(object),
            _ => self.build_object_data_geometry(object),
        }
        for material in desc.material_ids.clone() {
            self.build_material(material);
        }
    }

    pub fn build_object_data_camera(&mut self, object: u64) {
        if let Some(data) = self.registry.get(&object).and_then(|d| d.data_id) {
            self.build_camera(data);
        }
    }
    pub fn build_object_data_light(&mut self, object: u64) {
        if let Some(data) = self.registry.get(&object).and_then(|d| d.data_id) {
            self.build_light(data);
        }
    }
    pub fn build_object_data_lightprobe(&mut self, object: u64) {
        self.ensure_operation(object, "PARAMETERS", "", "LIGHT_PROBE_EVAL", "", -1);
        if let Some(data) = self.registry.get(&object).and_then(|d| d.data_id) {
            self.build_lightprobe(data);
        }
    }
    pub fn build_object_data_speaker(&mut self, object: u64) {
        self.ensure_operation(object, "AUDIO", "", "SPEAKER_EVAL", "", -1);
        if let Some(data) = self.registry.get(&object).and_then(|d| d.data_id) {
            self.build_speaker(data);
        }
    }

    pub fn build_object_transform(&mut self, object: u64) {
        if !self.begin_step("build_object_transform", object) {
            return;
        }
        for opcode in [
            "TRANSFORM_INIT",
            "TRANSFORM_LOCAL",
            "TRANSFORM_PARENT",
            "TRANSFORM_EVAL",
            "TRANSFORM_SIMULATION_INIT",
            "TRANSFORM_FINAL",
        ] {
            self.ensure_operation(object, "TRANSFORM", "", opcode, "", -1);
        }
        let has_constraints = self
            .registry
            .get(&object)
            .is_some_and(|d| d.has_constraints);
        if has_constraints {
            self.build_object_constraints(object);
        }
    }

    pub fn build_object_light_linking(&mut self, object: u64) {
        let collection = self
            .registry
            .get(&object)
            .and_then(|d| d.light_linking_collection);
        if let Some(collection) = collection {
            self.ensure_operation(object, "SHADING", "", "LIGHT_LINKING_UPDATE", "", -1);
            self.build_light_linking_collection(collection);
        }
    }

    pub fn build_light_linking_collection(&mut self, collection: u64) {
        self.ensure_operation(collection, "PARAMETERS", "", "LIGHT_LINKING_UPDATE", "", -1);
        self.build_collection(None, collection);
    }

    // ---- Rig (detailed construction in the rig file port) ----

    pub fn build_rig(&mut self, object: u64) {
        if !self.begin_step("build_rig", object) {
            return;
        }
        for opcode in ["POSE_INIT", "POSE_INIT_IK", "POSE_CLEANUP", "POSE_DONE"] {
            self.ensure_operation(object, "EVAL_POSE", "", opcode, "", -1);
        }
    }

    pub fn build_armature_bones(&mut self, armature: u64, bone_names: &[String]) {
        for bone in bone_names {
            self.ensure_operation(armature, "PARAMETERS", bone, "PARAMETERS_EVAL", "", -1);
        }
        self.build_idproperties(armature);
    }

    pub fn build_armature_bone_collections(&mut self, armature: u64, collections: &[String]) {
        for collection in collections {
            self.ensure_operation(armature, "PARAMETERS", collection, "PARAMETERS_EVAL", "", -1);
        }
        self.build_idproperties(armature);
    }

    // ---- Geometry ----

    pub fn build_object_data_geometry(&mut self, object: u64) {
        if !self.begin_step("build_object_data_geometry", object) {
            return;
        }
        self.ensure_operation(object, "GEOMETRY", "", "GEOMETRY_EVAL_INIT", "", -1);
        self.ensure_operation(object, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1);
        self.ensure_operation(object, "BATCH_CACHE", "", "GEOMETRY_SELECT_UPDATE", "", -1);
        self.build_dimensions(object);
        let desc = self.desc(object);
        if let Some(desc) = desc {
            if desc.has_pointcache {
                self.build_object_pointcache(object);
            }
            for material in desc.material_ids.clone() {
                self.build_material(material);
            }
            if let Some(data) = desc.data_id {
                self.build_object_data_geometry_datablock(data);
            }
        }
    }

    pub fn build_object_data_geometry_datablock(&mut self, datablock: u64) {
        if !self.begin_step("build_object_data_geometry_datablock", datablock) {
            return;
        }
        if self.built_map.check_is_built_and_tag(datablock, TAG_COMPLETE) {
            return;
        }
        self.add_id_node(datablock);
        self.build_animdata(datablock);
        self.build_idproperties(datablock);
        self.build_parameters(datablock);
        self.ensure_operation(datablock, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1);
        self.ensure_operation(datablock, "GEOMETRY", "", "GEOMETRY_EVAL_DONE", "", -1);
        self.ensure_operation(datablock, "BATCH_CACHE", "", "GEOMETRY_SELECT_UPDATE", "", -1);
        self.ensure_operation(datablock, "SHADING", "", "SHADING", "", -1);
        for child in self.children_of(datablock) {
            self.build_id(child, false);
        }
    }

    // ---- Node trees / materials ----

    pub fn build_nodetree(&mut self, nodetree: u64) {
        if !self.begin_step("build_nodetree", nodetree) {
            return;
        }
        if self.built_map.check_is_built_and_tag(nodetree, TAG_COMPLETE) {
            return;
        }
        self.add_id_node(nodetree);
        self.build_animdata(nodetree);
        self.build_idproperties(nodetree);
        self.build_parameters(nodetree);
        self.ensure_operation(nodetree, "NTREE_OUTPUT", "", "NTREE_OUTPUT", "", -1);
        self.ensure_operation(
            nodetree,
            "NTREE_GEOMETRY_PREPROCESS",
            "",
            "NTREE_GEOMETRY_PREPROCESS",
            "",
            -1,
        );
        for child in self.children_of(nodetree) {
            self.build_nodetree_socket(child);
        }
    }

    pub fn build_nodetree_socket(&mut self, referenced_id: u64) {
        self.build_id(referenced_id, false);
        self.build_idproperties(referenced_id);
    }

    pub fn build_materials(&mut self, materials: &[u64]) {
        for &material in materials {
            self.build_material(material);
        }
    }

    // ---- Particles / rigid body ----

    pub fn build_particle_systems(&mut self, object: u64, is_visible: bool) {
        let count = self
            .registry
            .get(&object)
            .map(|d| d.particle_system_count)
            .unwrap_or(0);
        for index in 0..count {
            let name = format!("particle_system_{index}");
            self.add_component_node(object, "PARTICLE_SYSTEM", &name);
            for opcode in ["PARTICLE_SYSTEM_INIT", "PARTICLE_SYSTEM_EVAL", "PARTICLE_SYSTEM_DONE"] {
                self.ensure_operation(object, "PARTICLE_SYSTEM", &name, opcode, "", index as i32);
            }
        }
        if is_visible {
            for child in self.children_of(object) {
                self.build_particle_settings(child);
            }
        }
    }

    pub fn build_particle_settings(&mut self, settings: u64) {
        if !self.begin_step("build_particle_settings", settings) {
            return;
        }
        self.add_id_node(settings);
        for opcode in [
            "PARTICLE_SETTINGS_INIT",
            "PARTICLE_SETTINGS_RESET",
            "PARTICLE_SETTINGS_EVAL",
        ] {
            self.ensure_operation(settings, "PARTICLE_SETTINGS", "", opcode, "", -1);
        }
        self.build_animdata(settings);
        self.build_parameters(settings);
        for child in self.children_of(settings) {
            self.build_texture(child);
        }
    }

    pub fn build_rigidbody(&mut self, scene: u64) {
        if !self.begin_step("build_rigidbody", scene) {
            return;
        }
        for opcode in ["RIGIDBODY_REBUILD", "RIGIDBODY_SIM", "RIGIDBODY_TRANSFORM_COPY"] {
            self.ensure_operation(scene, "TRANSFORM", "", opcode, "", -1);
        }
        for child in self.children_of(scene) {
            self.build_object(-1, child, DEG_ID_LINKED_INDIRECTLY, true);
        }
    }

    // ---- Scene audio / speakers (scene file builds the rest) ----

    pub fn build_scene_parameters(&mut self, scene: u64) {
        if !self.begin_step("build_scene_parameters", scene) {
            return;
        }
        if self.built_map.check_is_built_and_tag(scene, TAG_PARAMETERS) {
            return;
        }
        self.build_parameters(scene);
        self.build_idproperties(scene);
        self.ensure_operation(scene, "SCENE", "", "SCENE_EVAL", "", -1);
    }

    pub fn build_scene_audio(&mut self, scene: u64) {
        if !self.begin_step("build_scene_audio", scene) {
            return;
        }
        if self.built_map.check_is_built_and_tag(scene, TAG_SCENE_AUDIO) {
            return;
        }
        for opcode in ["AUDIO_ENTRY", "SOUND_EVAL", "AUDIO_VOLUME"] {
            self.ensure_operation(scene, "AUDIO", "", opcode, "", -1);
        }
        self.build_scene_audio_cache(scene);
    }

    pub fn build_scene_speakers(&mut self, scene: u64) {
        let speakers = self
            .registry
            .get(&scene)
            .map(|d| d.speaker_objects.clone())
            .unwrap_or_default();
        for speaker in speakers {
            self.build_object(-1, speaker, DEG_ID_LINKED_INDIRECTLY, true);
        }
    }

    // ---- Walk callbacks ----

    /// Modifier/constraint ID references: objects are built as
    /// indirectly linked, everything else through dispatch.
    pub fn walk_reference(&mut self, referenced: u64, is_object: bool) {
        if is_object {
            self.build_object(-1, referenced, DEG_ID_LINKED_INDIRECTLY, false);
        } else {
            self.build_id(referenced, false);
        }
    }

    pub fn build_generic_id(&mut self, id: u64) {
        if !self.begin_step("build_generic_id", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_action(&mut self, id: u64) {
        if !self.begin_step("build_action", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "ANIMATION", "", "ANIMATION_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_parameters(id);
    }

    pub fn build_animation_images(&mut self, id: u64) {
        if !self.begin_step("build_animation_images", id) { return; }
        self.ensure_operation(id, "IMAGE_ANIMATION", "", "IMAGE_ANIMATION", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_dimensions(&mut self, id: u64) {
        if !self.begin_step("build_dimensions", id) { return; }
        self.ensure_operation(id, "PARAMETERS", "", "DIMENSIONS", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_world(&mut self, id: u64) {
        if !self.begin_step("build_world", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "SHADING", "", "WORLD_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_nodetree(child); }
    }

    pub fn build_shapekeys(&mut self, id: u64) {
        if !self.begin_step("build_shapekeys", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "GEOMETRY", "", "GEOMETRY_SHAPEKEY", "", -1);
        self.ensure_operation(id, "PARAMETERS", "", "PARAMETERS_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_empty_object(&mut self, id: u64) {
        if !self.begin_step("build_empty_object", id) { return; }
        self.ensure_operation(id, "GEOMETRY", "", "GEOMETRY_EVAL_INIT", "", -1);
        self.ensure_operation(id, "GEOMETRY", "", "GEOMETRY_EVAL", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_armature(&mut self, id: u64) {
        if !self.begin_step("build_armature", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "ARMATURE", "", "ARMATURE_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_camera(&mut self, id: u64) {
        if !self.begin_step("build_camera", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_light(&mut self, id: u64) {
        if !self.begin_step("build_light", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "SHADING", "", "LIGHT_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_nodetree(child); }
    }

    pub fn build_material(&mut self, id: u64) {
        if !self.begin_step("build_material", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "SHADING", "", "MATERIAL_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_nodetree(child); }
    }

    pub fn build_texture(&mut self, id: u64) {
        if !self.begin_step("build_texture", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "GENERIC_DATABLOCK", "", "GENERIC_DATABLOCK_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_image(child); }
        for child in self.children_of(id) { self.build_nodetree(child); }
    }

    pub fn build_image(&mut self, id: u64) {
        if !self.begin_step("build_image", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "GENERIC_DATABLOCK", "", "GENERIC_DATABLOCK_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_parameters(id);
    }

    pub fn build_cachefile(&mut self, id: u64) {
        if !self.begin_step("build_cachefile", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "CACHE", "", "FILE_CACHE_UPDATE", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_mask(&mut self, id: u64) {
        if !self.begin_step("build_mask", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "ANIMATION", "", "MASK_ANIMATION", "", -1);
        self.ensure_operation(id, "PARAMETERS", "", "MASK_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_freestyle_linestyle(&mut self, id: u64) {
        if !self.begin_step("build_freestyle_linestyle", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_nodetree(child); }
    }

    pub fn build_movieclip(&mut self, id: u64) {
        if !self.begin_step("build_movieclip", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "PARAMETERS", "", "MOVIECLIP_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_lightprobe(&mut self, id: u64) {
        if !self.begin_step("build_lightprobe", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "PARAMETERS", "", "LIGHT_PROBE_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_speaker(&mut self, id: u64) {
        if !self.begin_step("build_speaker", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "AUDIO", "", "SPEAKER_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        for child in self.children_of(id) { self.build_sound(child); }
    }

    pub fn build_sound(&mut self, id: u64) {
        if !self.begin_step("build_sound", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.ensure_operation(id, "AUDIO", "", "SOUND_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    pub fn build_vfont(&mut self, id: u64) {
        if !self.begin_step("build_vfont", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_COMPLETE) { return; }
        self.build_idproperties(id);
        self.build_parameters(id);
    }

    pub fn build_scene_sequencer(&mut self, id: u64) {
        if !self.begin_step("build_scene_sequencer", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_SCENE_SEQUENCER) { return; }
        self.ensure_operation(id, "SEQUENCER", "", "SEQUENCES_EVAL", "", -1);
        self.build_idproperties(id);
        self.build_scene_audio(id);
    }

    pub fn build_scene_audio_cache(&mut self, id: u64) {
        if !self.begin_step("build_scene_audio_cache", id) { return; }
        if self.built_map.check_is_built_and_tag(id, TAG_SCENE_AUDIO_CACHE) { return; }
        self.ensure_operation(id, "CACHE", "", "AUDIO_CACHE_INVALIDATE", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_object_pointcache(&mut self, id: u64) {
        if !self.begin_step("build_object_pointcache", id) { return; }
        self.ensure_operation(id, "POINT_CACHE", "", "POINT_CACHE_RESET", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_object_constraints(&mut self, id: u64) {
        if !self.begin_step("build_object_constraints", id) { return; }
        self.ensure_operation(id, "TRANSFORM", "", "TRANSFORM_CONSTRAINTS", "", -1);
        self.build_idproperties(id);
    }

    pub fn build_object_shading(&mut self, id: u64) {
        if !self.begin_step("build_object_shading", id) { return; }
        self.ensure_operation(id, "SHADING", "", "SHADING", "", -1);
        self.ensure_operation(id, "SHADING", "", "SHADING_DONE", "", -1);
        self.build_idproperties(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desc(id: u64, id_type: &str, name: &str) -> IdDesc {
        IdDesc {
            id,
            session_uid: id as u32,
            id_type: id_type.into(),
            name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn add_id_node_creates_cow_and_visibility() {
        let mut b = DepsgraphNodeBuilder::new(1);
        b.register(desc(10, "OB", "Cube"));
        let node = b.add_id_node(10).unwrap();
        assert!(b.id_nodes[node].id_cow.is_some());
        assert!(b.has_operation_node(10, "COPY_ON_EVAL", "", "COPY_ON_EVAL", "", -1));
        let vis = b.find_operation_node(10, "VISIBILITY", "", "VISIBILITY", "", -1).unwrap();
        assert!(b.operations[vis].pinned);
        assert_eq!(b.add_id_node(10), Some(node));
    }

    #[test]
    fn dispatch_by_id_type() {
        let mut b = DepsgraphNodeBuilder::new(1);
        b.register(desc(1, "MA", "Mat"));
        b.register(desc(2, "ME", "Mesh"));
        b.register(desc(3, "TXT", "Text"));
        b.register(desc(4, "ZZ", "Unknown"));
        b.build_id(1, false);
        b.build_id(2, false);
        b.build_id(3, false);
        b.build_id(4, false);
        assert!(b.has_operation_node(1, "SHADING", "", "MATERIAL_UPDATE", "", -1));
        assert!(b.has_operation_node(2, "GEOMETRY", "", "GEOMETRY_EVAL_DONE", "", -1));
        assert!(b.find_id_node(3).is_none());
        assert!(b.build_log.iter().any(|l| l.starts_with("build_generic_id")));
    }

    #[test]
    fn build_object_full_pipeline() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let mut object = desc(10, "OB", "Cube");
        object.object_type = "MESH".into();
        object.data_id = Some(11);
        object.modifiers = vec!["Subdiv".into()];
        object.has_constraints = true;
        object.has_animdata = true;
        b.register(object);
        b.register(desc(11, "ME", "CubeMesh"));
        b.build_object(0, 10, DEG_ID_LINKED_DIRECTLY, true);
        for (comp, opcode) in [
            ("TRANSFORM", "TRANSFORM_INIT"),
            ("TRANSFORM", "TRANSFORM_CONSTRAINTS"),
            ("GEOMETRY", "MODIFIER"),
            ("ANIMATION", "ANIMATION_EVAL"),
            ("OBJECT_FROM_LAYER", "OBJECT_BASE_FLAGS"),
        ] {
            assert!(b.has_operation_node(10, comp, "", opcode, if opcode == "MODIFIER" { "Subdiv" } else { "" }, if opcode == "MODIFIER" || opcode == "OBJECT_BASE_FLAGS" { 0 } else { -1 }), "{comp}/{opcode}");
        }
        let node = b.find_id_node(10).unwrap();
        assert!(b.id_nodes[node].has_base);
        assert_eq!(b.id_nodes[node].linked_state, DEG_ID_LINKED_DIRECTLY);
        // Second build is guarded.
        let ops = b.operations.len();
        b.build_object(0, 10, DEG_ID_LINKED_DIRECTLY, true);
        assert_eq!(b.operations.len(), ops);
    }

    #[test]
    fn collection_recursion_and_visibility() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let mut collection = desc(20, "GR", "Collection");
        collection.collection_objects = vec![10];
        collection.collection_children = vec![21];
        b.register(collection);
        let mut child = desc(21, "GR", "Child");
        child.collection_flag = COLLECTION_HIDE_VIEWPORT;
        b.register(child);
        let mut object = desc(10, "OB", "Cube");
        object.object_type = "EMPTY".into();
        b.register(object);
        b.build_collection(None, 20);
        assert!(b.find_id_node(10).is_some());
        let child_node = b.find_id_node(21).unwrap();
        assert!(!b.id_nodes[child_node].is_visible_on_build);
        let node = b.find_id_node(20).unwrap();
        assert!(b.id_nodes[node].is_collection_fully_expanded);
    }

    #[test]
    fn rebuild_carries_tags_and_cow() {
        let mut b = DepsgraphNodeBuilder::new(1);
        b.register(desc(10, "OB", "Cube"));
        b.build_id(10, false);
        let cow = b.get_cow_id(10).unwrap();
        let op = b.find_operation_node(10, "TRANSFORM", "", "TRANSFORM_INIT", "", -1).unwrap();
        b.operations[op].needs_update = true;
        b.entry_tags.push(op);
        b.begin_build();
        assert!(b.id_nodes.is_empty());
        b.build_id(10, false);
        assert_eq!(b.get_cow_id(10), Some(cow));
        b.end_build();
        let op = b.find_operation_node(10, "TRANSFORM", "", "TRANSFORM_INIT", "", -1).unwrap();
        assert!(b.operations[op].needs_update);
        assert!(b.entry_tags.contains(&op));
    }

    #[test]
    fn driver_and_bone_rna_path() {
        let mut b = DepsgraphNodeBuilder::new(1);
        let mut object = desc(10, "OB", "Rig");
        object.object_type = "ARMATURE".into();
        b.register(object);
        // Test corrected: upstream only ID (custom) properties create an
        // ID_PROPERTY operation, named by the property identifier; a
        // regular RNA property like `.location` creates none.
        b.build_rna_path_id_property(10, "pose.bones[\"spine\"].location");
        assert!(!b.has_operation_node(10, "BONE", "spine", "ID_PROPERTY", "location", -1));
        b.build_rna_path_id_property(10, "pose.bones[\"spine\"][\"strength\"]");
        assert!(b.has_operation_node(10, "BONE", "spine", "ID_PROPERTY", "strength", -1));
    }
}
