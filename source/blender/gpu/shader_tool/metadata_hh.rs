//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/metadata.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Metadata extracted from shader source, converted to GPU equivalents.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/metadata.hh";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str = "written";

/// Compile-time FNV-style hash of a name (seed/prime as in the original).
pub const fn hash(name: &str) -> u64 {
    let bytes = name.as_bytes();
    let mut h: u64 = 2166136261;
    let mut i = 0;
    while i < bytes.len() {
        h = h.wrapping_mul(16777619);
        h ^= bytes[i] as u64;
        i += 1;
    }
    h
}

macro_rules! hashed_enum {
    ($name:ident, $(($variant:ident, $s:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u64)]
        pub enum $name { $($variant = hash($s)),+ }
        impl $name {
            pub fn from_hash(v: u64) -> Option<Self> {
                match v { $(x if x == hash($s) => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

hashed_enum!(Builtin,
    (ClipDistance, "gl_ClipDistance"), (FragCoord, "gl_FragCoord"),
    (FragStencilRef, "gl_FragStencilRefARB"), (FrontFacing, "gl_FrontFacing"),
    (GlobalInvocationId, "gl_GlobalInvocationID"),
    (InstanceIndex, "gpu_InstanceIndex"), (BaseInstance, "gpu_BaseInstance"),
    (InstanceId, "gl_InstanceID"), (LocalInvocationId, "gl_LocalInvocationID"),
    (LocalInvocationIndex, "gl_LocalInvocationIndex"),
    (NumWorkGroup, "gl_NumWorkGroup"), (PointCoord, "gl_PointCoord"),
    (PointSize, "gl_PointSize"), (PrimitiveId, "gl_PrimitiveID"),
    (VertexId, "gl_VertexID"), (WorkGroupId, "gl_WorkGroupID"),
    (WorkGroupSize, "gl_WorkGroupSize"), (DrwDebug, "drw_debug_"),
    (Printf, "printf"), (Assert, "assert"),
    (RuntimeGenerated, "runtime_generated"),
);

hashed_enum!(Qualifier, (In, "in"), (Out, "out"), (Inout, "inout"));

hashed_enum!(Type,
    (Float1, "float"), (Float2, "float2"), (Float3, "float3"),
    (Float4, "float4"), (Float3x3, "float3x3"), (Float4x4, "float4x4"),
    (Int1, "int"), (Int2, "int2"), (Int3, "int3"), (Int4, "int4"),
    (Bool1, "bool"), (Sampler1DArray, "sampler1DArray"),
    (Sampler2DArray, "sampler2DArray"), (Sampler2D, "sampler2D"),
    (Sampler3D, "sampler3D"), (Closure, "Closure"),
    (KernelGlobals, "KernelGlobals"), (ShadingData, "ShadingData"),
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgumentFormat { pub qualifier: Qualifier, pub ty: Type }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionFormat {
    pub name: String,
    pub arguments: Vec<ArgumentFormat>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintfFormat { pub hash: u32, pub format: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedVariable { pub ty: String, pub name: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedResource {
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub var_array: String,
    pub res_type: String,
    /// For images, storage, uniforms and samplers.
    pub res_slot: String,
    /// For images & storage.
    pub res_qualifier: String,
    /// For specialization & compilation constants.
    pub res_value: String,
    /// For images.
    pub res_format: String,
    pub res_condition: String,
    pub res_frequency: String,
    /// True if the resource contains a buffer device address.
    pub contains_pointer: bool,
}
impl Default for ParsedResource {
    fn default() -> Self {
        Self {
            line: 0, var_type: String::new(), var_name: String::new(),
            var_array: String::new(), res_type: String::new(),
            res_slot: String::new(), res_qualifier: String::new(),
            res_value: String::new(), res_format: String::new(),
            res_condition: String::new(), res_frequency: "PASS".to_string(),
            contains_pointer: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceTable {
    pub name: String,
    pub resources: Vec<ParsedResource>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedAttribute {
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub interpolation_mode: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StageInterface {
    pub name: String,
    pub attributes: Vec<ParsedAttribute>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedFragOutput {
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub dual_source: String,
    pub raster_order_group: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FragmentOutputs {
    pub name: String,
    pub outputs: Vec<ParsedFragOutput>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedFragInput {
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub image_type: String,
    pub raster_order_group: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FragmentInputs {
    pub name: String,
    pub inputs: Vec<ParsedFragInput>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedVertInput {
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub res_condition: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertexInputs {
    pub name: String,
    pub inputs: Vec<ParsedVertInput>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TemplateDefinition {
    pub identifier: String,
    pub name_space: String,
    pub definition: String,
    pub filepath: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
}
impl TemplateDefinition {
    /// Equality is on (identifier, name_space) only, as in the original.
    pub fn same_symbol(&self, other: &Self) -> bool {
        self.identifier == other.identifier && self.name_space == other.name_space
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbol {
    pub identifier: String,
    pub name_space: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
    /// For structures only: (type, name) members.
    pub members: Vec<(String, String)>,
}
impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Symbol {
    /// Original ordering: static first, methods first (more precedence),
    /// then namespace descending, definition line, identifier, is_struct.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        if self.is_static != other.is_static {
            return if self.is_static { Less } else { Greater };
        }
        if self.is_method != other.is_method {
            return if self.is_method { Less } else { Greater };
        }
        match other.name_space.cmp(&self.name_space) {
            Equal => {}
            ord => return ord,
        }
        match self.definition_line.cmp(&other.definition_line) {
            Equal => {}
            ord => return ord,
        }
        match self.identifier.cmp(&other.identifier) {
            Equal => {}
            ord => return ord,
        }
        self.is_struct.cmp(&other.is_struct)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Source {
    pub builtins: Vec<Builtin>,
    /// Order matters (not a set).
    pub dependencies: Vec<String>,
    pub shared_variables: Vec<SharedVariable>,
    pub printf_formats: Vec<PrintfFormat>,
    pub functions: Vec<FunctionFormat>,
    pub create_infos: Vec<String>,
    pub create_infos_declarations: Vec<String>,
    pub create_infos_dependencies: Vec<String>,
    pub create_infos_defines: Vec<String>,
    pub resource_tables: Vec<ResourceTable>,
    pub stage_interfaces: Vec<StageInterface>,
    pub fragment_outputs: Vec<FragmentOutputs>,
    pub fragment_inputs: Vec<FragmentInputs>,
    pub vertex_inputs: Vec<VertexInputs>,
    pub symbol_table: Vec<Symbol>,
    pub template_definitions: Vec<TemplateDefinition>,
    pub visited_files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_and_order() {
        assert_eq!(Builtin::VertexId as u64, hash("gl_VertexID"));
        assert_eq!(Builtin::from_hash(hash("printf")), Some(Builtin::Printf));
        assert_eq!(Qualifier::from_hash(hash("inout")), Some(Qualifier::Inout));
        assert_eq!(ParsedResource::default().res_frequency, "PASS");
        let mut syms = vec![
            Symbol { identifier: "b".into(), ..Default::default() },
            Symbol { identifier: "a".into(), is_static: true, ..Default::default() },
        ];
        syms.sort();
        assert_eq!(syms[0].identifier, "a"); // static first
    }
}
