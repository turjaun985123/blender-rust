//! Lookup keys for graph nodes: time source, component, operation
//! (plus a persistent, owning variant) and RNA-path keys. Enum
//! order/values verified against deg_node.hh / deg_node_operation.hh.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_key.h";
pub const ORIGINAL_LINES: usize = 183;
pub const STATUS: &str = "written-partial: RNAPathKey path resolution via RNA omitted (caller supplies resolved pointer/property); key types and identifiers implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum NodeType {
    #[default]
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
            Self::NumTypes => "NUM_TYPES",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum OperationCode {
    #[default]
    Operation = 0,
    IdProperty = 1,
    ParametersEntry = 2,
    ParametersEval = 3,
    ParametersExit = 4,
    Visibility = 5,
    Hierarchy = 6,
    AnimationEntry = 7,
    AnimationEval = 8,
    AnimationExit = 9,
    Driver = 10,
    DriverUnshare = 11,
    SceneEval = 12,
    AudioCacheInvalidate = 13,
    AudioEntry = 14,
    AudioVolume = 15,
    ObjectFromLayerEntry = 16,
    ObjectBaseFlags = 17,
    ObjectFromLayerExit = 18,
    Dimensions = 19,
    TransformInit = 20,
    TransformLocal = 21,
    TransformParent = 22,
    TransformConstraints = 23,
    TransformEval = 24,
    TransformSimulationInit = 25,
    TransformFinal = 26,
    RigidbodyRebuild = 27,
    RigidbodySim = 28,
    RigidbodyTransformCopy = 29,
    GeometryEvalInit = 30,
    Modifier = 31,
    GeometryEval = 32,
    GeometryEvalDone = 33,
    GeometryShapekey = 34,
    LightProbeEval = 35,
    SpeakerEval = 36,
    SoundEval = 37,
    ArmatureEval = 38,
    PoseInit = 39,
    PoseInitIk = 40,
    PoseCleanup = 41,
    PoseDone = 42,
    PoseIkSolver = 43,
    PoseSplineIkSolver = 44,
    BoneLocal = 45,
    BonePoseParent = 46,
    BoneConstraints = 47,
    BoneReady = 48,
    BoneDone = 49,
    BoneSegments = 50,
    BoneVisibility = 51,
    ParticleSystemInit = 52,
    ParticleSystemEval = 53,
    ParticleSystemDone = 54,
    ParticleSettingsInit = 55,
    ParticleSettingsEval = 56,
    ParticleSettingsReset = 57,
    PointCacheReset = 58,
    FileCacheUpdate = 59,
    ViewLayerEval = 60,
    CopyOnEval = 61,
    Shading = 62,
    ShadingDone = 63,
    MaterialUpdate = 64,
    LightUpdate = 65,
    WorldUpdate = 66,
    LightLinkingUpdate = 67,
    NtreeOutput = 68,
    NtreeGeometryPreprocess = 69,
    GeometrySelectUpdate = 70,
    MaskAnimation = 71,
    MaskEval = 72,
    MovieclipEval = 73,
    ImageAnimation = 74,
    SynchronizeToOriginal = 75,
    GenericDatablockUpdate = 76,
    SequencesEval = 77,
    CompositorEval = 78,
    Instancer = 79,
    Instance = 80,
    InstanceGeometry = 81,
}
impl OperationCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Operation => "OPERATION",
            Self::IdProperty => "ID_PROPERTY",
            Self::ParametersEntry => "PARAMETERS_ENTRY",
            Self::ParametersEval => "PARAMETERS_EVAL",
            Self::ParametersExit => "PARAMETERS_EXIT",
            Self::Visibility => "VISIBILITY",
            Self::Hierarchy => "HIERARCHY",
            Self::AnimationEntry => "ANIMATION_ENTRY",
            Self::AnimationEval => "ANIMATION_EVAL",
            Self::AnimationExit => "ANIMATION_EXIT",
            Self::Driver => "DRIVER",
            Self::DriverUnshare => "DRIVER_UNSHARE",
            Self::SceneEval => "SCENE_EVAL",
            Self::AudioCacheInvalidate => "AUDIO_CACHE_INVALIDATE",
            Self::AudioEntry => "AUDIO_ENTRY",
            Self::AudioVolume => "AUDIO_VOLUME",
            Self::ObjectFromLayerEntry => "OBJECT_FROM_LAYER_ENTRY",
            Self::ObjectBaseFlags => "OBJECT_BASE_FLAGS",
            Self::ObjectFromLayerExit => "OBJECT_FROM_LAYER_EXIT",
            Self::Dimensions => "DIMENSIONS",
            Self::TransformInit => "TRANSFORM_INIT",
            Self::TransformLocal => "TRANSFORM_LOCAL",
            Self::TransformParent => "TRANSFORM_PARENT",
            Self::TransformConstraints => "TRANSFORM_CONSTRAINTS",
            Self::TransformEval => "TRANSFORM_EVAL",
            Self::TransformSimulationInit => "TRANSFORM_SIMULATION_INIT",
            Self::TransformFinal => "TRANSFORM_FINAL",
            Self::RigidbodyRebuild => "RIGIDBODY_REBUILD",
            Self::RigidbodySim => "RIGIDBODY_SIM",
            Self::RigidbodyTransformCopy => "RIGIDBODY_TRANSFORM_COPY",
            Self::GeometryEvalInit => "GEOMETRY_EVAL_INIT",
            Self::Modifier => "MODIFIER",
            Self::GeometryEval => "GEOMETRY_EVAL",
            Self::GeometryEvalDone => "GEOMETRY_EVAL_DONE",
            Self::GeometryShapekey => "GEOMETRY_SHAPEKEY",
            Self::LightProbeEval => "LIGHT_PROBE_EVAL",
            Self::SpeakerEval => "SPEAKER_EVAL",
            Self::SoundEval => "SOUND_EVAL",
            Self::ArmatureEval => "ARMATURE_EVAL",
            Self::PoseInit => "POSE_INIT",
            Self::PoseInitIk => "POSE_INIT_IK",
            Self::PoseCleanup => "POSE_CLEANUP",
            Self::PoseDone => "POSE_DONE",
            Self::PoseIkSolver => "POSE_IK_SOLVER",
            Self::PoseSplineIkSolver => "POSE_SPLINE_IK_SOLVER",
            Self::BoneLocal => "BONE_LOCAL",
            Self::BonePoseParent => "BONE_POSE_PARENT",
            Self::BoneConstraints => "BONE_CONSTRAINTS",
            Self::BoneReady => "BONE_READY",
            Self::BoneDone => "BONE_DONE",
            Self::BoneSegments => "BONE_SEGMENTS",
            Self::BoneVisibility => "BONE_VISIBILITY",
            Self::ParticleSystemInit => "PARTICLE_SYSTEM_INIT",
            Self::ParticleSystemEval => "PARTICLE_SYSTEM_EVAL",
            Self::ParticleSystemDone => "PARTICLE_SYSTEM_DONE",
            Self::ParticleSettingsInit => "PARTICLE_SETTINGS_INIT",
            Self::ParticleSettingsEval => "PARTICLE_SETTINGS_EVAL",
            Self::ParticleSettingsReset => "PARTICLE_SETTINGS_RESET",
            Self::PointCacheReset => "POINT_CACHE_RESET",
            Self::FileCacheUpdate => "FILE_CACHE_UPDATE",
            Self::ViewLayerEval => "VIEW_LAYER_EVAL",
            Self::CopyOnEval => "COPY_ON_EVAL",
            Self::Shading => "SHADING",
            Self::ShadingDone => "SHADING_DONE",
            Self::MaterialUpdate => "MATERIAL_UPDATE",
            Self::LightUpdate => "LIGHT_UPDATE",
            Self::WorldUpdate => "WORLD_UPDATE",
            Self::LightLinkingUpdate => "LIGHT_LINKING_UPDATE",
            Self::NtreeOutput => "NTREE_OUTPUT",
            Self::NtreeGeometryPreprocess => "NTREE_GEOMETRY_PREPROCESS",
            Self::GeometrySelectUpdate => "GEOMETRY_SELECT_UPDATE",
            Self::MaskAnimation => "MASK_ANIMATION",
            Self::MaskEval => "MASK_EVAL",
            Self::MovieclipEval => "MOVIECLIP_EVAL",
            Self::ImageAnimation => "IMAGE_ANIMATION",
            Self::SynchronizeToOriginal => "SYNCHRONIZE_TO_ORIGINAL",
            Self::GenericDatablockUpdate => "GENERIC_DATABLOCK_UPDATE",
            Self::SequencesEval => "SEQUENCES_EVAL",
            Self::CompositorEval => "COMPOSITOR_EVAL",
            Self::Instancer => "INSTANCER",
            Self::Instance => "INSTANCE",
            Self::InstanceGeometry => "INSTANCE_GEOMETRY",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RnaPointerSource {
    #[default]
    Entry,
    Exit,
}

/// ID identity plus its display name (upstream used `id->name`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdRef {
    pub id: u64,
    pub name: String,
}
impl IdRef {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimeSourceKey;
impl TimeSourceKey {
    pub fn identifier(&self) -> String {
        "TimeSourceKey".to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ComponentKey {
    pub id: Option<IdRef>,
    pub node_type: NodeType,
    pub name: String,
}
impl ComponentKey {
    pub fn new(id: Option<IdRef>, node_type: NodeType, name: impl Into<String>) -> Self {
        Self { id, node_type, name: name.into() }
    }
    pub fn identifier(&self) -> String {
        let idname = self.id.as_ref().map_or("<None>", |id| id.name.as_str());
        let mut result = format!("ComponentKey({idname}, {}", self.node_type.as_str());
        if !self.name.is_empty() {
            result.push_str(&format!(", '{}'", self.name));
        }
        result.push(')');
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: Option<IdRef>,
    pub component_type: NodeType,
    pub component_name: String,
    pub opcode: OperationCode,
    pub name: String,
    pub name_tag: i32,
}
impl Default for OperationKey {
    fn default() -> Self {
        Self {
            id: None,
            component_type: NodeType::Undefined,
            component_name: String::new(),
            opcode: OperationCode::Operation,
            name: String::new(),
            name_tag: -1,
        }
    }
}
impl OperationKey {
    pub fn named(id: Option<IdRef>, component_type: NodeType, name: impl Into<String>, name_tag: i32) -> Self {
        Self { id, component_type, name: name.into(), name_tag, ..Self::default() }
    }
    pub fn named_in_component(
        id: Option<IdRef>,
        component_type: NodeType,
        component_name: impl Into<String>,
        name: impl Into<String>,
        name_tag: i32,
    ) -> Self {
        Self {
            id,
            component_type,
            component_name: component_name.into(),
            name: name.into(),
            name_tag,
            ..Self::default()
        }
    }
    pub fn with_opcode(id: Option<IdRef>, component_type: NodeType, opcode: OperationCode) -> Self {
        Self { id, component_type, opcode, ..Self::default() }
    }
    pub fn with_opcode_in_component(
        id: Option<IdRef>,
        component_type: NodeType,
        component_name: impl Into<String>,
        opcode: OperationCode,
    ) -> Self {
        Self { id, component_type, component_name: component_name.into(), opcode, ..Self::default() }
    }
    pub fn full(
        id: Option<IdRef>,
        component_type: NodeType,
        component_name: impl Into<String>,
        opcode: OperationCode,
        name: impl Into<String>,
        name_tag: i32,
    ) -> Self {
        Self {
            id,
            component_type,
            component_name: component_name.into(),
            opcode,
            name: name.into(),
            name_tag,
        }
    }
    pub fn identifier(&self) -> String {
        let mut result = format!(
            "OperationKey(type: {}, component name: '{}', operation code: {}",
            self.component_type.as_str(),
            self.component_name,
            self.opcode.as_str()
        );
        if !self.name.is_empty() {
            result.push_str(&format!(", '{}'", self.name));
        }
        result.push(')');
        result
    }
}

/// Owning operation key: names are copied, so it stays valid after
/// the graph/database is gone. (In Rust the plain key already owns
/// its strings; this wrapper marks the persistent intent and is
/// built from a live operation description.)
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersistentOperationKey {
    key: OperationKey,
}
impl PersistentOperationKey {
    pub fn from_operation(
        id: IdRef,
        component_type: NodeType,
        component_name: &str,
        opcode: OperationCode,
        name: &str,
        name_tag: i32,
    ) -> Self {
        Self {
            key: OperationKey::full(
                Some(id),
                component_type,
                component_name.to_string(),
                opcode,
                name.to_string(),
                name_tag,
            ),
        }
    }
    pub fn as_operation_key(&self) -> &OperationKey {
        &self.key
    }
    pub fn identifier(&self) -> String {
        self.key.identifier()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerRna {
    pub owner_id: u64,
    pub data: usize,
    pub type_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaPathKey {
    pub id: Option<IdRef>,
    pub ptr: PointerRna,
    /// Property identity plus identifier name, if resolved.
    pub prop: Option<(u64, String)>,
    pub source: RnaPointerSource,
}
impl RnaPathKey {
    pub fn from_resolved(
        id: Option<IdRef>,
        ptr: PointerRna,
        prop: Option<(u64, String)>,
        source: RnaPointerSource,
    ) -> Self {
        Self { id, ptr, prop, source }
    }
    /// Failed resolution: empty pointer, no property.
    pub fn unresolved(id: Option<IdRef>, source: RnaPointerSource) -> Self {
        Self { id, ptr: PointerRna::default(), prop: None, source }
    }
    pub fn identifier(&self) -> String {
        let id_name = self.id.as_ref().map_or("<No ID>", |id| id.name.as_str());
        let prop_name = self.prop.as_ref().map_or("<No Prop>", |(_, n)| n.as_str());
        format!("RnaPathKey(id: {id_name}, prop: '{prop_name}')")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_values_match_upstream_order() {
        assert_eq!(NodeType::Undefined as i32, 0);
        assert_eq!(NodeType::Bone as i32, 20);
        assert_eq!(NodeType::NumTypes as i32, 32);
        assert_eq!(OperationCode::Operation as i32, 0);
        assert_eq!(OperationCode::BoneLocal as i32, 45);
        assert_eq!(OperationCode::InstanceGeometry as i32, 81);
        assert_eq!(NodeType::EvalPose.as_str(), "EVAL_POSE");
    }

    #[test]
    fn identifiers() {
        assert_eq!(TimeSourceKey.identifier(), "TimeSourceKey");
        let comp = ComponentKey::new(
            Some(IdRef::new(1, "OBCube")),
            NodeType::Bone,
            "spine",
        );
        assert_eq!(comp.identifier(), "ComponentKey(OBCube, BONE, 'spine')");
        let anon = ComponentKey::default();
        assert_eq!(anon.identifier(), "ComponentKey(<None>, UNDEFINED)");
        let op = OperationKey::full(
            None,
            NodeType::Geometry,
            "",
            OperationCode::Modifier,
            "Subdiv",
            0,
        );
        assert!(op.identifier().contains("operation code: MODIFIER"));
        assert!(op.identifier().contains("'Subdiv'"));
    }

    #[test]
    fn persistent_key_owns_names() {
        let key = PersistentOperationKey::from_operation(
            IdRef::new(2, "OBRig"),
            NodeType::Bone,
            "arm",
            OperationCode::BoneDone,
            "",
            -1,
        );
        assert_eq!(key.as_operation_key().component_name, "arm");
        assert!(key.identifier().contains("BONE_DONE"));
    }

    #[test]
    fn rna_path_identifier() {
        let key = RnaPathKey::unresolved(None, RnaPointerSource::Entry);
        assert_eq!(key.identifier(), "RnaPathKey(id: <No ID>, prop: '<No Prop>')");
    }
}
