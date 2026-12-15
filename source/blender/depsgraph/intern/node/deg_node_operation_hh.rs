//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_operation.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_operation.hh";
pub const ORIGINAL_LINES: usize = 311;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum OperationCode {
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
    pub const ALL: &'static [Self] = &[Self::Operation, Self::IdProperty, Self::ParametersEntry, Self::ParametersEval, Self::ParametersExit, Self::Visibility, Self::Hierarchy, Self::AnimationEntry, Self::AnimationEval, Self::AnimationExit, Self::Driver, Self::DriverUnshare, Self::SceneEval, Self::AudioCacheInvalidate, Self::AudioEntry, Self::AudioVolume, Self::ObjectFromLayerEntry, Self::ObjectBaseFlags, Self::ObjectFromLayerExit, Self::Dimensions, Self::TransformInit, Self::TransformLocal, Self::TransformParent, Self::TransformConstraints, Self::TransformEval, Self::TransformSimulationInit, Self::TransformFinal, Self::RigidbodyRebuild, Self::RigidbodySim, Self::RigidbodyTransformCopy, Self::GeometryEvalInit, Self::Modifier, Self::GeometryEval, Self::GeometryEvalDone, Self::GeometryShapekey, Self::LightProbeEval, Self::SpeakerEval, Self::SoundEval, Self::ArmatureEval, Self::PoseInit, Self::PoseInitIk, Self::PoseCleanup, Self::PoseDone, Self::PoseIkSolver, Self::PoseSplineIkSolver, Self::BoneLocal, Self::BonePoseParent, Self::BoneConstraints, Self::BoneReady, Self::BoneDone, Self::BoneSegments, Self::BoneVisibility, Self::ParticleSystemInit, Self::ParticleSystemEval, Self::ParticleSystemDone, Self::ParticleSettingsInit, Self::ParticleSettingsEval, Self::ParticleSettingsReset, Self::PointCacheReset, Self::FileCacheUpdate, Self::ViewLayerEval, Self::CopyOnEval, Self::Shading, Self::ShadingDone, Self::MaterialUpdate, Self::LightUpdate, Self::WorldUpdate, Self::LightLinkingUpdate, Self::NtreeOutput, Self::NtreeGeometryPreprocess, Self::GeometrySelectUpdate, Self::MaskAnimation, Self::MaskEval, Self::MovieclipEval, Self::ImageAnimation, Self::SynchronizeToOriginal, Self::GenericDatablockUpdate, Self::SequencesEval, Self::CompositorEval, Self::Instancer, Self::Instance, Self::InstanceGeometry];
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
    pub fn from_index(index: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| *c as i32 == index)
    }
}
pub fn operation_code_as_string(opcode: OperationCode) -> &'static str { opcode.as_str() }

pub mod operation_flag {
    pub const NEEDS_UPDATE: i32 = 1 << 0;
    pub const DIRECTLY_MODIFIED: i32 = 1 << 1;
    pub const USER_MODIFIED: i32 = 1 << 2;
    pub const PINNED: i32 = 1 << 3;
    pub const AFFECTS_VISIBILITY: i32 = 1 << 4;
    pub const MUTE: i32 = 1 << 5;
    pub const FLUSH: i32 = USER_MODIFIED;
    pub const CLEAR_ON_EVAL: i32 = DIRECTLY_MODIFIED | NEEDS_UPDATE | USER_MODIFIED;
}

pub type ComponentIndex = usize;
pub type GraphId = u64;

/// Evaluation callback: receives the graph being evaluated.
pub type DepsEvalOperationCb = Box<dyn FnMut(GraphId) + Send>;

/// Atomic operation node inside a component.
pub struct OperationNode {
    pub name: String,
    pub owner: Option<ComponentIndex>,
    pub evaluate: Option<DepsEvalOperationCb>,
    /// Inlinks still waiting before this operation may run.
    pub num_links_pending: u32,
    pub scheduled: bool,
    pub opcode: OperationCode,
    pub name_tag: i32,
    pub flag: i32,
    pub inlinks: Vec<usize>,
    pub outlinks: Vec<usize>,
}
impl OperationNode {
    pub fn new(opcode: OperationCode, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            owner: None,
            evaluate: None,
            num_links_pending: 0,
            scheduled: false,
            opcode,
            name_tag: -1,
            flag: 0,
            inlinks: Vec::new(),
            outlinks: Vec::new(),
        }
    }
    pub fn with_callback<F>(mut self, callback: F) -> Self
    where F: FnMut(GraphId) + Send + 'static {
        self.evaluate = Some(Box::new(callback));
        self
    }
    pub fn identifier(&self) -> String {
        format!("{}({})", self.opcode.as_str(), self.name)
    }
    pub fn is_noop(&self) -> bool { self.evaluate.is_none() }
    pub fn has_flag(&self, flag: i32) -> bool { self.flag & flag != 0 }
    pub fn needs_update(&self) -> bool { self.has_flag(operation_flag::NEEDS_UPDATE) }
    pub fn is_muted(&self) -> bool { self.has_flag(operation_flag::MUTE) }
    /// An operation is its own entry and exit operation.
    pub fn entry_operation(&self) -> &Self { self }
    pub fn exit_operation(&self) -> &Self { self }
    pub fn clear_flags_on_eval(&mut self) {
        self.flag &= !operation_flag::CLEAR_ON_EVAL;
    }
    pub fn run(&mut self, graph: GraphId) -> bool {
        if self.is_muted() { return false; }
        match self.evaluate.as_mut() {
            Some(cb) => { cb(graph); true }
            None => false,
        }
    }
}

pub const OPERATION_TYPEINFO: (&str, i32) = ("Operation", 0);
pub fn deg_register_operation_depsnodes() -> (&'static str, i32) { OPERATION_TYPEINFO }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opcode_names_and_flags() {
        assert_eq!(OperationCode::Operation as i32, 0);
        assert_eq!(OperationCode::InstanceGeometry.as_str(), "INSTANCE_GEOMETRY");
        assert_eq!(OperationCode::ALL.len(), 82);
        assert_eq!(operation_flag::CLEAR_ON_EVAL, 0b111);
        assert_eq!(operation_flag::FLUSH, operation_flag::USER_MODIFIED);
    }
    #[test]
    fn noop_and_run() {
        let mut op = OperationNode::new(OperationCode::Modifier, "Bevel");
        assert!(op.is_noop());
        assert_eq!(op.identifier(), "MODIFIER(Bevel)");
        assert!(!op.run(1));
        let mut op = OperationNode::new(OperationCode::Modifier, "Bevel")
            .with_callback(|_g| {});
        assert!(op.run(1));
        op.flag |= operation_flag::MUTE;
        assert!(!op.run(1));
    }
}
