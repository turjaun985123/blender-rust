//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_operation.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_operation.cc";
pub const ORIGINAL_LINES: usize = 288;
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

/// Why an update was tagged (bit mask, duplicated locally).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateSource(pub i32);
impl UpdateSource {
    pub const TIME: Self = Self(1 << 0);
    pub const USER_EDIT: Self = Self(1 << 1);
    pub const RELATIONS: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const SIDE_EFFECT_REQUEST: Self = Self(1 << 4);
}

/// Side effects tagging an operation has on the graph, returned so the
/// caller (which owns the graph) can apply them.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TagEffects {
    /// Add this operation to the graph entry-tag list.
    pub add_entry_tag: bool,
    /// Visibility tagging needs a graph-wide visibility flush.
    pub needs_visibility_flush: bool,
}

pub struct OperationNode {
    pub name: String,
    pub owner: Option<ComponentIndex>,
    pub owner_name: String,
    pub owner_is_bone: bool,
    pub has_callback: bool,
    pub num_links_pending: u32,
    pub scheduled: bool,
    pub opcode: OperationCode,
    pub name_tag: i32,
    pub flag: i32,
    pub is_entry: bool,
    pub is_exit: bool,
}
impl OperationNode {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            owner: None,
            owner_name: String::new(),
            owner_is_bone: false,
            has_callback: false,
            num_links_pending: 0,
            scheduled: false,
            opcode: OperationCode::Operation,
            name_tag: -1,
            flag: 0,
            is_entry: false,
            is_exit: false,
        }
    }
    pub fn identifier(&self) -> String {
        format!("{}({})", self.opcode.as_str(), self.name)
    }
    /// Identifier prefixed with the owner when the owner is a bone or has
    /// a distinguishing name.
    pub fn full_identifier(&self) -> String {
        if self.owner_is_bone || !self.owner_name.is_empty() {
            format!("{}/{}", self.owner_name, self.identifier())
        } else {
            self.identifier()
        }
    }
    pub fn is_noop(&self) -> bool { !self.has_callback }

    /// Tag for update: always an entry tag, always needs-update +
    /// directly-modified, plus source-specific flags.
    pub fn tag_update(&mut self, source: UpdateSource) -> TagEffects {
        let mut effects = TagEffects { add_entry_tag: true, ..Default::default() };
        if self.opcode == OperationCode::Visibility {
            effects.needs_visibility_flush = true;
        }
        self.flag |= operation_flag::NEEDS_UPDATE | operation_flag::DIRECTLY_MODIFIED;
        if source.0 & UpdateSource::USER_EDIT.0 != 0 {
            self.flag |= operation_flag::USER_MODIFIED;
        }
        effects
    }
    pub fn set_as_entry(&mut self) {
        assert!(self.owner.is_some(), "entry operation needs an owner component");
        self.is_entry = true;
    }
    pub fn set_as_exit(&mut self) {
        assert!(self.owner.is_some(), "exit operation needs an owner component");
        self.is_exit = true;
    }
}
impl Default for OperationNode {
    fn default() -> Self { Self::new() }
}

pub fn deg_register_operation_depsnodes() -> &'static str { "Operation" }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tagging_sets_flags() {
        let mut op = OperationNode::new();
        op.opcode = OperationCode::TransformEval;
        let fx = op.tag_update(UpdateSource::TIME);
        assert!(fx.add_entry_tag && !fx.needs_visibility_flush);
        assert_eq!(op.flag & operation_flag::USER_MODIFIED, 0);
        op.tag_update(UpdateSource::USER_EDIT);
        assert_ne!(op.flag & operation_flag::USER_MODIFIED, 0);
        let mut vis = OperationNode::new();
        vis.opcode = OperationCode::Visibility;
        assert!(vis.tag_update(UpdateSource::VISIBILITY).needs_visibility_flush);
    }
    #[test]
    fn full_identifier_uses_owner() {
        let mut op = OperationNode::new();
        op.opcode = OperationCode::BoneLocal;
        op.owner_name = "Arm".into();
        op.owner_is_bone = true;
        assert_eq!(op.full_identifier(), "Arm/BONE_LOCAL()");
        op.owner_name.clear();
        op.owner_is_bone = false;
        assert_eq!(op.full_identifier(), "BONE_LOCAL()");
    }
}
