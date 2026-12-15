//! Parsing of BSL attribute lists into a resource classification: each
//! known attribute name maps to a resource-table kind, a resource kind and
//! an expected parameter count (negative means 1..=abs). Modifier
//! attributes (condition/frequency/...) annotate the resource instead of
//! declaring one. Attribute nodes are stand-ins (name + parameter texts).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/resource.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

/// Resource kind stand-in mirroring `resource.hh` declaration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

/// One attribute stand-in: name plus parameter expression texts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attr {
    pub name: String,
    pub parameters: Vec<String>,
}

impl Attr {
    pub fn new(name: &str, parameters: &[&str]) -> Self {
        Self {
            name: name.to_string(),
            parameters: parameters.iter().map(|p| p.to_string()).collect(),
        }
    }
}

/// Parsed attribute payload (see `resource.hh`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedAttribute {
    pub res_type: ResourceType,
    pub srt_type: ResourceTableType,
    pub param1: String,
    pub param2: String,
    pub param3: String,
    pub attr: String,
    pub condition: String,
    pub frequency: String,
    pub capacity: String,
    pub dual_source_index: String,
    pub raster_order_group: String,
}

/// Deferred diagnostic stand-in: code name plus message parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrError {
    pub diag: &'static str,
    pub param1: String,
    pub param2: String,
}

/// Value plus optional deferred error, as upstream `Result<T>`.
#[derive(Clone, Debug)]
pub struct AttrResult {
    pub value: ParsedAttribute,
    pub err: Option<AttrError>,
}

struct AttributeDescriptor {
    srt_type: ResourceTableType,
    res_type: ResourceType,
    /// Expected parameter count; negative means between 1 and abs(args).
    args: i32,
}

/// The full known-attribute table: (name, table kind, resource kind, args).
const ATTRIBUTE_TABLE: &[(&str, ResourceTableType, ResourceType, i32)] = &[
    ("host_shared", ResourceTableType::None, ResourceType::None, 0),
    ("attribute", ResourceTableType::VertexIn, ResourceType::VertAttrIn, 1),
    ("flat", ResourceTableType::VertexOut, ResourceType::VertAttrOut, 0),
    ("no_perspective", ResourceTableType::VertexOut, ResourceType::VertAttrOut, 0),
    ("smooth", ResourceTableType::VertexOut, ResourceType::VertAttrOut, 0),
    ("frag_color", ResourceTableType::FragmentOut, ResourceType::FragOut, 1),
    ("subpass_input", ResourceTableType::FragmentIn, ResourceType::FragIn, 2),
    ("vertex", ResourceTableType::None, ResourceType::None, 0),
    ("fragment", ResourceTableType::None, ResourceType::None, 0),
    ("compute", ResourceTableType::None, ResourceType::None, 0),
    ("early_fragment_tests", ResourceTableType::None, ResourceType::None, 0),
    ("texture_atomic", ResourceTableType::None, ResourceType::None, 0),
    ("metal_max_total_threads_per_threadgroup", ResourceTableType::None, ResourceType::None, 1),
    ("no_fast_math", ResourceTableType::None, ResourceType::None, 0),
    ("local_size", ResourceTableType::None, ResourceType::None, -3),
    ("compilation_constant", ResourceTableType::ResourceTable, ResourceType::CompilationConst, 0),
    ("legacy_info", ResourceTableType::ResourceTable, ResourceType::LegacyInfo, 0),
    ("legacy_iface", ResourceTableType::ResourceTable, ResourceType::LegacyIface, 0),
    ("push_constant", ResourceTableType::ResourceTable, ResourceType::PushConst, 0),
    ("resource_table", ResourceTableType::ResourceTable, ResourceType::ResourceTable, 0),
    ("shared", ResourceTableType::ResourceTable, ResourceType::Shared, 0),
    ("sampler", ResourceTableType::ResourceTable, ResourceType::Sampler, 1),
    ("specialization_constant", ResourceTableType::ResourceTable, ResourceType::SpecializationConst, 1),
    ("uniform", ResourceTableType::ResourceTable, ResourceType::UniformBuf, 1),
    ("storage", ResourceTableType::ResourceTable, ResourceType::StorageBuf, 2),
    ("image", ResourceTableType::ResourceTable, ResourceType::Image, 3),
    ("acceleration_structure", ResourceTableType::ResourceTable, ResourceType::AccelerationStructure, 1),
    ("base_instance", ResourceTableType::EntryPoint, ResourceType::BaseInstance, 0),
    ("clip_control", ResourceTableType::EntryPoint, ResourceType::ClipControl, 0),
    ("clip_distance", ResourceTableType::EntryPoint, ResourceType::ClipDistances, 0),
    ("front_facing", ResourceTableType::EntryPoint, ResourceType::FrontFacing, 0),
    ("bary_coord", ResourceTableType::EntryPoint, ResourceType::BaryCoord, 0),
    ("global_invocation_id", ResourceTableType::EntryPoint, ResourceType::GlobalInvocationId, 0),
    ("in", ResourceTableType::EntryPoint, ResourceType::In, 0),
    ("instance_id", ResourceTableType::EntryPoint, ResourceType::InstanceId, 0),
    ("instance_index", ResourceTableType::EntryPoint, ResourceType::InstanceIndex, 0),
    ("layer", ResourceTableType::EntryPoint, ResourceType::Layer, 0),
    ("local_invocation_id", ResourceTableType::EntryPoint, ResourceType::LocalInvocationId, 0),
    ("local_invocation_index", ResourceTableType::EntryPoint, ResourceType::LocalInvocationIndex, 0),
    ("out", ResourceTableType::EntryPoint, ResourceType::Out, 0),
    ("point_coord", ResourceTableType::EntryPoint, ResourceType::PointCoord, 0),
    ("point_size", ResourceTableType::EntryPoint, ResourceType::PointSize, 0),
    ("position", ResourceTableType::EntryPoint, ResourceType::Position, 0),
    ("subpass_in", ResourceTableType::EntryPoint, ResourceType::SubpassIn, 0),
    ("vertex_id", ResourceTableType::EntryPoint, ResourceType::VertexId, 0),
    ("viewport_index", ResourceTableType::EntryPoint, ResourceType::ViewportIndex, 0),
    ("work_group_id", ResourceTableType::EntryPoint, ResourceType::WorkGroupId, 0),
    ("num_work_groups", ResourceTableType::EntryPoint, ResourceType::NumWorkGroup, 0),
    ("frag_depth", ResourceTableType::EntryPoint, ResourceType::FragDepth, 1),
    ("frag_coord", ResourceTableType::EntryPoint, ResourceType::FragCoord, 0),
    ("frag_stencil_ref", ResourceTableType::EntryPoint, ResourceType::StencilRef, 0),
    ("fallthrough", ResourceTableType::None, ResourceType::None, 0),
    ("maybe_unused", ResourceTableType::None, ResourceType::None, 0),
    ("nodiscard", ResourceTableType::None, ResourceType::None, 0),
    ("node", ResourceTableType::None, ResourceType::None, 0),
    ("static_branch", ResourceTableType::None, ResourceType::None, 0),
    ("unroll", ResourceTableType::None, ResourceType::None, 0),
    ("condition", ResourceTableType::None, ResourceType::Condition, 1),
    ("frequency", ResourceTableType::None, ResourceType::Frequency, 1),
    ("index", ResourceTableType::None, ResourceType::DualSourceIndex, 1),
    ("raster_order_group", ResourceTableType::None, ResourceType::RasterOrderGroup, 1),
    ("capacity", ResourceTableType::None, ResourceType::Capacity, 1),
];

fn descriptor(name: &str) -> Option<AttributeDescriptor> {
    ATTRIBUTE_TABLE
        .iter()
        .find(|(n, _, _, _)| *n == name)
        .map(|(_, srt_type, res_type, args)| AttributeDescriptor {
            srt_type: *srt_type,
            res_type: *res_type,
            args: *args,
        })
}

pub fn resource_type_from_attributes(list: &[Attr]) -> AttrResult {
    let mut result = AttrResult { value: ParsedAttribute::default(), err: None };
    for attr in list {
        let Some(desc) = descriptor(&attr.name) else {
            result.err = Some(AttrError {
                diag: "UnknownAttribute",
                param1: attr.name.clone(),
                param2: String::new(),
            });
            continue;
        };
        let param_count = attr.parameters.len() as i32;
        if desc.args >= 0 {
            if param_count != desc.args {
                result.err = Some(AttrError {
                    diag: "ExpectedNParametersForAttribute",
                    param1: desc.args.to_string(),
                    param2: attr.name.clone(),
                });
                continue;
            }
        } else {
            // Negative value denotes a range of parameter counts.
            let max_param_count = desc.args.abs();
            if param_count < 1 || param_count > max_param_count {
                result.err = Some(AttrError {
                    diag: "ExpectedRangeParametersForAttribute",
                    param1: max_param_count.to_string(),
                    param2: attr.name.clone(),
                });
                continue;
            }
        }

        let first = attr.parameters.first().cloned().unwrap_or_default();
        match desc.res_type {
            ResourceType::Condition => result.value.condition = first,
            ResourceType::Capacity => result.value.capacity = first,
            ResourceType::Frequency => result.value.frequency = first,
            ResourceType::DualSourceIndex => result.value.dual_source_index = first,
            ResourceType::RasterOrderGroup => result.value.raster_order_group = first,
            ResourceType::None => {}
            res_type => {
                if result.value.res_type == ResourceType::None {
                    result.value.res_type = res_type;
                    result.value.srt_type = desc.srt_type;
                    result.value.attr = attr.name.clone();
                    result.value.param1 = first;
                    result.value.param2 =
                        attr.parameters.get(1).cloned().unwrap_or_default();
                    result.value.param3 =
                        attr.parameters.get(2).cloned().unwrap_or_default();
                } else {
                    result.err = Some(AttrError {
                        diag: "ResourceTableDeclarationAlreadyOfType",
                        param1: result.value.res_type.to_str().to_string(),
                        param2: String::new(),
                    });
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_size_and_spot_entries() {
        assert_eq!(ATTRIBUTE_TABLE.len(), 62);
        let sampler = descriptor("sampler").unwrap();
        assert_eq!(sampler.res_type, ResourceType::Sampler);
        assert_eq!(sampler.srt_type, ResourceTableType::ResourceTable);
        assert_eq!(sampler.args, 1);
        assert_eq!(descriptor("local_size").unwrap().args, -3);
        assert_eq!(descriptor("image").unwrap().args, 3);
        assert!(descriptor("nonsense").is_none());
    }

    #[test]
    fn parses_resource_with_modifiers() {
        let result = resource_type_from_attributes(&[
            Attr::new("uniform", &["0"]),
            Attr::new("condition", &["USE_FOO"]),
            Attr::new("frequency", &["1"]),
        ]);
        assert!(result.err.is_none());
        assert_eq!(result.value.res_type, ResourceType::UniformBuf);
        assert_eq!(result.value.srt_type, ResourceTableType::ResourceTable);
        assert_eq!(result.value.param1, "0");
        assert_eq!(result.value.condition, "USE_FOO");
        assert_eq!(result.value.frequency, "1");
    }

    #[test]
    fn parameter_count_errors() {
        let exact = resource_type_from_attributes(&[Attr::new("storage", &["0"])]);
        assert_eq!(exact.err.unwrap().diag, "ExpectedNParametersForAttribute");
        let range = resource_type_from_attributes(&[Attr::new("local_size", &[])]);
        assert_eq!(range.err.unwrap().diag, "ExpectedRangeParametersForAttribute");
        let ok = resource_type_from_attributes(&[Attr::new("local_size", &["8", "8"])]);
        assert!(ok.err.is_none());
    }

    #[test]
    fn unknown_and_duplicate_resource() {
        let unknown = resource_type_from_attributes(&[Attr::new("bogus", &[])]);
        let err = unknown.err.unwrap();
        assert_eq!(err.diag, "UnknownAttribute");
        assert_eq!(err.param1, "bogus");
        let dup = resource_type_from_attributes(&[
            Attr::new("sampler", &["0"]),
            Attr::new("image", &["0", "0", "0"]),
        ]);
        assert_eq!(dup.value.res_type, ResourceType::Sampler);
        let err = dup.err.unwrap();
        assert_eq!(err.diag, "ResourceTableDeclarationAlreadyOfType");
        assert_eq!(err.param1, "SAMPLER");
    }

    #[test]
    fn noop_attributes_declare_nothing() {
        let result = resource_type_from_attributes(&[
            Attr::new("host_shared", &[]),
            Attr::new("vertex", &[]),
            Attr::new("maybe_unused", &[]),
        ]);
        assert!(result.err.is_none());
        assert_eq!(result.value.res_type, ResourceType::None);
    }
}
