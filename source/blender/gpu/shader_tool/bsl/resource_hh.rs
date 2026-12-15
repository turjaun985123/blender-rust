//! BSL resource classification: the kind of shader resource an attribute
//! declares, which resource table it belongs to, and the parsed attribute
//! payload. Expression/attribute nodes are string stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/resource.hh";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written";

/// Kind of resource declared by a BSL attribute. Discriminants follow the
/// upstream declaration order (`None` is explicitly zero).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ResourceType {
    #[default]
    None = 0,
    LegacyInfo,
    LegacyIface,
    CompilationConst,
    SpecializationConst,
    PushConst,
    Sampler,
    Image,
    UniformBuf,
    StorageBuf,
    AccelerationStructure,
    ResourceTable,
    Shared,
    VertAttrIn,
    VertAttrOut,
    FragIn,
    FragOut,
    BaseInstance,
    ClipControl,
    ClipDistances,
    FrontFacing,
    GlobalInvocationId,
    In,
    InstanceId,
    InstanceIndex,
    Layer,
    LocalInvocationId,
    LocalInvocationIndex,
    Out,
    PointCoord,
    PointSize,
    Position,
    SubpassIn,
    VertexId,
    ViewportIndex,
    WorkGroupId,
    NumWorkGroup,
    FragDepth,
    FragCoord,
    BaryCoord,
    StencilRef,
    Condition,
    Frequency,
    DualSourceIndex,
    RasterOrderGroup,
    Capacity,
}

impl ResourceType {
    pub const ALL: &[ResourceType] = &[
        Self::None, Self::LegacyInfo, Self::LegacyIface, Self::CompilationConst,
        Self::SpecializationConst, Self::PushConst, Self::Sampler, Self::Image,
        Self::UniformBuf, Self::StorageBuf, Self::AccelerationStructure,
        Self::ResourceTable, Self::Shared, Self::VertAttrIn, Self::VertAttrOut,
        Self::FragIn, Self::FragOut, Self::BaseInstance, Self::ClipControl,
        Self::ClipDistances, Self::FrontFacing, Self::GlobalInvocationId, Self::In,
        Self::InstanceId, Self::InstanceIndex, Self::Layer, Self::LocalInvocationId,
        Self::LocalInvocationIndex, Self::Out, Self::PointCoord, Self::PointSize,
        Self::Position, Self::SubpassIn, Self::VertexId, Self::ViewportIndex,
        Self::WorkGroupId, Self::NumWorkGroup, Self::FragDepth, Self::FragCoord,
        Self::BaryCoord, Self::StencilRef, Self::Condition, Self::Frequency,
        Self::DualSourceIndex, Self::RasterOrderGroup, Self::Capacity,
    ];

    /// Upstream `to_str`: the screaming-snake enumerator name.
    pub fn to_str(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::LegacyInfo => "LEGACY_INFO",
            Self::LegacyIface => "LEGACY_IFACE",
            Self::CompilationConst => "COMPILATION_CONST",
            Self::SpecializationConst => "SPECIALIZATION_CONST",
            Self::PushConst => "PUSH_CONST",
            Self::Sampler => "SAMPLER",
            Self::Image => "IMAGE",
            Self::UniformBuf => "UNIFORM_BUF",
            Self::StorageBuf => "STORAGE_BUF",
            Self::AccelerationStructure => "ACCELERATION_STRUCTURE",
            Self::ResourceTable => "RESOURCE_TABLE",
            Self::Shared => "SHARED",
            Self::VertAttrIn => "VERT_ATTR_IN",
            Self::VertAttrOut => "VERT_ATTR_OUT",
            Self::FragIn => "FRAG_IN",
            Self::FragOut => "FRAG_OUT",
            Self::BaseInstance => "BASE_INSTANCE",
            Self::ClipControl => "CLIP_CONTROL",
            Self::ClipDistances => "CLIP_DISTANCES",
            Self::FrontFacing => "FRONT_FACING",
            Self::GlobalInvocationId => "GLOBAL_INVOCATION_ID",
            Self::In => "IN",
            Self::InstanceId => "INSTANCE_ID",
            Self::InstanceIndex => "INSTANCE_INDEX",
            Self::Layer => "LAYER",
            Self::LocalInvocationId => "LOCAL_INVOCATION_ID",
            Self::LocalInvocationIndex => "LOCAL_INVOCATION_INDEX",
            Self::Out => "OUT",
            Self::PointCoord => "POINT_COORD",
            Self::PointSize => "POINT_SIZE",
            Self::Position => "POSITION",
            Self::SubpassIn => "SUBPASS_IN",
            Self::VertexId => "VERTEX_ID",
            Self::ViewportIndex => "VIEWPORT_INDEX",
            Self::WorkGroupId => "WORK_GROUP_ID",
            Self::NumWorkGroup => "NUM_WORK_GROUP",
            Self::FragDepth => "FRAG_DEPTH",
            Self::FragCoord => "FRAG_COORD",
            Self::BaryCoord => "BARY_COORD",
            Self::StencilRef => "STENCIL_REF",
            Self::Condition => "CONDITION",
            Self::Frequency => "FREQUENCY",
            Self::DualSourceIndex => "DUAL_SOURCE_INDEX",
            Self::RasterOrderGroup => "RASTER_ORDER_GROUP",
            Self::Capacity => "CAPACITY",
        }
    }

    /// Modifier attributes that annotate another resource rather than
    /// declaring one themselves.
    pub fn is_modifier(self) -> bool {
        matches!(
            self,
            Self::Condition
                | Self::Frequency
                | Self::DualSourceIndex
                | Self::RasterOrderGroup
                | Self::Capacity
        )
    }
}

/// Which resource table (SRT) a declaration is collected into.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ResourceTableType {
    #[default]
    None = 0,
    VertexIn,
    VertexOut,
    FragmentOut,
    FragmentIn,
    ResourceTable,
    EntryPoint,
}

impl ResourceTableType {
    pub fn to_str(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::VertexIn => "VERTEX_IN",
            Self::VertexOut => "VERTEX_OUT",
            Self::FragmentIn => "FRAGMENT_IN",
            Self::FragmentOut => "FRAGMENT_OUT",
            Self::ResourceTable => "RESOURCE_TABLE",
            Self::EntryPoint => "ENTRY_POINT",
        }
    }
}

/// AST expression stand-in: source text, empty when the node is invalid.
pub type Expr = String;
/// AST attribute stand-in: the attribute name, empty when invalid.
pub type Attr = String;

/// Result of parsing an attribute list (see `resource.cc`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedAttribute {
    pub res_type: ResourceType,
    pub srt_type: ResourceTableType,
    pub param1: Expr,
    pub param2: Expr,
    pub param3: Expr,
    pub attr: Attr,
    pub condition: Expr,
    pub frequency: Expr,
    pub capacity: Expr,
    pub dual_source_index: Expr,
    pub raster_order_group: Expr,
}

impl ParsedAttribute {
    pub fn params(&self) -> [&str; 3] {
        [&self.param1, &self.param2, &self.param3]
    }
    pub fn has_resource(&self) -> bool {
        self.res_type != ResourceType::None
    }
}

/// Free-function form mirroring the upstream overloads.
pub fn resource_type_to_str(ty: ResourceType) -> &'static str {
    ty.to_str()
}
pub fn resource_table_type_to_str(ty: ResourceTableType) -> &'static str {
    ty.to_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discriminants_follow_declaration_order() {
        assert_eq!(ResourceType::None as u8, 0);
        assert_eq!(ResourceType::LegacyInfo as u8, 1);
        assert_eq!(ResourceType::Shared as u8, 12);
        assert_eq!(ResourceType::Capacity as u8, 45);
        assert_eq!(ResourceType::ALL.len(), 46);
        assert_eq!(ResourceTableType::EntryPoint as u8, 6);
    }

    #[test]
    fn names_round_trip_shape() {
        assert_eq!(ResourceType::UniformBuf.to_str(), "UNIFORM_BUF");
        assert_eq!(ResourceType::NumWorkGroup.to_str(), "NUM_WORK_GROUP");
        assert_eq!(ResourceTableType::FragmentIn.to_str(), "FRAGMENT_IN");
        for ty in ResourceType::ALL {
            assert!(!ty.to_str().is_empty());
            assert!(ty.to_str().chars().all(|c| c.is_ascii_uppercase() || c == '_'));
        }
    }

    #[test]
    fn modifiers_and_default() {
        assert!(ResourceType::Condition.is_modifier());
        assert!(!ResourceType::Sampler.is_modifier());
        let parsed = ParsedAttribute::default();
        assert!(!parsed.has_resource());
        assert_eq!(parsed.params(), ["", "", ""]);
    }
}
