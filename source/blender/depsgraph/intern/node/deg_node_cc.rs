//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node.cc";
pub const ORIGINAL_LINES: usize = 330;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeClass { Generic = 0, Component = 1, Operation = 2 }
pub fn node_class_as_string(node_class: NodeClass) -> &'static str {
    match node_class {
        NodeClass::Generic => "GENERIC",
        NodeClass::Component => "COMPONENT",
        NodeClass::Operation => "OPERATION",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum NodeType {
    Undefined = 0,
    Operation = 1,
    Timesource = 2,
    IdRef = 3,
    Parameters = 4,
    Animation = 5,
    Transform = 6,
    Geometry = 7,
    Sequencer = 8,
    Compositor = 9,
    LayerCollections = 10,
    CopyOnEval = 11,
    ObjectFromLayer = 12,
    Hierarchy = 13,
    Audio = 14,
    Armature = 15,
    GenericDatablock = 16,
    Scene = 17,
    Visibility = 18,
    EvalPose = 19,
    Bone = 20,
    ParticleSystem = 21,
    ParticleSettings = 22,
    Shading = 23,
    PointCache = 24,
    ImageAnimation = 25,
    Cache = 26,
    BatchCache = 27,
    Instancing = 28,
    Synchronization = 29,
    NtreeOutput = 30,
    NtreeGeometryPreprocess = 31,
    NumTypes = 32,
}
impl NodeType {
    pub const ALL: &'static [Self] = &[Self::Undefined, Self::Operation, Self::Timesource, Self::IdRef, Self::Parameters, Self::Animation, Self::Transform, Self::Geometry, Self::Sequencer, Self::Compositor, Self::LayerCollections, Self::CopyOnEval, Self::ObjectFromLayer, Self::Hierarchy, Self::Audio, Self::Armature, Self::GenericDatablock, Self::Scene, Self::Visibility, Self::EvalPose, Self::Bone, Self::ParticleSystem, Self::ParticleSettings, Self::Shading, Self::PointCache, Self::ImageAnimation, Self::Cache, Self::BatchCache, Self::Instancing, Self::Synchronization, Self::NtreeOutput, Self::NtreeGeometryPreprocess];
}
pub fn node_type_as_string(node_type: NodeType) -> &'static str {
    match node_type {
            NodeType::Undefined => "UNDEFINED",
            NodeType::Operation => "OPERATION",
            NodeType::Timesource => "TIMESOURCE",
            NodeType::IdRef => "ID_REF",
            NodeType::Parameters => "PARAMETERS",
            NodeType::Animation => "ANIMATION",
            NodeType::Transform => "TRANSFORM",
            NodeType::Geometry => "GEOMETRY",
            NodeType::Sequencer => "SEQUENCER",
            NodeType::Compositor => "COMPOSITOR",
            NodeType::LayerCollections => "LAYER_COLLECTIONS",
            NodeType::CopyOnEval => "COPY_ON_EVAL",
            NodeType::ObjectFromLayer => "OBJECT_FROM_LAYER",
            NodeType::Hierarchy => "HIERARCHY",
            NodeType::Audio => "AUDIO",
            NodeType::Armature => "ARMATURE",
            NodeType::GenericDatablock => "GENERIC_DATABLOCK",
            NodeType::Scene => "SCENE",
            NodeType::Visibility => "VISIBILITY",
            NodeType::EvalPose => "EVAL_POSE",
            NodeType::Bone => "BONE",
            NodeType::ParticleSystem => "PARTICLE_SYSTEM",
            NodeType::ParticleSettings => "PARTICLE_SETTINGS",
            NodeType::Shading => "SHADING",
            NodeType::PointCache => "POINT_CACHE",
            NodeType::ImageAnimation => "IMAGE_ANIMATION",
            NodeType::Cache => "CACHE",
            NodeType::BatchCache => "BATCH_CACHE",
            NodeType::Instancing => "INSTANCING",
            NodeType::Synchronization => "SYNCHRONIZATION",
            NodeType::NtreeOutput => "NTREE_OUTPUT",
            NodeType::NtreeGeometryPreprocess => "NTREE_GEOMETRY_PREPROCESS",
        NodeType::NumTypes => "SpecialCase",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneComponent { Parameters, Animation, Sequencer, Compositor }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectComponent {
    Any, Parameters, Animation, Transform, Geometry, EvalPose, Bone, Shading, Cache,
}

pub fn node_type_from_scene_component(c: SceneComponent) -> NodeType {
    match c {
        SceneComponent::Parameters => NodeType::Parameters,
        SceneComponent::Animation => NodeType::Animation,
        SceneComponent::Sequencer => NodeType::Sequencer,
        SceneComponent::Compositor => NodeType::Compositor,
    }
}
/// Inverse mapping; node types with no scene-component meaning fall back
/// to Parameters, as upstream does.
pub fn node_type_to_scene_component(t: NodeType) -> SceneComponent {
    match t {
        NodeType::Parameters => SceneComponent::Parameters,
        NodeType::Animation => SceneComponent::Animation,
        NodeType::Sequencer => SceneComponent::Sequencer,
        NodeType::Compositor => SceneComponent::Compositor,
        _ => SceneComponent::Parameters,
    }
}
pub fn node_type_from_object_component(c: ObjectComponent) -> NodeType {
    match c {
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
pub fn node_type_to_object_component(t: NodeType) -> ObjectComponent {
    match t {
        NodeType::Parameters => ObjectComponent::Parameters,
        NodeType::Animation => ObjectComponent::Animation,
        NodeType::Transform => ObjectComponent::Transform,
        NodeType::Geometry => ObjectComponent::Geometry,
        NodeType::EvalPose => ObjectComponent::EvalPose,
        NodeType::Bone => ObjectComponent::Bone,
        NodeType::Shading => ObjectComponent::Shading,
        NodeType::Cache => ObjectComponent::Cache,
        _ => ObjectComponent::Parameters,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    pub node_type: NodeType,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
}
impl TypeInfo {
    pub fn new(node_type: NodeType, type_name: &'static str, id_recalc_tag: i32) -> Self {
        Self { node_type, type_name, id_recalc_tag }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stats {
    pub current_time: f64,
    total_time: f64,
    samples: u64,
}
impl Stats {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn reset_current(&mut self) { self.current_time = 0.0; }
    pub fn record(&mut self, seconds: f64) {
        self.current_time += seconds;
        self.total_time += seconds;
        self.samples += 1;
    }
    pub fn average(&self) -> f64 {
        if self.samples == 0 { 0.0 } else { self.total_time / self.samples as f64 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: NodeType,
    pub inlinks: Vec<usize>,
    pub outlinks: Vec<usize>,
    pub stats: Stats,
    pub custom_flags: i32,
}
impl Node {
    pub fn new(node_type: NodeType) -> Self {
        Self {
            name: String::new(),
            node_type,
            inlinks: Vec::new(),
            outlinks: Vec::new(),
            stats: Stats::new(),
            custom_flags: 0,
        }
    }
    pub fn identifier(&self) -> String {
        format!("{} : {}", node_type_as_string(self.node_type), self.name)
    }
    pub fn get_class(&self) -> NodeClass {
        if self.node_type == NodeType::Operation {
            NodeClass::Operation
        } else if (self.node_type as i32) < (NodeType::Parameters as i32) {
            NodeClass::Generic
        } else {
            NodeClass::Component
        }
    }
}

/// Base node kinds registered by this translation unit.
pub const BASE_NODE_TYPEINFOS: &[TypeInfo] = &[
    TypeInfo { node_type: NodeType::Timesource, type_name: "Time Source", id_recalc_tag: 0 },
    TypeInfo { node_type: NodeType::IdRef, type_name: "ID Reference", id_recalc_tag: 0 },
];
pub fn deg_register_base_depsnodes() -> &'static [TypeInfo] { BASE_NODE_TYPEINFOS }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions_round_trip() {
        for c in [SceneComponent::Parameters, SceneComponent::Animation,
                  SceneComponent::Sequencer, SceneComponent::Compositor] {
            assert_eq!(node_type_to_scene_component(node_type_from_scene_component(c)), c);
        }
        assert_eq!(node_type_from_object_component(ObjectComponent::Any), NodeType::Undefined);
        assert_eq!(node_type_to_object_component(NodeType::Bone), ObjectComponent::Bone);
        assert_eq!(node_type_as_string(NodeType::CopyOnEval), "COPY_ON_EVAL");
        assert_eq!(Node::new(NodeType::IdRef).get_class(), NodeClass::Generic);
        assert_eq!(deg_register_base_depsnodes().len(), 2);
    }
}
