//! Main relation builder: dispatch by ID type and per-datablock relation
//! wiring for objects, animation, drivers, geometry, shading, particles,
//! rigid bodies, node trees, sequencer/audio, and copy-on-eval ordering.
//!
//! Self-contained form: datablocks arrive as descriptors and relations
//! are recorded as key-to-key edges, so the control flow (once-only
//! tags, conditional relations, ordering) is the real logic while DNA,
//! RNA, BKE walks and node lookup are caller-supplied facts.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations.cc";
pub const ORIGINAL_LINES: usize = 4042;
pub const STATUS: &str =
    "written-partial: DNA/RNA/BKE traversal (modifier/constraint walks, RNA resolution, sequencer strip walk, physics relation caches) supplied as descriptors; relation wiring and dispatch implemented";

use std::collections::{HashMap, HashSet};

pub const RELATION_FLAG_CYCLIC: u32 = 1 << 0;
pub const RELATION_FLAG_NO_FLUSH: u32 = 1 << 1;
pub const RELATION_FLAG_FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
pub const RELATION_FLAG_GODMODE: u32 = 1 << 4;
pub const RELATION_CHECK_BEFORE_ADD: u32 = 1 << 5;
pub const OB_MESH: i32 = 1;
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_SURF: i32 = 3;
pub const OB_FONT: i32 = 4;
pub const OB_MBALL: i32 = 5;
pub const OB_EMPTY: i32 = 0;
pub const OB_CAMERA: i32 = 11;
pub const OB_LATTICE: i32 = 22;
pub const OB_ARMATURE: i32 = 25;
pub const PART_HAIR: i32 = 2;
pub const PSYS_HAIR_DYNAMICS: u32 = 1 << 2;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub id: u64,
    pub component: &'static str,
    pub subdata: String,
    pub operation: Option<&'static str>,
    pub operation_name: String,
    pub operation_name_tag: i32,
}
impl Key {
    pub fn comp(id: u64, component: &'static str) -> Self {
        Self { id, component, subdata: String::new(), operation: None,
               operation_name: String::new(), operation_name_tag: -1 }
    }
    pub fn op(id: u64, component: &'static str, operation: &'static str) -> Self {
        Self { operation: Some(operation), ..Self::comp(id, component) }
    }
    pub fn named(id: u64, component: &'static str, subdata: &str,
                 operation: &'static str) -> Self {
        Self { subdata: subdata.to_string(), ..Self::op(id, component, operation) }
    }
    pub fn bone(id: u64, bone: &str, operation: &'static str) -> Self {
        Self::named(id, "BONE", bone, operation)
    }
    pub fn time_source() -> Self { Self::comp(0, "TIMESOURCE") }
    pub fn identifier(&self) -> String {
        format!("{}:{}:{}:{:?}:{}:{}", self.id, self.component, self.subdata,
                self.operation, self.operation_name, self.operation_name_tag)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationRecord {
    pub from: Key,
    pub to: Key,
    pub description: String,
    pub flags: u32,
}

/// Generic datablock descriptor covering the fields relation building
/// reads across ID types.
#[derive(Clone, Debug, Default)]
pub struct Datablock {
    pub id: u64,
    /// Two-letter ID code: "OB", "ME", "MA", "NT", "SC", ...
    pub code: String,
    pub name: String,
    pub has_properties: bool,
    pub has_system_properties: bool,
    pub has_animdata: bool,
    pub has_action: bool,
    pub has_nla_tracks: bool,
    pub drivers: Vec<Driver>,
    pub node_tree: Option<Box<Datablock>>,
    pub materials: Vec<Option<Datablock>>,
    pub image: Option<Box<Datablock>>,
    pub texture: Option<Box<Datablock>>,
    pub sound: Option<Box<Datablock>>,
    pub shape_key: Option<Box<Datablock>>,
    pub id_property_targets: Vec<Datablock>,
    /// Nested IDs reached by generic walks (modifier/constraint/socket).
    pub referenced_ids: Vec<Datablock>,
    pub missing: bool,
}
impl Datablock {
    pub fn new(id: u64, code: &str) -> Self {
        Self { id, code: code.to_string(), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DriverTarget {
    pub id: Option<u64>,
    pub id_code: String,
    pub rna_path: Option<String>,
    pub bone_target: Option<String>,
    pub is_context_prop: bool,
    pub context_is_active_scene: bool,
}
#[derive(Clone, Debug, Default)]
pub struct DriverVariable {
    pub targets: Vec<DriverTarget>,
}
#[derive(Clone, Debug, Default)]
pub struct Driver {
    pub rna_path: String,
    pub array_index: i32,
    pub expression_depends_on_time: bool,
    pub variables: Vec<DriverVariable>,
    /// Driven property may be implicitly shared (un-share node needed).
    pub data_path_maybe_shared: bool,
    pub dynamically_overridden: bool,
}

pub fn is_time_dependent_scene_driver_target(target: &DriverTarget) -> bool {
    target.rna_path.as_deref() == Some("frame_current")
}
pub fn driver_target_depends_on_time(variable_is_context: bool,
                                     target: &DriverTarget) -> bool {
    if variable_is_context && target.context_is_active_scene {
        return is_time_dependent_scene_driver_target(target);
    }
    if target.id_code == "SC" {
        return is_time_dependent_scene_driver_target(target);
    }
    false
}
pub fn driver_variable_depends_on_time(variable: &DriverVariable) -> bool {
    variable.targets.iter().any(|t| {
        driver_target_depends_on_time(t.is_context_prop, t)
    })
}
pub fn driver_depends_on_time(driver: &Driver) -> bool {
    driver.expression_depends_on_time
        || driver.variables.iter().any(driver_variable_depends_on_time)
}

#[derive(Clone, Debug, Default)]
pub struct ParticleSystemDesc {
    pub settings_id: u64,
    pub settings_type: i32,
    pub flag: u32,
    pub point_cache: bool,
    pub visualization_object: Option<u64>,
    pub collision_collection: Option<u64>,
    pub effector_collection: Option<u64>,
}
pub fn particle_system_depends_on_time(psys: &ParticleSystemDesc) -> bool {
    if psys.settings_type != PART_HAIR { return true; }
    psys.flag & PSYS_HAIR_DYNAMICS != 0
}
pub fn object_particles_depends_on_time(object_type: i32,
                                        systems: &[ParticleSystemDesc]) -> bool {
    object_type == OB_MESH && systems.iter().any(particle_system_depends_on_time)
}
pub fn check_id_has_anim_component(block: &Datablock) -> bool {
    block.has_animdata && (block.has_action || block.has_nla_tracks)
}
pub fn check_id_has_driver_component(block: &Datablock) -> bool {
    block.has_animdata && !block.drivers.is_empty()
}
pub fn object_have_geometry_component(object_type: i32) -> bool {
    matches!(object_type, OB_MESH | OB_CURVES_LEGACY | OB_FONT | OB_SURF
             | OB_MBALL | OB_LATTICE)
}

/// Bone target opcode: READY only for same-armature targets sharing an
/// IK chain root with the constrained bone, DONE otherwise.
pub fn bone_target_opcode(same_armature: bool, has_common_root: bool)
    -> &'static str
{
    if same_armature && has_common_root { "BONE_READY" } else { "BONE_DONE" }
}

#[derive(Clone, Debug, Default)]
pub struct ModifierDesc {
    pub name: String,
    pub modifier_type: i32,
    pub show_viewport: bool,
    pub show_render: bool,
    pub depends_on_time: bool,
    pub referenced_ids: Vec<Datablock>,
    pub point_cache: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ConstraintDesc {
    pub name: String,
    pub constraint_type: i32,
    pub target_id: Option<u64>,
    pub target_bone: Option<String>,
    pub referenced_ids: Vec<Datablock>,
}
#[derive(Clone, Debug, Default)]
pub struct ObjectDesc {
    pub id: u64,
    pub object_type: i32,
    pub data: Option<Datablock>,
    pub parent_id: Option<u64>,
    pub parent_type: i32,
    pub parent_bone: Option<String>,
    pub modifiers: Vec<ModifierDesc>,
    pub constraints: Vec<ConstraintDesc>,
    pub particle_systems: Vec<ParticleSystemDesc>,
    pub has_rigidbody: bool,
    pub instance_collection: Option<Datablock>,
    pub materials: Vec<Option<Datablock>>,
    pub has_properties: bool,
    pub light_linking_collection: Option<Datablock>,
    pub is_instancer: bool,
}
impl ObjectDesc {
    pub fn as_datablock(&self) -> Datablock {
        Datablock { id: self.id, code: "OB".into(),
                    has_properties: self.has_properties, ..Default::default() }
    }
}

#[derive(Default)]
pub struct DepsgraphRelationBuilder {
    pub bmain: u64,
    pub graph: u64,
    pub scene: Option<u64>,
    pub relations: Vec<RelationRecord>,
    pub calls: Vec<String>,
    built: HashSet<(u64, &'static str)>,
    pub built_ids: HashSet<u64>,
    pub customdata_masks: Vec<(u64, u64)>,
    pub special_eval_flags: Vec<(u64, u32)>,
    pub stack: Vec<String>,
    /// Component/operation keys known to exist (node lookup stand-in).
    pub known_keys: HashSet<Key>,
    pub time_source_present: bool,
}
impl DepsgraphRelationBuilder {
    pub fn new(bmain: u64, graph: u64) -> Self {
        Self { bmain, graph, time_source_present: true, ..Default::default() }
    }
    pub fn begin_build(&mut self) {}
    pub fn get_graph(&self) -> u64 { self.graph }
    pub fn get_built_ids(&self) -> HashSet<u64> { self.built_ids.clone() }

    fn check_is_built_and_tag(&mut self, id: u64, tag: &'static str) -> bool {
        self.built_ids.insert(id);
        !self.built.insert((id, tag))
    }
    pub fn rel(&mut self, from: Key, to: Key, description: &str) {
        self.relf(from, to, description, 0);
    }
    pub fn relf(&mut self, from: Key, to: Key, description: &str, flags: u32) {
        if flags & RELATION_CHECK_BEFORE_ADD != 0
            && self.relations.iter().any(|r| r.from == from && r.to == to
                                             && r.description == description)
        {
            return;
        }
        self.relations.push(RelationRecord {
            from, to, description: description.to_string(), flags,
        });
    }
    pub fn add_time_relation(&mut self, to: Key, description: &str, flags: u32) {
        if self.time_source_present {
            self.relf(Key::time_source(), to, description, flags);
        }
    }
    pub fn add_visibility_relation(&mut self, id_from: u64, id_to: u64) {
        self.rel(Key::comp(id_from, "VISIBILITY"),
                 Key::comp(id_to, "VISIBILITY"), "visibility");
    }
    pub fn add_customdata_mask(&mut self, object: u64, mask: u64) {
        self.customdata_masks.push((object, mask));
    }
    pub fn add_special_eval_flag(&mut self, id: u64, flag: u32) {
        self.special_eval_flags.push((id, flag));
    }
    pub fn has_node(&self, key: &Key) -> bool { self.known_keys.contains(key) }
    pub fn find_node(&self, key: &Key) -> Option<Key> {
        self.known_keys.get(key).cloned()
    }

    pub fn add_particle_collision_relations(&mut self, key: &Key, object: u64,
                                            collection: Option<u64>, name: &str) {
        self.calls.push(format!("collision:{object}:{collection:?}:{name}"));
        self.rel(Key::comp(collection.unwrap_or(object), "GEOMETRY"),
                 key.clone(), "Particle Collision");
    }
    pub fn add_particle_forcefield_relations(&mut self, key: &Key, object: u64,
                                             effectors: &[Datablock],
                                             add_absorption: bool, name: &str) {
        self.add_time_relation(key.clone(), "Effector Time -> Particle", 0);
        for effector in effectors {
            self.rel(Key::comp(effector.id, "GEOMETRY"), key.clone(), name);
            if let Some(texture) = &effector.texture {
                self.build_texture(texture);
                self.rel(Key::comp(texture.id, "PARAMETERS"), key.clone(),
                         "Force field Texture");
            }
            if add_absorption {
                self.rel(Key::comp(object, "GEOMETRY"), key.clone(),
                         "Smoke Force Domain");
            }
        }
    }

    /// Dispatch on ID code, mirroring build_id's type switch.
    pub fn build_id(&mut self, block: &Datablock) {
        match block.code.as_str() {
            "OB" => self.calls.push(format!("build_object:{}", block.id)),
            "SC" => self.calls.push(format!("build_scene:{}", block.id)),
            "MA" => self.build_material(block, None),
            "NT" => self.build_nodetree(block),
            "IM" => self.build_image(block),
            "TE" => self.build_texture(block),
            "SO" => self.build_sound(block),
            "CA" => self.build_camera(block),
            "LA" => self.build_light(block),
            "AR" => self.build_armature(block),
            "AC" => self.build_action(block),
            "KE" => self.build_shapekeys(block),
            "CF" => self.build_cachefile(block),
            "MS" => self.build_mask(block),
            "MC" => self.build_movieclip(block),
            "LP" => self.build_lightprobe(block),
            "SP" => self.build_speaker(block),
            "VF" => self.build_vfont(block),
            "GR" => self.build_collection(None, block),
            "LS" => self.build_freestyle_linestyle(block),
            "OV" => self.build_dynamic_override(block),
            "WO" => self.build_world(block),
            _ => self.build_generic_id(block),
        }
        self.built_ids.insert(block.id);
    }

    pub fn build_generic_id(&mut self, block: &Datablock) {
        if self.check_is_built_and_tag(block.id, "generic") { return; }
        self.build_idproperties(block);
        self.build_parameters(block.id);
        self.build_animdata(block);
    }

    pub fn build_idproperties(&mut self, block: &Datablock) {
        if !block.has_properties && !block.has_system_properties
            && block.id_property_targets.is_empty()
        {
            return;
        }
        self.calls.push(format!("idproperties:{}", block.id));
        for target in &block.id_property_targets {
            self.build_id(target);
            self.rel(Key::comp(target.id, "GENERIC_DATABLOCK"),
                     Key::op(block.id, "PARAMETERS", "ID_PROPERTY"),
                     "ID Property");
        }
    }

    pub fn build_collection(&mut self, _from_layer_collection: Option<u64>,
                            collection: &Datablock) {
        if self.check_is_built_and_tag(collection.id, "collection") { return; }
        self.build_idproperties(collection);
        self.build_parameters(collection.id);
        for child in &collection.referenced_ids {
            if child.code == "OB" {
                self.calls.push(format!("build_object:{}", child.id));
                self.rel(Key::comp(child.id, "GEOMETRY"),
                         Key::op(collection.id, "GEOMETRY", "GEOMETRY_EVAL_DONE"),
                         "Collection Geometry");
            } else if child.code == "GR" {
                self.build_collection(None, child);
                self.rel(Key::comp(child.id, "GEOMETRY"),
                         Key::op(collection.id, "GEOMETRY", "GEOMETRY_EVAL_DONE"),
                         "Collection Geometry");
            }
        }
    }

    pub fn build_object(&mut self, object: &ObjectDesc) {
        if self.check_is_built_and_tag(object.id, "object") { return; }
        let block = object.as_datablock();
        self.build_idproperties(&block);
        self.build_parameters(object.id);
        self.build_animdata(&block);
        // Transform chain.
        self.rel(Key::comp(object.id, "COPY_ON_EVAL"),
                 Key::op(object.id, "TRANSFORM", "TRANSFORM_INIT"),
                 "Transform Init");
        self.build_object_parent(object);
        self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_LOCAL"),
                 Key::op(object.id, "TRANSFORM", "TRANSFORM_PARENT"),
                 "ObLocal -> ObParent");
        if !object.constraints.is_empty() {
            self.build_constraints(object.id, "TRANSFORM", "",
                                   &object.constraints);
            self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_PARENT"),
                     Key::op(object.id, "TRANSFORM", "TRANSFORM_CONSTRAINTS"),
                     "ObBase-> Constraint Stack");
            self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_CONSTRAINTS"),
                     Key::op(object.id, "TRANSFORM", "TRANSFORM_EVAL"),
                     "ObConstraints -> Done");
        }
        self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_EVAL"),
                 Key::op(object.id, "TRANSFORM", "TRANSFORM_SIMULATION_INIT"),
                 "Transform Eval -> Simulation Init");
        self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_SIMULATION_INIT"),
                 Key::op(object.id, "TRANSFORM", "TRANSFORM_FINAL"),
                 "Simulation -> Final Transform");
        self.build_object_layer_component_relations(object);
        self.build_object_data(object);
        self.build_object_modifiers(object);
        self.build_object_pointcache(object);
        self.build_particle_systems(object);
        self.build_object_shading(object);
        self.build_object_light_linking(object);
        if object.instance_collection.is_some() {
            self.build_object_instance_collection(object);
        }
        if object.is_instancer {
            self.rel(Key::op(object.id, "INSTANCING", "INSTANCE_GEOMETRY"),
                     Key::comp(object.id, "GEOMETRY"),
                     "Instance Geometry -> Geometry");
            self.rel(Key::comp(object.id, "TRANSFORM"),
                     Key::op(object.id, "INSTANCING", "INSTANCE_GEOMETRY"),
                     "Transform -> Instance Geometry");
        }
    }

    pub fn build_object_from_view_layer_base(&mut self, object: &ObjectDesc) {
        self.build_object(object);
        self.rel(Key::op(object.id, "OBJECT_FROM_LAYER", "OBJECT_BASE_FLAGS"),
                 Key::comp(object.id, "TRANSFORM"),
                 "View Layer flags to Object");
    }

    pub fn build_object_layer_component_relations(&mut self, object: &ObjectDesc) {
        self.rel(Key::op(object.id, "OBJECT_FROM_LAYER",
                         "OBJECT_FROM_LAYER_ENTRY"),
                 Key::op(object.id, "OBJECT_FROM_LAYER", "OBJECT_BASE_FLAGS"),
                 "Object from Layer");
        self.rel(Key::op(object.id, "OBJECT_FROM_LAYER", "OBJECT_BASE_FLAGS"),
                 Key::op(object.id, "OBJECT_FROM_LAYER",
                         "OBJECT_FROM_LAYER_EXIT"),
                 "Base flags flush Entry");
        self.rel(Key::op(object.id, "OBJECT_FROM_LAYER",
                         "OBJECT_FROM_LAYER_EXIT"),
                 Key::comp(object.id, "VISIBILITY"),
                 "Base flags flush Exit");
        self.rel(Key::comp(object.id, "GEOMETRY"),
                 Key::op(object.id, "SYNCHRONIZATION",
                         "SYNCHRONIZE_TO_ORIGINAL"),
                 "Synchronize to Original");
    }

    pub fn build_object_modifiers(&mut self, object: &ObjectDesc) {
        let mut previous: Option<Key> = None;
        for modifier in &object.modifiers {
            for referenced in &modifier.referenced_ids {
                self.build_id(referenced);
            }
            let modifier_key = Key::named(object.id, "GEOMETRY", &modifier.name,
                                          "MODIFIER");
            if !modifier.show_viewport && !modifier.show_render {
                self.rel(Key::op(object.id, "GEOMETRY", "VISIBILITY"),
                         modifier_key.clone(), "modifier -> object visibility");
            }
            self.rel(Key::op(object.id, "GEOMETRY", "VISIBILITY"),
                     Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL"),
                     "modifier visibility -> geometry eval");
            if let Some(prev) = &previous {
                self.rel(prev.clone(), modifier_key.clone(),
                         "modifier stack order");
            } else {
                self.rel(Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL_INIT"),
                         modifier_key.clone(), "Modifier");
            }
            if modifier.depends_on_time {
                self.add_time_relation(modifier_key.clone(),
                                       "Time Source -> Modifier", 0);
            }
            previous = Some(modifier_key);
        }
        if let Some(last) = previous {
            self.rel(last, Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL"),
                     "Modifier");
        }
    }

    pub fn build_object_data(&mut self, object: &ObjectDesc) {
        let Some(data) = &object.data else { return };
        self.build_animdata(data);
        match object.object_type {
            OB_CAMERA => self.build_object_data_camera(object, data),
            10 => self.build_object_data_light(object, data), // OB_LAMP
            OB_ARMATURE => self.calls.push(format!("build_rig:{}", object.id)),
            OB_EMPTY => self.build_object_data_empty(object),
            _ if object_have_geometry_component(object.object_type) => {
                self.build_object_data_geometry(object, data);
            }
            _ => {}
        }
        if let Some(shape_key) = &data.shape_key {
            self.build_nested_shapekey(object.id, shape_key);
            self.rel(Key::comp(shape_key.id, "GEOMETRY"),
                     Key::comp(object.id, "GEOMETRY"), "Shapekeys");
        }
        self.build_materials(object.id, &object.materials);
    }

    pub fn build_object_data_camera(&mut self, object: &ObjectDesc,
                                    data: &Datablock) {
        self.build_camera(data);
        self.rel(Key::comp(data.id, "PARAMETERS"),
                 Key::comp(object.id, "TRANSFORM"), "Camera -> Object");
    }
    pub fn build_object_data_light(&mut self, object: &ObjectDesc,
                                   data: &Datablock) {
        self.build_light(data);
        self.rel(Key::comp(data.id, "PARAMETERS"),
                 Key::comp(object.id, "TRANSFORM"), "Light -> Object");
        self.rel(Key::comp(data.id, "SHADING"),
                 Key::comp(object.id, "SHADING"), "Light -> Object Shading");
    }
    pub fn build_object_data_lightprobe(&mut self, object: &ObjectDesc,
                                        data: &Datablock) {
        self.build_lightprobe(data);
        self.rel(Key::op(data.id, "PARAMETERS", "LIGHT_PROBE_EVAL"),
                 Key::comp(object.id, "SHADING"), "LightProbe Update");
        self.rel(Key::comp(data.id, "SHADING"),
                 Key::comp(object.id, "SHADING"),
                 "LightProbe -> Object Shading");
    }
    pub fn build_object_data_speaker(&mut self, object: &ObjectDesc,
                                     data: &Datablock, scene_id: u64) {
        self.build_speaker(data);
        self.rel(Key::op(data.id, "AUDIO", "SPEAKER_EVAL"),
                 Key::comp(object.id, "AUDIO"), "Speaker Update");
        self.rel(Key::comp(object.id, "TRANSFORM"),
                 Key::comp(scene_id, "AUDIO"),
                 "Speaker Transform -> Audio Cache");
        self.rel(Key::comp(data.id, "PARAMETERS"),
                 Key::comp(scene_id, "AUDIO"),
                 "Speaker Parameters -> Audio Cache");
    }

    pub fn build_object_parent(&mut self, object: &ObjectDesc) {
        let Some(parent) = object.parent_id else { return };
        let to_transform = Key::op(object.id, "TRANSFORM", "TRANSFORM_PARENT");
        let to_geometry = Key::comp(object.id, "GEOMETRY");
        match object.parent_type {
            1 => { // Bone parent
                let bone = object.parent_bone.as_deref().unwrap_or("");
                self.rel(Key::bone(parent, bone, "BONE_DONE"), to_transform,
                         "Bone Parent");
            }
            2 => { // Vertex parent
                self.rel(Key::comp(parent, "GEOMETRY"), to_geometry.clone(),
                         "Vertex Parent");
                self.rel(Key::comp(parent, "TRANSFORM"), to_transform,
                         "Vertex Parent TFM");
            }
            3 => { // Armature deform parent
                self.rel(Key::comp(parent, "TRANSFORM"), to_transform.clone(),
                         "Parent Armature Transform");
                self.rel(Key::comp(parent, "EVAL_POSE"), to_geometry,
                         "Parent Armature Pose -> Geometry");
                self.rel(to_transform, Key::comp(object.id, "GEOMETRY"),
                         "Armature Parent");
            }
            4 => { // Lattice deform
                self.rel(Key::comp(parent, "GEOMETRY"), to_geometry,
                         "Lattice Deform Parent Geom");
                self.rel(Key::comp(parent, "TRANSFORM"), to_transform,
                         "Lattice Deform Parent");
            }
            5 => { // Curve follow
                self.rel(Key::comp(parent, "GEOMETRY"), to_geometry,
                         "Curve Follow Parent");
                self.rel(Key::comp(parent, "TRANSFORM"), to_transform,
                         "Curve Follow TFM");
            }
            _ => {
                self.rel(Key::comp(parent, "TRANSFORM"), to_transform,
                         "Curve Parent");
            }
        }
    }

    pub fn build_object_pointcache(&mut self, object: &ObjectDesc) {
        let has_pointcache = object.modifiers.iter().any(|m| m.point_cache)
            || object.particle_systems.iter().any(|p| p.point_cache);
        if !has_pointcache && !object.has_rigidbody { return; }
        let point_cache = Key::op(object.id, "POINT_CACHE", "POINT_CACHE_RESET");
        self.rel(point_cache.clone(), Key::comp(object.id, "GEOMETRY"),
                 "Point Cache -> Geometry");
        if object.has_rigidbody {
            self.rel(point_cache.clone(),
                     Key::op(object.id, "TRANSFORM", "RIGIDBODY_SIM"),
                     "Point Cache -> Rigid Body");
            self.rel(Key::op(object.id, "TRANSFORM", "RIGIDBODY_REBUILD"),
                     point_cache.clone(), "Rigid Body Rebuild -> Point Cache Reset");
        }
        self.rel(Key::op(object.id, "TRANSFORM", "TRANSFORM_SIMULATION_INIT"),
                 point_cache.clone(), "Transform Simulation -> Point Cache");
        self.rel(Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL_INIT"),
                 point_cache, "Geometry Init -> Point Cache");
    }

    pub fn build_object_instance_collection(&mut self, object: &ObjectDesc) {
        let Some(collection) = &object.instance_collection else { return };
        self.build_collection(None, collection);
        self.rel(Key::comp(collection.id, "GEOMETRY"),
                 Key::op(object.id, "INSTANCING", "INSTANCE"), "Dupligroup");
        self.rel(Key::op(object.id, "INSTANCING", "INSTANCE"),
                 Key::op(object.id, "INSTANCING", "INSTANCER"),
                 "Instance -> Instancer");
    }

    pub fn build_object_shading(&mut self, object: &ObjectDesc) {
        self.rel(Key::op(object.id, "SHADING", "SHADING"),
                 Key::op(object.id, "SHADING", "SHADING_DONE"),
                 "Shading -> Done");
        self.rel(Key::op(object.id, "SHADING", "LIGHT_LINKING_UPDATE"),
                 Key::op(object.id, "INSTANCING", "INSTANCE"),
                 "Light Linking -> Instance");
    }

    pub fn build_object_light_linking(&mut self, object: &ObjectDesc) {
        let Some(collection) = &object.light_linking_collection else { return };
        self.rel(Key::comp(object.id, "OBJECT_FROM_LAYER"),
                 Key::op(object.id, "SHADING", "LIGHT_LINKING_UPDATE"),
                 "Light Linking From Layer");
        self.build_light_linking_collection(object.id, collection);
        self.rel(Key::op(object.id, "SHADING", "LIGHT_LINKING_UPDATE"),
                 Key::op(object.id, "SHADING", "SHADING_DONE"),
                 "Light Linking -> Shading Done");
    }

    pub fn build_light_linking_collection(&mut self, emitter: u64,
                                          collection: &Datablock) {
        self.build_collection(None, collection);
        let entry = Key::op(emitter, "SHADING", "LIGHT_LINKING_UPDATE");
        self.rel(entry.clone(),
                 Key::comp(collection.id, "VISIBILITY"),
                 "Entry -> Collection Light Linking");
        self.rel(Key::comp(collection.id, "VISIBILITY"), entry,
                 "Collection Light Linking -> Exit");
        self.rel(Key::comp(collection.id, "HIERARCHY"),
                 Key::op(emitter, "SHADING", "LIGHT_LINKING_UPDATE"),
                 "Collection Hierarchy -> Light Linking");
        for child in &collection.referenced_ids {
            self.rel(Key::comp(collection.id, "VISIBILITY"),
                     Key::comp(child.id, "SHADING"),
                     "Collection -> Object Light Linking");
        }
    }

    pub fn build_constraints(&mut self, id: u64, component: &'static str,
                             subdata: &str, constraints: &[ConstraintDesc]) {
        for constraint in constraints {
            for referenced in &constraint.referenced_ids {
                self.build_id(referenced);
            }
            if let Some(target) = constraint.target_id {
                let from = match &constraint.target_bone {
                    Some(bone) => Key::bone(target, bone,
                                            bone_target_opcode(target == id, false)),
                    None => Key::comp(target, "TRANSFORM"),
                };
                self.rel(from,
                         Key::named(id, component, subdata, "BONE_CONSTRAINTS"),
                         &constraint.name);
            }
        }
        if !constraints.is_empty() {
            self.add_time_relation(
                Key::named(id, component, subdata, "BONE_CONSTRAINTS"),
                "TimeSrc -> Animation", 0);
        }
    }

    pub fn build_animdata(&mut self, block: &Datablock) {
        if !block.has_animdata { return; }
        if self.check_is_built_and_tag(block.id, "animdata") { return; }
        self.build_animdata_curves(block);
        self.build_drivers_and_dynamic_overrides(block);
        self.build_animation_images(block);
        self.build_animdata_force(block);
        self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EXIT"),
                 Key::comp(block.id, "PARAMETERS"), "Animation -> Parameters");
    }

    pub fn build_animdata_curves(&mut self, block: &Datablock) {
        if !check_id_has_anim_component(block) { return; }
        self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_ENTRY"),
                 Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                 "Init -> Eval");
        self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                 Key::op(block.id, "ANIMATION", "ANIMATION_EXIT"),
                 "Eval -> Exit");
        if block.has_action {
            self.rel(Key::comp(block.id, "ANIMATION"),
                     Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                     "Action -> Animation");
        }
        if block.has_nla_tracks {
            self.build_animdata_nlastrip_targets(block);
        }
    }

    pub fn build_animdata_fcurve_target(&mut self, block: &Datablock,
                                        rna_path: &str) {
        let mut target = Key::op(block.id, "PARAMETERS", "PARAMETERS_EVAL");
        target.operation_name = rna_path.to_string();
        self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                 target, "Animation -> Prop");
        self.rel(Key::comp(block.id, "COPY_ON_EVAL"),
                 Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                 "Animated Copy-on-Eval -> Animation");
    }

    pub fn build_animdata_action_targets(&mut self, block: &Datablock,
                                         rna_paths: &[&str]) {
        for path in rna_paths {
            self.build_animdata_fcurve_target(block, path);
        }
    }

    pub fn build_animdata_nlastrip_targets(&mut self, block: &Datablock) {
        self.rel(Key::comp(block.id, "ANIMATION"),
                 Key::op(block.id, "ANIMATION", "ANIMATION_EVAL"),
                 "Action -> Animation");
    }

    pub fn build_drivers_and_dynamic_overrides(&mut self, block: &Datablock) {
        for driver in &block.drivers {
            if driver.dynamically_overridden { continue; }
            self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EXIT"),
                     Key::named(block.id, "PARAMETERS", &driver.rna_path,
                                "DRIVER"),
                     "AnimData Before Drivers");
            if driver.data_path_maybe_shared {
                self.rel(Key::named(block.id, "PARAMETERS", &driver.rna_path,
                                    "DRIVER_UNSHARE"),
                         Key::named(block.id, "PARAMETERS", &driver.rna_path,
                                    "DRIVER"),
                         "Un-share shared data before drivers");
                self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EXIT"),
                         Key::named(block.id, "PARAMETERS", &driver.rna_path,
                                    "DRIVER_UNSHARE"),
                         "AnimData Before Un-share");
            }
            self.build_driver(block, driver);
        }
    }

    pub fn build_dynamic_property_override_rule(&mut self, block: &Datablock,
                                                rna_path: &str,
                                                maybe_shared: bool) {
        let driven = Key::named(block.id, "PARAMETERS", rna_path, "DRIVER");
        if maybe_shared {
            self.rel(Key::named(block.id, "PARAMETERS", rna_path,
                                "DRIVER_UNSHARE"),
                     driven.clone(),
                     "Un-share shared data before dynamic overrides");
        }
        self.rel(driven, Key::comp(block.id, "PARAMETERS"),
                 "Dynamic Override");
    }

    pub fn build_animation_images(&mut self, block: &Datablock) {
        let Some(image) = &block.image else { return };
        self.add_time_relation(
            Key::op(image.id, "IMAGE_ANIMATION", "IMAGE_ANIMATION"),
            "TimeSrc -> Image Animation", 0);
        self.rel(Key::op(block.id, "SHADING", "MATERIAL_UPDATE"),
                 Key::op(image.id, "IMAGE_ANIMATION", "IMAGE_ANIMATION"),
                 "Material Update -> Image Animation");
    }

    pub fn build_animdata_force(&mut self, block: &Datablock) {
        if block.code == "SC" {
            self.rel(Key::op(block.id, "ANIMATION", "ANIMATION_EXIT"),
                     Key::comp(block.id, "PARAMETERS"),
                     "Animation -> Rigid Body");
        }
    }

    pub fn build_action(&mut self, action: &Datablock) {
        if self.check_is_built_and_tag(action.id, "action") { return; }
        self.build_idproperties(action);
        self.build_parameters(action.id);
        self.add_time_relation(
            Key::op(action.id, "ANIMATION", "ANIMATION_EVAL"),
            "TimeSrc -> Animation", 0);
    }

    pub fn build_driver(&mut self, block: &Datablock, driver: &Driver) {
        let driver_key = Key::named(block.id, "PARAMETERS", &driver.rna_path,
                                    "DRIVER");
        if driver_depends_on_time(driver) {
            self.add_time_relation(driver_key.clone(), "TimeSrc -> Driver", 0);
        }
        self.build_driver_variables(block, driver, &driver_key);
        self.build_driven_data(block, &driver.rna_path, &driver_key);
    }

    pub fn build_driven_data(&mut self, block: &Datablock, rna_path: &str,
                             driver_key: &Key) {
        self.rel(Key::comp(block.id, "COPY_ON_EVAL"), driver_key.clone(),
                 "Driven Copy-on-Eval -> Driver");
        let mut driven = Key::op(block.id, "PARAMETERS", "PARAMETERS_EVAL");
        driven.operation_name = rna_path.to_string();
        self.rel(driver_key.clone(), driven.clone(), "Driver -> Driven Property");
        self.rel(driven, Key::comp(block.id, "PARAMETERS"),
                 "Driven Property -> Properties");
        if block.code == "NT" {
            self.rel(driver_key.clone(),
                     Key::op(block.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     "Drivers -> NTree Output");
            self.rel(driver_key.clone(),
                     Key::op(block.id, "NTREE_GEOMETRY_PREPROCESS",
                             "NTREE_GEOMETRY_PREPROCESS"),
                     "Drivers -> NTree Geo Preprocess");
        }
        if rna_path.starts_with("pose.bones[") {
            self.rel(driver_key.clone(),
                     Key::comp(block.id, "EVAL_POSE"),
                     "Arm Bone -> Driver -> Bone");
        }
    }

    pub fn build_driver_variables(&mut self, block: &Datablock,
                                  driver: &Driver, driver_key: &Key) {
        for variable in &driver.variables {
            for target in &variable.targets {
                if target.context_is_active_scene {
                    self.build_driver_scene_camera_variable(driver_key, target);
                    continue;
                }
                let Some(target_id) = target.id else { continue };
                if let Some(bone) = &target.bone_target {
                    self.rel(Key::bone(target_id, bone, "BONE_DONE"),
                             driver_key.clone(), "Bone Target -> Driver");
                } else if let Some(path) = &target.rna_path {
                    self.build_driver_rna_path_variable(driver_key, target_id,
                                                        path);
                } else {
                    self.rel(Key::comp(target_id, "PARAMETERS"),
                             driver_key.clone(), "ID -> Driver");
                }
                let _ = block;
            }
        }
    }

    pub fn build_driver_scene_camera_variable(&mut self, driver_key: &Key,
                                              target: &DriverTarget) {
        self.add_time_relation(driver_key.clone(),
                               "TimeSrc -> Driver Camera Ref", 0);
        if let Some(scene_id) = target.id {
            self.rel(Key::comp(scene_id, "PARAMETERS"), driver_key.clone(),
                     "Target -> Driver");
        }
    }

    pub fn build_driver_rna_path_variable(&mut self, driver_key: &Key,
                                          target_id: u64, rna_path: &str) {
        let mut from = Key::op(target_id, "PARAMETERS", "PARAMETERS_EVAL");
        from.operation_name = rna_path.to_string();
        self.rel(from, driver_key.clone(), "RNA Target -> Driver");
        self.rel(Key::comp(target_id, "COPY_ON_EVAL"), driver_key.clone(),
                 "Target ID -> Driver");
    }

    pub fn build_driver_id_property(&mut self, target: &Datablock,
                                    rna_path: &str) {
        self.build_id(target);
        let mut prop = Key::op(target.id, "PARAMETERS", "ID_PROPERTY");
        prop.operation_name = rna_path.to_string();
        self.rel(Key::op(target.id, "PARAMETERS", "PARAMETERS_ENTRY"),
                 prop.clone(), "Init -> ID Property");
        self.rel(prop, Key::op(target.id, "PARAMETERS", "PARAMETERS_EXIT"),
                 "ID Property -> Done");
    }

    pub fn build_parameters(&mut self, id: u64) {
        self.rel(Key::op(id, "PARAMETERS", "PARAMETERS_ENTRY"),
                 Key::op(id, "PARAMETERS", "PARAMETERS_EVAL"), "Entry -> Eval");
        self.rel(Key::op(id, "PARAMETERS", "PARAMETERS_ENTRY"),
                 Key::op(id, "PARAMETERS", "PARAMETERS_EXIT"), "Entry -> Exit");
    }

    pub fn build_dimensions(&mut self, object: &ObjectDesc) {
        let dimensions = Key::op(object.id, "PARAMETERS", "DIMENSIONS");
        self.rel(Key::comp(object.id, "GEOMETRY"), dimensions.clone(),
                 "Geometry -> Dimensions");
        self.rel(Key::comp(object.id, "TRANSFORM"), dimensions,
                 "Transform -> Dimensions");
    }

    pub fn build_world(&mut self, world: &Datablock) {
        if self.check_is_built_and_tag(world.id, "world") { return; }
        self.build_idproperties(world);
        self.build_parameters(world.id);
        self.build_animdata(world);
        self.rel(Key::comp(world.id, "PARAMETERS"),
                 Key::op(world.id, "SHADING", "WORLD_UPDATE"),
                 "World's parameters");
        if let Some(tree) = &world.node_tree {
            self.build_nested_nodetree(world.id, tree);
            self.rel(Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     Key::op(world.id, "SHADING", "WORLD_UPDATE"),
                     "World's NTree");
        }
    }

    pub fn build_rigidbody(&mut self, scene: &Datablock,
                           objects: &[ObjectDesc],
                           effectors: &[Datablock]) {
        if self.check_is_built_and_tag(scene.id, "rigidbody") { return; }
        let init = Key::op(scene.id, "PARAMETERS", "RIGIDBODY_REBUILD");
        let sim = Key::op(scene.id, "PARAMETERS", "RIGIDBODY_SIM");
        self.add_time_relation(init.clone(), "TimeSrc -> Rigidbody Init", 0);
        self.rel(init, sim.clone(), "Rigidbody [Init -> SimStep]");
        for effector in effectors {
            self.rel(Key::comp(effector.id, "GEOMETRY"), sim.clone(),
                     "RigidBody Field");
            if let Some(texture) = &effector.texture {
                self.build_texture(texture);
                self.rel(Key::comp(texture.id, "PARAMETERS"), sim.clone(),
                         "Force field Texture");
            }
        }
        for object in objects.iter().filter(|o| o.has_rigidbody) {
            self.rel(Key::comp(object.id, "TRANSFORM"), sim.clone(),
                     "Object Transform -> Rigidbody Sim Eval");
            self.rel(Key::comp(object.id, "GEOMETRY"), sim.clone(),
                     "Object Geom Eval -> Rigidbody Sim Eval");
            self.rel(sim.clone(),
                     Key::op(object.id, "TRANSFORM", "RIGIDBODY_TRANSFORM_COPY"),
                     "Rigidbody Sim Eval -> RBO Sync");
            self.rel(Key::op(object.id, "TRANSFORM", "RIGIDBODY_TRANSFORM_COPY"),
                     Key::op(object.id, "TRANSFORM", "TRANSFORM_FINAL"),
                     "Rigidbody Sync -> Transform Final");
        }
    }

    pub fn build_particle_systems(&mut self, object: &ObjectDesc) {
        for (index, psys) in object.particle_systems.iter().enumerate() {
            let settings = Datablock::new(psys.settings_id, "PA");
            self.build_particle_settings(&settings);
            let eval = Key::named(object.id, "PARTICLE_SYSTEM",
                                  &index.to_string(), "PARTICLE_SYSTEM_EVAL");
            self.rel(Key::op(object.id, "POINT_CACHE", "POINT_CACHE_RESET"),
                     eval.clone(), "Particle Point Cache");
            self.rel(Key::comp(psys.settings_id, "PARTICLE_SETTINGS"),
                     eval.clone(), "Particle Settings Change");
            self.rel(Key::named(object.id, "PARTICLE_SYSTEM",
                                &index.to_string(), "PARTICLE_SYSTEM_INIT"),
                     eval.clone(), "Init -> PSys");
            self.rel(eval.clone(),
                     Key::named(object.id, "PARTICLE_SYSTEM",
                                &index.to_string(), "PARTICLE_SYSTEM_DONE"),
                     "PSys -> Done");
            self.rel(eval.clone(), Key::comp(object.id, "GEOMETRY"),
                     "PSys -> UberEval");
            if particle_system_depends_on_time(psys) {
                self.add_time_relation(eval.clone(), "TimeSrc -> Particle", 0);
            }
            if let Some(collection) = psys.collision_collection {
                self.add_particle_collision_relations(&eval, object.id,
                                                      Some(collection),
                                                      "Particle Collision");
            }
            if let Some(visual) = psys.visualization_object {
                self.build_particle_system_visualization_object(object, visual);
            }
        }
    }

    pub fn build_particle_settings(&mut self, settings: &Datablock) {
        if self.check_is_built_and_tag(settings.id, "particle_settings") {
            return;
        }
        self.build_parameters(settings.id);
        self.build_animdata(settings);
        self.rel(Key::op(settings.id, "PARTICLE_SETTINGS",
                         "PARTICLE_SETTINGS_INIT"),
                 Key::op(settings.id, "PARTICLE_SETTINGS",
                         "PARTICLE_SETTINGS_EVAL"),
                 "Particle Settings Init Order");
        self.rel(Key::op(settings.id, "PARTICLE_SETTINGS",
                         "PARTICLE_SETTINGS_RESET"),
                 Key::op(settings.id, "PARTICLE_SETTINGS",
                         "PARTICLE_SETTINGS_EVAL"),
                 "Particle Settings Reset");
        if let Some(texture) = &settings.texture {
            self.build_texture(texture);
            self.rel(Key::comp(texture.id, "PARAMETERS"),
                     Key::op(settings.id, "PARTICLE_SETTINGS",
                             "PARTICLE_SETTINGS_RESET"),
                     "Particle Texture -> Particle Reset");
            self.rel(Key::comp(texture.id, "PARAMETERS"),
                     Key::op(settings.id, "PARTICLE_SETTINGS",
                             "PARTICLE_SETTINGS_EVAL"),
                     "Particle Texture -> Particle Eval");
        }
        self.rel(Key::comp(settings.id, "ANIMATION"),
                 Key::op(settings.id, "PARTICLE_SETTINGS",
                         "PARTICLE_SETTINGS_EVAL"),
                 "Particle Settings Animation");
    }

    pub fn build_particle_system_visualization_object(&mut self,
                                                      object: &ObjectDesc,
                                                      draw_object: u64) {
        self.rel(Key::comp(object.id, "PARTICLE_SYSTEM"),
                 Key::comp(draw_object, "GEOMETRY"),
                 "Particle Object Visualization");
        if object.object_type == OB_MBALL {
            self.rel(Key::comp(object.id, "GEOMETRY"),
                     Key::comp(draw_object, "GEOMETRY"),
                     "Particle MBall Visualization");
        }
    }

    pub fn build_shapekeys(&mut self, key: &Datablock) {
        if self.check_is_built_and_tag(key.id, "shapekeys") { return; }
        self.build_idproperties(key);
        self.build_parameters(key.id);
        self.build_animdata(key);
        self.rel(Key::comp(key.id, "PARAMETERS"),
                 Key::comp(key.id, "GEOMETRY"), "Key Block Properties");
    }

    pub fn build_object_data_geometry(&mut self, object: &ObjectDesc,
                                      data: &Datablock) {
        self.build_object_data_geometry_datablock(data);
        self.rel(Key::comp(data.id, "GEOMETRY"),
                 Key::comp(object.id, "GEOMETRY"),
                 "Object Geometry Base Data");
        self.rel(Key::comp(object.id, "COPY_ON_EVAL"),
                 Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL_INIT"),
                 "Copy-on-Eval Relation");
        self.rel(Key::comp(object.id, "TRANSFORM"),
                 Key::op(object.id, "INSTANCING", "INSTANCE_GEOMETRY"),
                 "Transform -> Instance Geometry");
        if object_particles_depends_on_time(object.object_type,
                                            &object.particle_systems)
        {
            self.add_time_relation(
                Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL"),
                "Legacy particle time", 0);
        }
        self.rel(Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL"),
                 Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL_DONE"),
                 "Object Geometry UberEval");
        self.rel(Key::comp(object.id, "ANIMATION"),
                 Key::op(object.id, "GEOMETRY", "GEOMETRY_EVAL"),
                 "Animation");
        self.rel(Key::comp(object.id, "GEOMETRY"),
                 Key::op(object.id, "SYNCHRONIZATION",
                         "SYNCHRONIZE_TO_ORIGINAL"),
                 "Synchronize to Original");
        self.build_dimensions(object);
        self.build_materials(object.id, &object.materials);
    }

    pub fn build_object_data_geometry_datablock(&mut self, data: &Datablock) {
        if self.check_is_built_and_tag(data.id, "geometry_datablock") {
            return;
        }
        self.build_idproperties(data);
        self.build_parameters(data.id);
        self.build_animdata(data);
        self.rel(Key::op(data.id, "GEOMETRY", "GEOMETRY_EVAL"),
                 Key::op(data.id, "GEOMETRY", "GEOMETRY_EVAL_DONE"),
                 "ObData Geom Eval Done");
        self.rel(Key::comp(data.id, "PARAMETERS"),
                 Key::op(data.id, "GEOMETRY", "GEOMETRY_EVAL"),
                 "ObData Geom Params");
        for referenced in &data.referenced_ids {
            self.build_id(referenced);
            let description = match referenced.code.as_str() {
                "CU" => "Curve Bevel Geometry",
                "OB" => "Text on Curve Geometry",
                "MA" => "Material -> GP Data",
                _ => "ObData Dependency",
            };
            self.rel(Key::comp(referenced.id, "GEOMETRY"),
                     Key::op(data.id, "GEOMETRY", "GEOMETRY_EVAL"),
                     description);
        }
        if let Some(shape_key) = &data.shape_key {
            self.build_shapekeys(shape_key);
        }
    }

    pub fn build_object_data_empty(&mut self, object: &ObjectDesc) {
        self.rel(Key::comp(object.id, "COPY_ON_EVAL"),
                 Key::comp(object.id, "GEOMETRY"), "Copy-on-Eval Relation");
        self.rel(Key::comp(object.id, "TRANSFORM"),
                 Key::op(object.id, "INSTANCING", "INSTANCE_GEOMETRY"),
                 "Transform -> Instance Geometry");
        self.rel(Key::comp(object.id, "GEOMETRY"),
                 Key::op(object.id, "SYNCHRONIZATION",
                         "SYNCHRONIZE_TO_ORIGINAL"),
                 "Synchronize to Original");
        if let Some(collection) = &object.instance_collection {
            self.rel(Key::comp(collection.id, "GEOMETRY"),
                     Key::comp(object.id, "GEOMETRY"),
                     "Collection Geometry -> Empty Geometry");
        }
    }

    pub fn build_armature(&mut self, armature: &Datablock) {
        if self.check_is_built_and_tag(armature.id, "armature") { return; }
        self.build_idproperties(armature);
        self.build_parameters(armature.id);
        self.build_animdata(armature);
        self.build_armature_bones(armature);
        self.build_armature_bone_collections(armature);
    }
    pub fn build_armature_bones(&mut self, armature: &Datablock) {
        self.calls.push(format!("armature_bones:{}", armature.id));
        self.build_idproperties(armature);
    }
    pub fn build_armature_bone_collections(&mut self, armature: &Datablock) {
        self.calls.push(format!("bone_collections:{}", armature.id));
        self.build_idproperties(armature);
    }

    pub fn build_camera(&mut self, camera: &Datablock) {
        if self.check_is_built_and_tag(camera.id, "camera") { return; }
        self.build_idproperties(camera);
        self.build_parameters(camera.id);
        self.build_animdata(camera);
        for referenced in &camera.referenced_ids {
            self.build_id(referenced);
            self.rel(Key::comp(referenced.id, "TRANSFORM"),
                     Key::comp(camera.id, "PARAMETERS"), "Camera DOF");
            self.rel(Key::comp(referenced.id, "BONE"),
                     Key::comp(camera.id, "PARAMETERS"),
                     "Camera DOF subtarget");
        }
    }

    pub fn build_light(&mut self, light: &Datablock) {
        if self.check_is_built_and_tag(light.id, "light") { return; }
        self.build_idproperties(light);
        self.build_parameters(light.id);
        self.build_animdata(light);
        self.rel(Key::comp(light.id, "PARAMETERS"),
                 Key::op(light.id, "SHADING", "LIGHT_UPDATE"),
                 "Light Shading Parameters");
        if let Some(tree) = &light.node_tree {
            self.build_nested_nodetree(light.id, tree);
            self.rel(Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     Key::comp(light.id, "PARAMETERS"),
                     "NTree->Light Parameters");
        }
    }

    pub fn build_nodetree_socket(&mut self, socket_targets: &[Datablock]) {
        for target in socket_targets {
            self.build_id(target);
        }
    }

    pub fn build_nodetree(&mut self, tree: &Datablock) {
        if self.check_is_built_and_tag(tree.id, "nodetree") { return; }
        self.build_idproperties(tree);
        self.build_parameters(tree.id);
        self.build_animdata(tree);
        self.rel(Key::comp(tree.id, "COPY_ON_EVAL"),
                 Key::op(tree.id, "NTREE_GEOMETRY_PREPROCESS",
                         "NTREE_GEOMETRY_PREPROCESS"),
                 "Copy-on-Eval -> Preprocess");
        self.rel(Key::op(tree.id, "NTREE_GEOMETRY_PREPROCESS",
                         "NTREE_GEOMETRY_PREPROCESS"),
                 Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                 "Preprocess -> Output");
        self.build_nodetree_socket(&tree.referenced_ids);
        for referenced in &tree.referenced_ids {
            let description = match referenced.code.as_str() {
                "MA" => "Material -> Node",
                "TE" => "Texture -> Node",
                "IM" => "Image -> Node",
                "OB" => "Object Transform -> Node",
                "MS" => "Mask -> Node",
                "MC" => "Clip -> Node",
                "VF" => "VFont -> Node",
                "SO" => "Sound -> Node",
                _ => "Datablock -> Node",
            };
            self.rel(Key::comp(referenced.id, "PARAMETERS"),
                     Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     description);
        }
    }

    pub fn build_material(&mut self, material: &Datablock,
                          owner: Option<u64>) {
        if let Some(owner) = owner {
            self.rel(Key::op(material.id, "SHADING", "MATERIAL_UPDATE"),
                     Key::comp(owner, "SHADING"), "Material -> Owner Shading");
        }
        if self.check_is_built_and_tag(material.id, "material") { return; }
        self.build_idproperties(material);
        self.build_parameters(material.id);
        self.build_animdata(material);
        self.rel(Key::comp(material.id, "PARAMETERS"),
                 Key::op(material.id, "SHADING", "MATERIAL_UPDATE"),
                 "Material's parameters");
        if let Some(tree) = &material.node_tree {
            self.build_nested_nodetree(material.id, tree);
            self.rel(Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     Key::op(material.id, "SHADING", "MATERIAL_UPDATE"),
                     "Material's NTree");
        }
    }

    pub fn build_materials(&mut self, owner: u64,
                           materials: &[Option<Datablock>]) {
        for material in materials.iter().flatten() {
            self.build_material(material, Some(owner));
        }
    }

    pub fn build_texture(&mut self, texture: &Datablock) {
        if self.check_is_built_and_tag(texture.id, "texture") { return; }
        self.build_idproperties(texture);
        self.build_parameters(texture.id);
        self.build_animdata(texture);
        if let Some(tree) = &texture.node_tree {
            self.build_nested_nodetree(texture.id, tree);
            self.rel(Key::op(tree.id, "NTREE_OUTPUT", "NTREE_OUTPUT"),
                     Key::comp(texture.id, "PARAMETERS"), "Texture's NTree");
        }
        if let Some(image) = &texture.image {
            self.build_image(image);
            self.rel(Key::comp(image.id, "IMAGE_ANIMATION"),
                     Key::comp(texture.id, "PARAMETERS"), "Texture Image");
        }
        self.rel(Key::comp(texture.id, "ANIMATION"),
                 Key::comp(texture.id, "PARAMETERS"), "Datablock Animation");
    }

    pub fn build_image(&mut self, image: &Datablock) {
        if self.check_is_built_and_tag(image.id, "image") { return; }
        self.build_idproperties(image);
        self.build_parameters(image.id);
    }

    pub fn build_cachefile(&mut self, cache_file: &Datablock) {
        if self.check_is_built_and_tag(cache_file.id, "cachefile") { return; }
        self.build_idproperties(cache_file);
        self.build_parameters(cache_file.id);
        self.build_animdata(cache_file);
        self.rel(Key::comp(cache_file.id, "ANIMATION"),
                 Key::op(cache_file.id, "CACHE", "FILE_CACHE_UPDATE"),
                 "Datablock Animation");
        self.add_time_relation(
            Key::op(cache_file.id, "CACHE", "FILE_CACHE_UPDATE"),
            "TimeSrc -> Cache File Eval", 0);
    }

    pub fn build_mask(&mut self, mask: &Datablock) {
        if self.check_is_built_and_tag(mask.id, "mask") { return; }
        self.build_idproperties(mask);
        self.build_parameters(mask.id);
        self.build_animdata(mask);
        self.add_time_relation(
            Key::op(mask.id, "PARAMETERS", "MASK_ANIMATION"),
            "TimeSrc -> Mask Animation", 0);
        self.rel(Key::op(mask.id, "PARAMETERS", "MASK_ANIMATION"),
                 Key::op(mask.id, "PARAMETERS", "MASK_EVAL"),
                 "Mask Animation -> Mask Eval");
        for referenced in &mask.referenced_ids {
            self.build_id(referenced);
            self.rel(Key::comp(referenced.id, "PARAMETERS"),
                     Key::op(mask.id, "PARAMETERS", "MASK_EVAL"),
                     "Movie Clip -> Mask Eval");
        }
    }

    pub fn build_freestyle_linestyle(&mut self, linestyle: &Datablock) {
        if self.check_is_built_and_tag(linestyle.id, "freestyle") { return; }
        self.build_idproperties(linestyle);
        self.build_parameters(linestyle.id);
        self.build_animdata(linestyle);
        if let Some(tree) = &linestyle.node_tree {
            self.build_nodetree(tree);
        }
    }

    pub fn build_movieclip(&mut self, clip: &Datablock) {
        if self.check_is_built_and_tag(clip.id, "movieclip") { return; }
        self.build_idproperties(clip);
        self.build_parameters(clip.id);
        self.build_animdata(clip);
        self.add_time_relation(
            Key::op(clip.id, "PARAMETERS", "MOVIECLIP_EVAL"),
            "TimeSrc -> Movie Clip Eval", 0);
    }

    pub fn build_lightprobe(&mut self, probe: &Datablock) {
        if self.check_is_built_and_tag(probe.id, "lightprobe") { return; }
        self.build_idproperties(probe);
        self.build_parameters(probe.id);
        self.build_animdata(probe);
    }

    pub fn build_speaker(&mut self, speaker: &Datablock) {
        if self.check_is_built_and_tag(speaker.id, "speaker") { return; }
        self.build_idproperties(speaker);
        self.build_parameters(speaker.id);
        self.build_animdata(speaker);
        if let Some(sound) = &speaker.sound {
            self.build_sound(sound);
            self.rel(Key::op(sound.id, "AUDIO", "SOUND_EVAL"),
                     Key::op(speaker.id, "AUDIO", "SPEAKER_EVAL"),
                     "Sound -> Speaker");
        }
    }

    pub fn build_sound(&mut self, sound: &Datablock) {
        if self.check_is_built_and_tag(sound.id, "sound") { return; }
        self.build_idproperties(sound);
        self.build_parameters(sound.id);
        self.build_animdata(sound);
        self.rel(Key::comp(sound.id, "PARAMETERS"),
                 Key::op(sound.id, "AUDIO", "SOUND_EVAL"),
                 "Parameters -> Audio");
    }

    /// One sequencer strip's dependencies.
    pub fn strip_build_prop(&mut self, scene: &Datablock, strip: &Datablock) {
        self.build_idproperties(strip);
        self.build_animdata(strip);
        for referenced in &strip.referenced_ids {
            self.build_id(referenced);
            let description = match referenced.code.as_str() {
                "SO" => "Sound -> Sequencer",
                "SC" => "Sequence Scene -> Sequencer",
                "NT" => "Effect's Node Group",
                _ => "Strip Dependency -> Sequencer",
            };
            self.rel(Key::comp(referenced.id, "PARAMETERS"),
                     Key::op(scene.id, "SEQUENCER", "SEQUENCES_EVAL"),
                     description);
        }
    }

    pub fn build_scene_sequencer(&mut self, scene: &Datablock,
                                 strips: &[Datablock]) {
        if self.check_is_built_and_tag(scene.id, "sequencer") { return; }
        for strip in strips {
            self.strip_build_prop(scene, strip);
        }
        self.build_scene_audio(scene);
        self.rel(Key::op(scene.id, "SEQUENCER", "SEQUENCES_EVAL"),
                 Key::comp(scene.id, "AUDIO"), "Sequencer -> Audio");
        self.rel(Key::op(scene.id, "SEQUENCER", "SEQUENCES_EVAL"),
                 Key::op(scene.id, "AUDIO", "AUDIO_CACHE_INVALIDATE"),
                 "Sequencer -> Audio Cache");
    }

    pub fn build_scene_audio(&mut self, scene: &Datablock) {
        if self.check_is_built_and_tag(scene.id, "scene_audio") { return; }
        self.rel(Key::op(scene.id, "AUDIO", "AUDIO_ENTRY"),
                 Key::op(scene.id, "AUDIO", "AUDIO_VOLUME"),
                 "Audio Entry -> Volume");
        self.rel(Key::op(scene.id, "AUDIO", "AUDIO_VOLUME"),
                 Key::comp(scene.id, "AUDIO"), "Audio Volume -> Sound");
        self.rel(Key::op(scene.id, "AUDIO", "AUDIO_VOLUME"),
                 Key::op(scene.id, "AUDIO", "AUDIO_CACHE_INVALIDATE"),
                 "Audio Volume -> Audio Cache");
    }

    pub fn build_scene_speakers(&mut self, _scene: &Datablock,
                                speakers: &[ObjectDesc]) {
        for speaker in speakers {
            self.build_object(speaker);
        }
    }

    pub fn build_scene_audio_cache_invalidation_relations(
        &mut self, scenes: &[Datablock],
    ) {
        for scene in scenes {
            self.rel(Key::op(scene.id, "SEQUENCER", "SEQUENCES_EVAL"),
                     Key::op(scene.id, "AUDIO", "AUDIO_CACHE_INVALIDATE"),
                     "Sequencer -> Audio Cache Invalidate");
        }
    }

    pub fn build_vfont(&mut self, vfont: &Datablock) {
        if self.check_is_built_and_tag(vfont.id, "vfont") { return; }
        self.build_idproperties(vfont);
        self.build_parameters(vfont.id);
    }

    pub fn build_dynamic_override(&mut self, dynamic_override: &Datablock) {
        if self.check_is_built_and_tag(dynamic_override.id, "dynoverride") {
            return;
        }
        self.build_idproperties(dynamic_override);
        self.build_parameters(dynamic_override.id);
        self.build_animdata(dynamic_override);
        for referenced in &dynamic_override.referenced_ids {
            self.build_id(referenced);
        }
    }

    pub fn build_nested_datablock(&mut self, owner: u64, block: &Datablock,
                                  flush_cow_changes: bool) {
        self.build_id(block);
        let flags = if flush_cow_changes { 0 } else { RELATION_FLAG_NO_FLUSH };
        self.relf(Key::comp(owner, "COPY_ON_EVAL"),
                  Key::comp(block.id, "COPY_ON_EVAL"), "Eval Order", flags);
    }
    pub fn build_nested_nodetree(&mut self, owner: u64, tree: &Datablock) {
        self.build_nested_datablock(owner, tree, true);
    }
    pub fn build_nested_shapekey(&mut self, owner: u64, key: &Datablock) {
        self.build_nested_datablock(owner, key, true);
    }

    pub fn build_copy_on_write_relations(&mut self, id_nodes: &[Datablock]) {
        for id_node in id_nodes {
            self.build_copy_on_write_relations_for_id(id_node);
        }
    }

    pub fn build_copy_on_write_relations_for_id(&mut self, block: &Datablock) {
        // Copy-on-eval precedes every other component of the ID; the
        // animation component additionally orders after parameters
        // entry in the upstream "fluxgate" arrangement.
        for component in ["PARAMETERS", "ANIMATION", "TRANSFORM", "GEOMETRY",
                          "SHADING", "VISIBILITY"] {
            self.rel(Key::comp(block.id, "COPY_ON_EVAL"),
                     Key::comp(block.id, component), "Eval Order");
        }
        self.rel(Key::op(block.id, "PARAMETERS", "PARAMETERS_ENTRY"),
                 Key::op(block.id, "ANIMATION", "ANIMATION_ENTRY"),
                 "Fluxgate capacitor hack");
    }

    /// Modifier/constraint ID walks: every referenced ID gets built.
    pub fn modifier_walk(&mut self, referenced: &[Datablock]) {
        for block in referenced {
            self.build_id(block);
        }
    }
    pub fn constraint_walk(&mut self, referenced: &[Datablock],
                           is_reference: bool) {
        if is_reference {
            for block in referenced {
                self.build_id(block);
            }
        }
    }
}

/// Latter of two modifiers in stack order (by position).
pub fn get_latter_modifier<'a>(md1: &'a ModifierDesc, md2: &'a ModifierDesc,
                               order: &HashMap<String, usize>)
    -> &'a ModifierDesc
{
    let pos = |m: &ModifierDesc| order.get(&m.name).copied().unwrap_or(0);
    if pos(md1) >= pos(md2) { md1 } else { md2 }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn descriptions(b: &DepsgraphRelationBuilder) -> Vec<&str> {
        b.relations.iter().map(|r| r.description.as_str()).collect()
    }
    #[test]
    fn time_dependence_rules() {
        let target = DriverTarget {
            id_code: "SC".into(), rna_path: Some("frame_current".into()),
            ..Default::default()
        };
        assert!(is_time_dependent_scene_driver_target(&target));
        let driver = Driver {
            variables: vec![DriverVariable { targets: vec![target] }],
            ..Default::default()
        };
        assert!(driver_depends_on_time(&driver));
        let hair = ParticleSystemDesc { settings_type: PART_HAIR, ..Default::default() };
        assert!(!particle_system_depends_on_time(&hair));
        let emitter = ParticleSystemDesc { settings_type: 0, ..Default::default() };
        assert!(particle_system_depends_on_time(&emitter));
    }
    #[test]
    fn object_build_wires_transform_and_once_only() {
        let mut b = DepsgraphRelationBuilder::new(1, 2);
        let object = ObjectDesc {
            id: 10, object_type: OB_MESH,
            data: Some(Datablock::new(11, "ME")),
            modifiers: vec![ModifierDesc { name: "Subsurf".into(),
                                           show_viewport: true,
                                           show_render: true,
                                           ..Default::default() }],
            ..Default::default()
        };
        b.build_object(&object);
        let count = b.relations.len();
        assert!(descriptions(&b).contains(&"Transform Init"));
        assert!(descriptions(&b).contains(&"modifier stack order")
                || descriptions(&b).contains(&"Modifier"));
        b.build_object(&object);
        assert_eq!(b.relations.len(), count);
        assert!(b.get_built_ids().contains(&10));
    }
    #[test]
    fn driver_unshare_and_dispatch() {
        let mut b = DepsgraphRelationBuilder::new(1, 2);
        let mut block = Datablock::new(10, "OB");
        block.has_animdata = true;
        block.drivers = vec![Driver {
            rna_path: "location".into(), data_path_maybe_shared: true,
            expression_depends_on_time: true, ..Default::default()
        }];
        b.build_drivers_and_dynamic_overrides(&block);
        let desc = descriptions(&b);
        assert!(desc.contains(&"Un-share shared data before drivers"));
        assert!(desc.contains(&"TimeSrc -> Driver"));
        b.build_id(&Datablock::new(20, "MA"));
        assert!(b.get_built_ids().contains(&20));
    }
    #[test]
    fn copy_on_write_ordering() {
        let mut b = DepsgraphRelationBuilder::new(1, 2);
        b.build_copy_on_write_relations(&[Datablock::new(10, "OB")]);
        assert!(descriptions(&b).contains(&"Eval Order"));
        assert!(descriptions(&b).contains(&"Fluxgate capacitor hack"));
    }
}
