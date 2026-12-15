//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/metadata.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Metadata extracted from shader source, converted to GPU equivalents.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/metadata.cc";
pub const ORIGINAL_LINES: u32 = 360;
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


fn condition_lambda(condition: &str) -> String {
    if condition.is_empty() { String::new() } else {
        format!(", [](blender::Span<CompilationConstant> constants) {{ {condition}}}")
    }
}

impl ParsedResource {
    pub fn serialize(&self) -> String {
        let lambda = condition_lambda(&self.res_condition);
        match self.res_type.as_str() {
            "legacy_info" => format!("ADDITIONAL_INFO({})", self.var_name),
            "legacy_iface" => format!("VERTEX_OUT({}_t)", self.var_type),
            "resource_table" => {
                if self.res_condition.is_empty() {
                    format!(".additional_info(\"{}\")", self.var_type)
                } else {
                    format!(".additional_info_with_condition(\"{}\"{lambda})", self.var_type)
                }
            }
            "sampler" => format!(
                ".sampler({}, ImageType::{}, \"{}\", Frequency::{}{lambda})",
                self.res_slot, self.var_type, self.var_name, self.res_frequency),
            "image" => format!(
                ".image({}, blender::gpu::TextureFormat::{}, Qualifier::{}, \
                 ImageReadWriteType::{}, \"{}\", Frequency::{}{lambda})",
                self.res_slot, self.res_format, self.res_qualifier,
                self.var_type, self.var_name, self.res_frequency),
            "uniform" => format!(
                ".uniform_buf({}, \"{}\", \"{}{}\", Frequency::{}, {}{lambda})",
                self.res_slot, self.var_type, self.var_name, self.var_array,
                self.res_frequency, self.contains_pointer),
            "storage" => format!(
                ".storage_buf({}, Qualifier::{}, \"{}\", \"{}{}\", Frequency::{}, {}{lambda})",
                self.res_slot, self.res_qualifier, self.var_type,
                self.var_name, self.var_array, self.res_frequency,
                self.contains_pointer),
            "acceleration_structure" => format!(
                ".acceleration_structure({}, \"{}\", Frequency::{}{lambda})",
                self.res_slot, self.var_name, self.res_frequency),
            "shared" => format!("GROUP_SHARED({}, {}{})",
                                 self.var_type, self.var_name, self.var_array),
            "push_constant" => {
                let array_size = if self.var_array.is_empty() {
                    "0".to_string()
                } else {
                    self.var_array[1..self.var_array.len() - 1].to_string()
                };
                format!(".push_constant(Type::{}_t, \"{}\", {}, {}{lambda})",
                        self.var_type, self.var_name, array_size,
                        self.contains_pointer)
            }
            // Defined on the shader declaration; noop avoids warnings.
            "compilation_constant" => ".noop()\n".to_string(),
            "specialization_constant" => format!(
                "SPECIALIZATION_CONSTANT({}, {}, {})",
                self.var_type, self.var_name, self.res_value),
            _ => String::new(),
        }
    }
}

impl ParsedAttribute {
    pub fn serialize(&self) -> String {
        match self.interpolation_mode.as_str() {
            "flat" => format!("FLAT({}, {})", self.var_type, self.var_name),
            "smooth" => format!("SMOOTH({}, {})", self.var_type, self.var_name),
            "no_perspective" => format!(
                "NO_PERSPECTIVE({}, {})", self.var_type, self.var_name),
            _ => String::new(),
        }
    }
}
impl StageInterface {
    pub fn serialize(&self) -> String {
        let mut ss = format!("GPU_SHADER_INTERFACE_INFO({}_t)\n", self.name);
        for res in &self.attributes { ss += &res.serialize(); ss += "\n"; }
        ss += "GPU_SHADER_INTERFACE_END()\n";
        ss
    }
}
impl ParsedFragOutput {
    pub fn serialize(&self) -> String {
        if !self.dual_source.is_empty() {
            format!("FRAGMENT_OUT_DUAL({}, {}, {}, SRC_{})",
                    self.slot, self.var_type, self.var_name, self.dual_source)
        } else if !self.raster_order_group.is_empty() {
            format!("FRAGMENT_OUT_ROG({}, {}, {}, {})",
                    self.slot, self.var_type, self.var_name,
                    self.raster_order_group)
        } else {
            format!("FRAGMENT_OUT({}, {}, {})",
                    self.slot, self.var_type, self.var_name)
        }
    }
}
impl ParsedFragInput {
    pub fn serialize(&self) -> String {
        let rog = if self.raster_order_group.is_empty() {
            "-1"
        } else { &self.raster_order_group };
        format!("SUBPASS_IN({}, {}, {}, {}, {})",
                self.slot, self.var_type, self.image_type, self.var_name, rog)
    }
}
fn serialize_create_info(name: &str, lines: &[String]) -> String {
    let mut ss = format!("GPU_SHADER_CREATE_INFO({name})\n");
    for line in lines { ss += line; ss += "\n"; }
    ss += "GPU_SHADER_CREATE_END()\n";
    ss
}
impl FragmentOutputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name,
            &self.outputs.iter().map(|r| r.serialize()).collect::<Vec<_>>())
    }
}
impl FragmentInputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name,
            &self.inputs.iter().map(|r| r.serialize()).collect::<Vec<_>>())
    }
}
impl ParsedVertInput {
    pub fn serialize(&self) -> String {
        format!(".vertex_in({}, Type::{}_t, \"{}\"{} )",
                self.slot, self.var_type, self.var_name,
                condition_lambda(&self.res_condition))
            .replace(" )", ")")
    }
}
impl VertexInputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name,
            &self.inputs.iter().map(|r| r.serialize()).collect::<Vec<_>>())
    }
}

pub fn qualifier_to_string(q: Qualifier) -> &'static str {
    match q { Qualifier::In => "in", Qualifier::Out => "out",
              Qualifier::Inout => "inout" }
}
pub fn type_to_string(t: Type) -> &'static str {
    match t {
        Type::Float1 => "float1", Type::Float2 => "float2",
        Type::Float3 => "float3", Type::Float4 => "float4",
        Type::Float3x3 => "float3x3", Type::Float4x4 => "float4x4",
        Type::Int1 => "int1", Type::Int2 => "int2", Type::Int3 => "int3",
        Type::Int4 => "int4", Type::Bool1 => "bool1",
        Type::Sampler1DArray => "sampler1DArray",
        Type::Sampler2DArray => "sampler2DArray",
        Type::Sampler2D => "sampler2D", Type::Sampler3D => "sampler3D",
        Type::Closure => "Closure", Type::KernelGlobals => "KernelGlobals",
        Type::ShadingData => "ShadingData",
    }
}

impl Source {
    /// Serialize metadata for this source file as a registration function.
    pub fn serialize(&self, function_name: &str) -> String {
        let mut ss = format!(
            "static void {function_name}(GPUSource &source, \
             GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {{\n");
        for function in &self.functions {
            ss += "  {\n    Vector<metadata::ArgumentFormat> args = {\n";
            for arg in &function.arguments {
                ss += &format!(
                    "      metadata::ArgumentFormat{{metadata::Qualifier::{}, \
                     metadata::Type::{}}},\n",
                    qualifier_to_string(arg.qualifier), type_to_string(arg.ty));
            }
            ss += "    };\n";
            ss += &format!(
                "    source.add_function(\"{}\", args, g_functions);\n  }}\n",
                function.name);
        }
        for builtin in &self.builtins {
            ss += &format!("  source.add_builtin(metadata::Builtin({}LLU));\n",
                           *builtin as u64);
        }
        for dependency in &self.dependencies {
            ss += &format!("  source.add_dependency(\"{dependency}\");\n");
        }
        for var in &self.shared_variables {
            ss += &format!(
                "  source.add_shared_variable(Type::{}_t, \"{}\");\n",
                var.ty, var.name);
        }
        for format in &self.printf_formats {
            ss += &format!(
                "  source.add_printf_format(uint32_t({}), {}, g_formats);\n",
                format.hash, format.format);
        }
        ss += "  UNUSED_VARS(source, g_functions, g_formats);\n}\n";
        ss
    }

    /// Serialize create infos for this source file.
    pub fn serialize_infos(&self) -> String {
        let mut ss = String::from("#pragma once\n\n");
        for dependency in &self.create_infos_dependencies {
            ss += &format!("#include \"{dependency}\"\n");
        }
        if self.builtins.contains(&Builtin::RuntimeGenerated) {
            return ss; // No create infos for runtime generated files.
        }
        ss += "\n";
        for define in &self.create_infos_defines { ss += define; }
        ss += "\n";
        for v in &self.vertex_inputs { ss += &v.serialize(); ss += "\n"; }
        ss += "\n";
        for v in &self.fragment_outputs { ss += &v.serialize(); ss += "\n"; }
        for v in &self.fragment_inputs { ss += &v.serialize(); ss += "\n"; }
        ss += "\n";
        for v in &self.stage_interfaces { ss += &v.serialize(); ss += "\n"; }
        ss += "\n";
        for table in &self.resource_tables {
            ss += &format!("GPU_SHADER_CREATE_INFO({})\n", table.name);
            if table.resources.is_empty() {
                ss += "DEFINE(\"EMPTY_CREATE_INFO\")\n";
            }
            for res in &table.resources { ss += &res.serialize(); ss += "\n"; }
            ss += "GPU_SHADER_CREATE_END()\n";
        }
        ss += "\n";
        for declaration in &self.create_infos_declarations {
            ss += declaration;
            ss += "\n";
        }
        ss
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serializes() {
        let res = ParsedResource {
            res_type: "sampler".into(), res_slot: "0".into(),
            var_type: "FLOAT_2D".into(), var_name: "tex".into(),
            ..Default::default()
        };
        assert_eq!(res.serialize(),
            ".sampler(0, ImageType::FLOAT_2D, \"tex\", Frequency::PASS)");
        let mut src = Source::default();
        src.resource_tables.push(ResourceTable {
            name: "infos".into(), resources: vec![res],
        });
        let infos = src.serialize_infos();
        assert!(infos.contains("GPU_SHADER_CREATE_INFO(infos)"));
        src.builtins.push(Builtin::RuntimeGenerated);
        assert!(!src.serialize_infos().contains("GPU_SHADER_CREATE_INFO"));
        assert!(src.serialize("register_source").contains("add_builtin"));
    }
}
