//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node.hh";
pub const ORIGINAL_LINES: usize = 231;
pub const STATUS: &str = "written";

/// Structural level of a node in the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeClass {
    Generic = 0,
    Component = 1,
    Operation = 2,
}
impl NodeClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Generic => "GENERIC",
            Self::Component => "COMPONENT",
            Self::Operation => "OPERATION",
        }
    }
}

/// Kind of depsgraph node. Discriminants follow the upstream declaration
/// order, which `get_class` relies on (types below `Parameters` are
/// generic, `Operation` is its own class, the rest are components).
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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Undefined => "UNDEFINED",
            Self::Operation => "OPERATION",
            Self::Timesource => "TIMESOURCE",
            Self::IdRef => "ID_REF",
            Self::Parameters => "PARAMETERS",
            Self::Animation => "ANIMATION",
            Self::Transform => "TRANSFORM",
            Self::Geometry => "GEOMETRY",
            Self::Sequencer => "SEQUENCER",
            Self::Compositor => "COMPOSITOR",
            Self::LayerCollections => "LAYER_COLLECTIONS",
            Self::CopyOnEval => "COPY_ON_EVAL",
            Self::ObjectFromLayer => "OBJECT_FROM_LAYER",
            Self::Hierarchy => "HIERARCHY",
            Self::Audio => "AUDIO",
            Self::Armature => "ARMATURE",
            Self::GenericDatablock => "GENERIC_DATABLOCK",
            Self::Scene => "SCENE",
            Self::Visibility => "VISIBILITY",
            Self::EvalPose => "EVAL_POSE",
            Self::Bone => "BONE",
            Self::ParticleSystem => "PARTICLE_SYSTEM",
            Self::ParticleSettings => "PARTICLE_SETTINGS",
            Self::Shading => "SHADING",
            Self::PointCache => "POINT_CACHE",
            Self::ImageAnimation => "IMAGE_ANIMATION",
            Self::Cache => "CACHE",
            Self::BatchCache => "BATCH_CACHE",
            Self::Instancing => "INSTANCING",
            Self::Synchronization => "SYNCHRONIZATION",
            Self::NtreeOutput => "NTREE_OUTPUT",
            Self::NtreeGeometryPreprocess => "NTREE_GEOMETRY_PREPROCESS",
            Self::NumTypes => "SpecialCase",
        }
    }
    pub fn from_index(index: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|t| *t as i32 == index)
    }
    pub fn class(self) -> NodeClass {
        if self == Self::Operation {
            NodeClass::Operation
        } else if (self as i32) < (Self::Parameters as i32) {
            NodeClass::Generic
        } else {
            NodeClass::Component
        }
    }
    pub fn is_component(self) -> bool { self.class() == NodeClass::Component }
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

/// Static description registered for each concrete node kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    pub node_type: NodeType,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
}
impl TypeInfo {
    pub const fn new(node_type: NodeType, type_name: &'static str) -> Self {
        Self { node_type, type_name, id_recalc_tag: 0 }
    }
    pub const fn with_recalc_tag(mut self, tag: i32) -> Self {
        self.id_recalc_tag = tag;
        self
    }
}

/// Per-node evaluation timing statistics.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NodeStats {
    pub current_time: f64,
    total_time: f64,
    samples: u64,
}
impl NodeStats {
    pub fn reset(&mut self) { *self = Self::default(); }
    /// Clear only the current-evaluation counter, keeping the average.
    pub fn reset_current(&mut self) { self.current_time = 0.0; }
    pub fn record(&mut self, seconds: f64) {
        self.current_time += seconds;
        self.total_time += seconds;
        self.samples += 1;
    }
    pub fn average_time(&self) -> f64 {
        if self.samples == 0 { 0.0 } else { self.total_time / self.samples as f64 }
    }
}

pub type RelationIndex = usize;

/// Base node data shared by every node kind. Relations are indices into
/// the graph-owned relation list rather than raw pointers.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: NodeType,
    pub inlinks: Vec<RelationIndex>,
    pub outlinks: Vec<RelationIndex>,
    pub stats: NodeStats,
    /// Scratch flags for traversal algorithms; each user cleans up.
    pub custom_flags: i32,
}
impl Node {
    pub fn new(node_type: NodeType, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            node_type,
            inlinks: Vec::new(),
            outlinks: Vec::new(),
            stats: NodeStats::default(),
            custom_flags: 0,
        }
    }
    pub fn identifier(&self) -> String {
        format!("{} : {}", self.node_type.as_str(), self.name)
    }
    pub fn class(&self) -> NodeClass { self.node_type.class() }
}

/// Trait form of the upstream virtual interface.
pub trait DepsNode {
    fn node(&self) -> &Node;
    fn identifier(&self) -> String { self.node().identifier() }
    fn entry_operation(&self) -> Option<usize> { None }
    fn exit_operation(&self) -> Option<usize> { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classes_and_names() {
        assert_eq!(NodeType::Operation.class(), NodeClass::Operation);
        assert_eq!(NodeType::Timesource.class(), NodeClass::Generic);
        assert_eq!(NodeType::Geometry.class(), NodeClass::Component);
        assert_eq!(NodeType::IdRef.as_str(), "ID_REF");
        assert_eq!(NodeType::NumTypes as i32, 32);
        assert_eq!(NodeType::from_index(7), Some(NodeType::Geometry));
    }
    #[test]
    fn stats_average_survives_reset_current() {
        let mut s = NodeStats::default();
        s.record(2.0);
        s.record(4.0);
        s.reset_current();
        assert_eq!(s.current_time, 0.0);
        assert_eq!(s.average_time(), 3.0);
        s.reset();
        assert_eq!(s.average_time(), 0.0);
    }
}
