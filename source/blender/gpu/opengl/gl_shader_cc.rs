// Rust mirror of `source/blender/gpu/opengl/gl_shader.cc`.
// GLSL code generation (resources/interfaces/layouts/patches),
// stage compilation, specialization program cache and the subprocess
// compiler worker protocol, over stand-ins with GL calls recorded.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_shader.cc";
pub const ORIGINAL_LINES: u32 = 1974;
pub const STATUS: &str =
    "written-partial: real GL compile/link, shader dependency resolution, preprocessor, disk dump and subprocess/shared-memory IPC replaced by recorded actions and supplied outcomes";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_VERTEX_SHADER: GlEnum = 0x8B31;
pub const GL_GEOMETRY_SHADER: GlEnum = 0x8DD9;
pub const GL_FRAGMENT_SHADER: GlEnum = 0x8B30;
pub const GL_COMPUTE_SHADER: GlEnum = 0x91B9;
pub const GL_PROGRAM: GlEnum = 0x82E2;
pub const GL_COMPILE_STATUS: GlEnum = 0x8B81;
pub const GL_LINK_STATUS: GlEnum = 0x8B82;
/// Source slot indices patched before compilation.
pub const SOURCES_INDEX_VERSION: usize = 0;
pub const SOURCES_INDEX_SPECIALIZATION_CONSTANTS: usize = 1;
/// Worker is considered lost after this many seconds.
pub const WORKER_TIMEOUT_SECONDS: f64 = 30.0;

// ---------------------------------------------------------------- types
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interpolation { #[default] Smooth, Flat, NoPerspective }
pub fn interpolation_str(i: Interpolation) -> &'static str {
    match i { Interpolation::Smooth => "smooth", Interpolation::Flat => "flat",
              Interpolation::NoPerspective => "noperspective" }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShaderType {
    #[default] Float, Float2, Float3, Float4, Float3x3, Float4x4,
    Uint, Uint2, Uint3, Uint4, Int, Int2, Int3, Int4, Bool,
    Uchar, Ushort, Uchar2, Ushort2, Uchar3, Ushort3, Uchar4, Ushort4,
    Char, Short, Char2, Short2, Char3, Short3, Char4, Short4,
    Float3_10_10_10_2,
}
pub fn type_str(t: ShaderType) -> &'static str {
    use ShaderType::*;
    match t {
        Float => "float", Float2 => "vec2", Float3 => "vec3", Float4 => "vec4",
        Float3x3 => "mat3", Float4x4 => "mat4",
        Uint | Uchar | Ushort => "uint",
        Uint2 | Uchar2 | Ushort2 => "uvec2",
        Uint3 | Uchar3 | Ushort3 => "uvec3",
        Uint4 | Uchar4 | Ushort4 => "uvec4",
        Int | Char | Short => "int",
        Int2 | Char2 | Short2 => "ivec2",
        Int3 | Char3 | Short3 => "ivec3",
        Int4 | Char4 | Short4 => "ivec4",
        Bool => "bool",
        Float3_10_10_10_2 => "vec3",
    }
}
/// Component type (unused upstream, kept for parity).
pub fn component_type(t: ShaderType) -> ShaderType {
    use ShaderType::*;
    match t {
        Float | Float2 | Float3 | Float4 | Float3x3 | Float4x4
        | Float3_10_10_10_2 => Float,
        Uint | Uint2 | Uint3 | Uint4 | Uchar | Uchar2 | Uchar3 | Uchar4
        | Ushort | Ushort2 | Ushort3 | Ushort4 => Uint,
        _ => Int,
    }
}
pub fn component_count(t: ShaderType) -> usize {
    use ShaderType::*;
    match t {
        Float2 | Uint2 | Int2 | Uchar2 | Ushort2 | Char2 | Short2 => 2,
        Float3 | Uint3 | Int3 | Uchar3 | Ushort3 | Char3 | Short3
        | Float3_10_10_10_2 => 3,
        Float4 | Uint4 | Int4 | Uchar4 | Ushort4 | Char4 | Short4 => 4,
        _ => 1,
    }
}

/// Image format GLSL qualifier (`to_string(TextureFormat)` subset).
pub fn image_format_str(format: &str) -> &'static str {
    match format {
        "UINT_8_8_8_8" => "rgba8ui", "SINT_8_8_8_8" => "rgba8i",
        "UNORM_8_8_8_8" => "rgba8", "UINT_32_32_32_32" => "rgba32ui",
        "SINT_32_32_32_32" => "rgba32i", "SFLOAT_32_32_32_32" => "rgba32f",
        "UINT_16_16_16_16" => "rgba16ui", "SINT_16_16_16_16" => "rgba16i",
        "SFLOAT_16_16_16_16" => "rgba16f", "UNORM_16_16_16_16" => "rgba16",
        "UINT_8_8" => "rg8ui", "SINT_8_8" => "rg8i", "UNORM_8_8" => "rg8",
        "UINT_32_32" => "rg32ui", "SINT_32_32" => "rg32i", "SFLOAT_32_32" => "rg32f",
        "UINT_16_16" => "rg16ui", "SINT_16_16" => "rg16i",
        "SFLOAT_16_16" => "rg16f", "UNORM_16_16" => "rg16",
        "UINT_8" => "r8ui", "SINT_8" => "r8i", "UNORM_8" => "r8",
        "UINT_32" => "r32ui", "SINT_32" => "r32i", "SFLOAT_32" => "r32f",
        "UINT_16" => "r16ui", "SINT_16" => "r16i", "SFLOAT_16" => "r16f",
        "UNORM_16" => "r16", "UFLOAT_11_11_10" => "r11f_g11f_b10f",
        "UNORM_10_10_10_2" => "rgb10_a2",
        _ => "unknown",
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrimitiveIn { #[default] Points, Lines, LinesAdjacency, Triangles, TrianglesAdjacency }
pub fn primitive_in_str(p: PrimitiveIn) -> &'static str {
    match p { PrimitiveIn::Points => "points", PrimitiveIn::Lines => "lines",
              PrimitiveIn::LinesAdjacency => "lines_adjacency",
              PrimitiveIn::Triangles => "triangles",
              PrimitiveIn::TrianglesAdjacency => "triangles_adjacency" }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrimitiveOut { #[default] Points, LineStrip, TriangleStrip }
pub fn primitive_out_str(p: PrimitiveOut) -> &'static str {
    match p { PrimitiveOut::Points => "points", PrimitiveOut::LineStrip => "line_strip",
              PrimitiveOut::TriangleStrip => "triangle_strip" }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepthWrite { #[default] Unchanged, Any, Greater, Less }
pub fn depth_write_str(d: DepthWrite) -> &'static str {
    match d { DepthWrite::Any => "depth_any", DepthWrite::Greater => "depth_greater",
              DepthWrite::Less => "depth_less", DepthWrite::Unchanged => "depth_unchanged" }
}

/// Sampler/image type name construction (`print_image_type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageKind { Float, Int, Uint, Shadow, Depth, AtomicInt, AtomicUint }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageShape { Buffer, Dim1, Dim2, Dim3, Cube }
#[derive(Clone, Copy, Debug)]
pub struct ImageType { pub kind: ImageKind, pub shape: ImageShape, pub array: bool }
pub fn image_type_str(t: ImageType, is_image: bool) -> String {
    let mut s = String::new();
    match t.kind {
        ImageKind::Int | ImageKind::AtomicInt => s.push('i'),
        ImageKind::Uint | ImageKind::AtomicUint => s.push('u'),
        _ => {}
    }
    s.push_str(if is_image { "image" } else { "sampler" });
    s.push_str(match t.shape { ImageShape::Buffer => "Buffer", ImageShape::Dim1 => "1D",
                               ImageShape::Dim2 => "2D", ImageShape::Dim3 => "3D",
                               ImageShape::Cube => "Cube" });
    if t.array { s.push_str("Array"); }
    if t.kind == ImageKind::Shadow { s.push_str("Shadow"); }
    s.push(' ');
    s
}

/// Resource qualifiers (`print_qualifier`): restrict unless no_restrict,
/// writeonly unless read, readonly unless write, coherent if set.
#[derive(Clone, Copy, Debug, Default)]
pub struct Qualifiers { pub no_restrict: bool, pub read: bool, pub write: bool, pub coherent: bool }
pub fn qualifier_str(q: Qualifiers) -> String {
    let mut s = String::new();
    if !q.no_restrict { s.push_str("restrict "); }
    if !q.read { s.push_str("writeonly "); }
    if !q.write { s.push_str("readonly "); }
    if q.coherent { s.push_str("coherent "); }
    s
}

// ------------------------------------------------------- create-info data
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindType { UniformBuffer, StorageBuffer, Sampler, Image, AccelerationStructure }
#[derive(Clone, Debug)]
pub struct Resource {
    pub bind_type: BindType,
    pub slot: i32,
    pub name: String,
    pub type_name: String,
    pub image_type: ImageType,
    pub image_format: &'static str,
    pub qualifiers: Qualifiers,
    pub info_name: String,
}
impl Resource {
    fn name_no_array(&self) -> &str {
        self.name.split('[').next().unwrap_or(&self.name)
    }
}
#[derive(Clone, Debug)]
pub struct InOut { pub interp: Interpolation, pub ty: ShaderType, pub name: String }
#[derive(Clone, Debug, Default)]
pub struct StageInterface {
    pub name: String,
    pub instance_name: String,
    pub inouts: Vec<InOut>,
}
#[derive(Clone, Debug)]
pub struct CompilationConstant { pub ty: ShaderType, pub name: String, pub value: u32 }
#[derive(Clone, Debug)]
pub struct SharedVariable { pub ty: ShaderType, pub name: String, pub info_name: String }
#[derive(Clone, Debug)]
pub struct PushConstant { pub ty: ShaderType, pub name: String, pub array_size: i32 }
#[derive(Clone, Debug)]
pub struct VertIn { pub index: i32, pub ty: ShaderType, pub name: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DualBlend { None, Src0, Src1 }
#[derive(Clone, Debug)]
pub struct FragOut { pub index: i32, pub blend: DualBlend, pub ty: ShaderType, pub name: String }
#[derive(Clone, Debug)]
pub struct SubpassIn { pub index: i32, pub ty: ShaderType, pub name: String,
                       pub img_type: ImageType }
#[derive(Clone, Copy, Debug, Default)]
pub struct Builtins {
    pub layer: bool, pub viewport_index: bool, pub clip_control: bool,
    pub barycentric_coord: bool,
}
#[derive(Clone, Debug)]
pub struct CreateInfo {
    pub compilation_constants: Vec<CompilationConstant>,
    pub shared_variables: Vec<SharedVariable>,
    pub pass_resources: Vec<Resource>,
    pub batch_resources: Vec<Resource>,
    pub geometry_resources: Vec<Resource>,
    pub push_constants: Vec<PushConstant>,
    pub specialization_constant_count: usize,
    pub vertex_inputs: Vec<VertIn>,
    pub vertex_out_interfaces: Vec<StageInterface>,
    pub geometry_out_interfaces: Vec<StageInterface>,
    pub fragment_outputs: Vec<FragOut>,
    pub subpass_inputs: Vec<SubpassIn>,
    pub builtins: Builtins,
    pub early_fragment_test: bool,
    pub depth_write: DepthWrite,
    pub geometry_source_empty: bool,
    pub geometry_primitive_in: PrimitiveIn,
    pub geometry_primitive_out: PrimitiveOut,
    pub geometry_max_vertices: i32,
    pub geometry_invocations: i32,
    pub compute_local_size: [i32; 3],
}
impl Default for CreateInfo {
    fn default() -> Self {
        Self {
            compilation_constants: Vec::new(),
            shared_variables: Vec::new(),
            pass_resources: Vec::new(),
            batch_resources: Vec::new(),
            geometry_resources: Vec::new(),
            push_constants: Vec::new(),
            specialization_constant_count: 0,
            vertex_inputs: Vec::new(),
            vertex_out_interfaces: Vec::new(),
            geometry_out_interfaces: Vec::new(),
            fragment_outputs: Vec::new(),
            subpass_inputs: Vec::new(),
            builtins: Builtins::default(),
            early_fragment_test: false,
            depth_write: DepthWrite::default(),
            // Upstream `geometry_source_` is an empty StringRefNull by
            // default, so there is no geometry stage unless one is set;
            // a derived Default would wrongly report a geometry source.
            geometry_source_empty: true,
            geometry_primitive_in: PrimitiveIn::default(),
            geometry_primitive_out: PrimitiveOut::default(),
            // Upstream sentinels: max_vertices = -1 ("set to -1 by
            // default to check if used"), invocations defaults to -1 in
            // `geometry_layout()`, compute local sizes default to -1.
            geometry_max_vertices: -1,
            geometry_invocations: -1,
            compute_local_size: [-1; 3],
        }
    }
}

/// Context feature flags the codegen branches on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Caps {
    pub native_barycentric: bool,
    pub amd_explicit_vertex_parameter: bool,
    pub layered_rendering: bool,
    pub vertex_shader_layer: bool,
    pub vertex_shader_viewport_index: bool,
    pub framebuffer_fetch: bool,
    pub derivative_control: bool,
    pub stencil_export: bool,
}

fn print_resource(res: &Resource, out: &mut String) {
    out.push_str(&format!("layout(binding = {}", res.slot));
    match res.bind_type {
        BindType::Image => out.push_str(&format!(", {}", image_format_str(res.image_format))),
        BindType::UniformBuffer => out.push_str(", std140"),
        BindType::StorageBuffer => out.push_str(", std430"),
        _ => {}
    }
    out.push_str(") ");
    match res.bind_type {
        BindType::Sampler => {
            out.push_str("uniform ");
            out.push_str(&image_type_str(res.image_type, false));
            out.push_str(&format!("{};", res.name));
        }
        BindType::Image => {
            out.push_str("uniform ");
            out.push_str(&qualifier_str(res.qualifiers));
            out.push_str(&image_type_str(res.image_type, true));
            out.push_str(&format!("{};", res.name));
        }
        BindType::UniformBuffer => {
            out.push_str(&format!("uniform _{} {{ {} {}; }};",
                                   res.name_no_array(), res.type_name, res.name));
        }
        BindType::StorageBuffer => {
            out.push_str(&qualifier_str(res.qualifiers));
            out.push_str(&format!("buffer _{} {{ {} {}; }};",
                                   res.name_no_array(), res.type_name, res.name));
        }
        BindType::AccelerationStructure => debug_assert!(false),
    }
}
fn print_resource_group(resources: &[Resource], frequency: &str, out: &mut String) {
    let mut active_info = "";
    for res in resources {
        if active_info != res.info_name {
            active_info = &res.info_name;
            out.push_str(&format!("\n#define CREATE_INFO_RES_{frequency}_{active_info} \\\n"));
        }
        print_resource(res, out);
        out.push_str(" \\\n");
    }
    out.push('\n');
}
fn print_interface(prefix: &str, iface: &StageInterface, suffix: &str, out: &mut String) {
    out.push_str(&format!("{prefix} {}{{\n", iface.name));
    for inout in &iface.inouts {
        out.push_str(&format!("  {} {} {};\n",
                               interpolation_str(inout.interp), type_str(inout.ty), inout.name));
    }
    out.push('}');
    if !iface.instance_name.is_empty() { out.push('\n'); }
    out.push_str(&format!("{}{suffix};\n", iface.instance_name));
}
fn main_function_wrapper(pre_main: &str, post_main: &str) -> String {
    format!("\nvoid main_function_();\nvoid main() {{\n{pre_main}  main_function_();\n{post_main}}}\n#define main main_function_\n\n")
}

/// `resources_declare`.
pub fn resources_declare(info: &CreateInfo, line: u32, file: &str) -> String {
    let mut ss = format!("\n#line {line} \"{file}\"\n");
    for sc in &info.compilation_constants {
        ss.push_str("const ");
        match sc.ty {
            ShaderType::Int => ss.push_str(&format!("int {}={};\n", sc.name, sc.value as i32)),
            ShaderType::Uint => ss.push_str(&format!("uint {}={}u;\n", sc.name, sc.value)),
            ShaderType::Bool => ss.push_str(&format!(
                "bool {}={};\n", sc.name, if sc.value != 0 { "true" } else { "false" })),
            _ => debug_assert!(false),
        }
    }
    {
        let mut active_info = "";
        for sv in &info.shared_variables {
            if active_info != sv.info_name {
                active_info = &sv.info_name;
                ss.push_str(&format!("\n#define CREATE_INFO_RES_SHARED_VARS_{active_info} \\\n"));
            }
            ss.push_str(&format!("shared {} {}; \\\n", type_str(sv.ty), sv.name));
        }
        ss.push('\n');
    }
    print_resource_group(&info.pass_resources, "PASS", &mut ss);
    print_resource_group(&info.batch_resources, "BATCH", &mut ss);
    print_resource_group(&info.geometry_resources, "GEOMETRY", &mut ss);
    let mut location = 0;
    for uniform in &info.push_constants {
        if info.specialization_constant_count > 0 {
            ss.push_str(&format!("layout(location = {location}) "));
            location += uniform.array_size.max(1);
        }
        ss.push_str(&format!("uniform {} {}", type_str(uniform.ty), uniform.name));
        if uniform.array_size > 0 {
            ss.push_str(&format!("[{}]", uniform.array_size));
        }
        ss.push_str(";\n");
    }
    ss.push('\n');
    ss
}

/// `constants_declare`: float constants via bit pattern (NaN-safe).
pub fn constants_declare(names: &[String], types: &[ShaderType], values: &[u32]) -> String {
    let mut ss = String::new();
    for (i, name) in names.iter().enumerate() {
        let value = values[i];
        match types[i] {
            ShaderType::Int => ss.push_str(&format!("const int {name}={};\n", value as i32)),
            ShaderType::Uint => ss.push_str(&format!("const uint {name}={value}u;\n")),
            ShaderType::Bool => ss.push_str(&format!(
                "const bool {name}={};\n", if value != 0 { "true" } else { "false" })),
            ShaderType::Float => ss.push_str(&format!(
                "const float {name}= uintBitsToFloat({value}u);\n")),
            _ => debug_assert!(false),
        }
    }
    ss
}

/// `do_geometry_shader_injection`.
pub fn do_geometry_shader_injection(info: &CreateInfo, caps: Caps) -> bool {
    if !caps.native_barycentric && info.builtins.barycentric_coord { return true; }
    if !caps.layered_rendering && !caps.vertex_shader_layer && info.builtins.layer {
        return true;
    }
    if !caps.layered_rendering && !caps.vertex_shader_viewport_index
        && info.builtins.viewport_index { return true; }
    false
}

/// `vertex_interface_declare`.
pub fn vertex_interface_declare(info: &CreateInfo, caps: Caps) -> String {
    let mut ss = String::new();
    let mut post_main = String::new();
    for attr in &info.vertex_inputs {
        ss.push_str(&format!("layout(location = {}) in {} {};\n",
                             attr.index, type_str(attr.ty), attr.name));
    }
    for iface in &info.vertex_out_interfaces {
        print_interface("out", iface, "", &mut ss);
    }
    let has_geometry = do_geometry_shader_injection(info, caps) || !info.geometry_source_empty;
    if has_geometry {
        if info.builtins.layer { ss.push_str("out int gpu_Layer;\n"); }
        if info.builtins.viewport_index { ss.push_str("out int gpu_ViewportIndex;\n"); }
    } else {
        if info.builtins.layer { ss.push_str("#define gpu_Layer gl_Layer\n"); }
        if info.builtins.viewport_index {
            ss.push_str("#define gpu_ViewportIndex gl_ViewportIndex\n");
        }
    }
    if info.builtins.clip_control && !has_geometry {
        post_main += "gl_Position.z = (gl_Position.z + gl_Position.w) * 0.5;\n";
    }
    if info.builtins.barycentric_coord && caps.native_barycentric
        && caps.amd_explicit_vertex_parameter {
        ss.push_str("flat out vec4 gpu_pos_flat;\nout vec4 gpu_pos;\n");
        post_main += "  gpu_pos = gpu_pos_flat = gl_Position;\n";
    }
    ss.push('\n');
    if !post_main.is_empty() {
        ss.push_str(&main_function_wrapper("", &post_main));
    }
    ss
}

/// `fragment_interface_declare`.
pub fn fragment_interface_declare(info: &CreateInfo, caps: Caps) -> String {
    let mut ss = String::new();
    let mut pre_main = String::new();
    let post_main = String::new();
    let in_interfaces = if info.geometry_source_empty {
        &info.vertex_out_interfaces
    } else { &info.geometry_out_interfaces };
    for iface in in_interfaces {
        print_interface("in", iface, "", &mut ss);
    }
    if info.builtins.layer { ss.push_str("#define gpu_Layer gl_Layer\n"); }
    if info.builtins.viewport_index { ss.push_str("#define gpu_ViewportIndex gl_ViewportIndex\n"); }
    if info.builtins.barycentric_coord {
        if !caps.native_barycentric {
            ss.push_str("flat in vec4 gpu_pos[3];\n");
            ss.push_str("smooth in vec3 gpu_BaryCoord;\n");
            ss.push_str("noperspective in vec3 gpu_BaryCoordNoPersp;\n");
        } else if caps.amd_explicit_vertex_parameter {
            ss.push_str("flat in vec4 gpu_pos_flat;\n");
            ss.push_str("__explicitInterpAMD in vec4 gpu_pos;\n");
            ss.push_str("vec3 gpu_BaryCoord;\nvec3 gpu_BaryCoordNoPersp;\n\n");
            ss.push_str("vec2 stable_bary_(vec2 in_bary) {\n");
            ss.push_str("  vec3 bary = vec3(in_bary, 1.0 - in_bary.x - in_bary.y);\n");
            ss.push_str("  if (interpolateAtVertexAMD(gpu_pos, 0) == gpu_pos_flat) { return bary.zxy; }\n");
            ss.push_str("  if (interpolateAtVertexAMD(gpu_pos, 2) == gpu_pos_flat) { return bary.yzx; }\n");
            ss.push_str("  return bary.xyz;\n}\n\n");
            pre_main += "  gpu_BaryCoord = stable_bary_(gl_BaryCoordSmoothAMD);\n";
            pre_main += "  gpu_BaryCoordNoPersp = stable_bary_(gl_BaryCoordNoPerspAMD);\n";
        }
    }
    if info.early_fragment_test {
        ss.push_str("layout(early_fragment_tests) in;\n");
    }
    ss.push_str(&format!("layout({}) out float gl_FragDepth;\n",
                         depth_write_str(info.depth_write)));
    for input in &info.subpass_inputs {
        if caps.framebuffer_fetch {
            ss.push_str(&format!("layout(location = {}) inout {} {};\n",
                                 input.index, type_str(input.ty), input.name));
        } else {
            let image_name = format!("gpu_subpass_img_{}", input.index);
            ss.push_str(&format!("{} {};\n", type_str(input.ty), input.name));
            let res = Resource { bind_type: BindType::Sampler, slot: input.index,
                name: image_name.clone(), type_name: String::new(),
                image_type: input.img_type, image_format: "",
                qualifiers: Qualifiers::default(), info_name: String::new() };
            print_resource(&res, &mut ss);
            ss.push('\n');
            let swizzle = &"xyzw"[..component_count(input.ty)];
            let layered_input = input.img_type.array
                && input.img_type.shape == ImageShape::Dim2;
            let texel_co = if layered_input {
                if info.builtins.layer { "ivec3(gl_FragCoord.xy, gpu_Layer)" }
                else { "ivec3(gl_FragCoord.xy, 0)" }
            } else { "ivec2(gl_FragCoord.xy)" };
            pre_main += &format!("  {} = texelFetch({image_name}, {texel_co}, 0).{swizzle};\n",
                                 input.name);
        }
    }
    for output in &info.fragment_outputs {
        ss.push_str(&format!("layout(location = {}", output.index));
        match output.blend {
            DualBlend::Src0 => ss.push_str(", index = 0"),
            DualBlend::Src1 => ss.push_str(", index = 1"),
            DualBlend::None => {}
        }
        ss.push_str(&format!(") out {} {};\n", type_str(output.ty), output.name));
    }
    ss.push('\n');
    if !pre_main.is_empty() || !post_main.is_empty() {
        ss.push_str(&main_function_wrapper(&pre_main, &post_main));
    }
    ss
}

pub fn geometry_layout_declare(info: &CreateInfo) -> String {
    let mut ss = format!("layout({}", primitive_in_str(info.geometry_primitive_in));
    if info.geometry_invocations != -1 {
        ss.push_str(&format!(", invocations = {}", info.geometry_invocations));
    }
    ss.push_str(") in;\n");
    ss.push_str(&format!("layout({}, max_vertices = {}) out;\n\n",
                         primitive_out_str(info.geometry_primitive_out),
                         info.geometry_max_vertices));
    ss
}
pub fn geometry_interface_declare(info: &CreateInfo) -> String {
    let mut ss = String::new();
    for iface in &info.vertex_out_interfaces {
        let suffix = if iface.instance_name.is_empty() {
            format!("{}_in[]", iface.name)
        } else { "_in[]".to_string() };
        print_interface("in", iface, &suffix, &mut ss);
    }
    ss.push('\n');
    for iface in &info.geometry_out_interfaces {
        let suffix = if iface.instance_name.is_empty() {
            format!("{}_out", iface.name)
        } else { "_out".to_string() };
        print_interface("out", iface, &suffix, &mut ss);
    }
    ss.push('\n');
    ss
}
pub fn compute_layout_declare(info: &CreateInfo) -> String {
    format!("layout(  local_size_x = {}, local_size_y = {}, local_size_z = {}) in;\n\n",
            info.compute_local_size[0], info.compute_local_size[1],
            info.compute_local_size[2])
}

/// Passthrough geometry shader emulation (triangles assumed).
pub fn workaround_geometry_shader_source(info: &CreateInfo, caps: Caps) -> String {
    let do_bary = !caps.native_barycentric && info.builtins.barycentric_coord;
    let mut modified = info.clone();
    modified.geometry_out_interfaces = modified.vertex_out_interfaces.clone();
    modified.geometry_primitive_in = PrimitiveIn::Triangles;
    modified.geometry_primitive_out = PrimitiveOut::TriangleStrip;
    modified.geometry_max_vertices = 3;
    modified.geometry_invocations = -1;
    let mut ss = geometry_layout_declare(&modified);
    ss.push_str(&geometry_interface_declare(&modified));
    if info.builtins.layer { ss.push_str("in int gpu_Layer[];\n"); }
    if info.builtins.viewport_index { ss.push_str("in int gpu_ViewportIndex[];\n"); }
    if do_bary {
        ss.push_str("flat out vec4 gpu_pos[3];\n");
        ss.push_str("smooth out vec3 gpu_BaryCoord;\n");
        ss.push_str("noperspective out vec3 gpu_BaryCoordNoPersp;\n");
    }
    ss.push_str("\nvoid main()\n{\n");
    if do_bary {
        for i in 0..3 {
            ss.push_str(&format!("  gpu_pos[{i}] = gl_in[{i}].gl_Position;\n"));
        }
    }
    for i in 0..3 {
        for iface in &modified.vertex_out_interfaces {
            let base = if iface.instance_name.is_empty() { &iface.name }
                       else { &iface.instance_name };
            for inout in &iface.inouts {
                ss.push_str(&format!("  {base}_out.{} = {base}_in[{i}].{};\n",
                                     inout.name, inout.name));
            }
        }
        if do_bary {
            ss.push_str(&format!("  gpu_BaryCoordNoPersp = gpu_BaryCoord = vec3({}, {}, {});\n",
                                 i32::from(i == 0), i32::from(i == 1), i32::from(i == 2)));
        }
        ss.push_str(&format!("  gl_Position = gl_in[{i}].gl_Position;\n"));
        if info.builtins.clip_control {
            ss.push_str("gl_Position.z = (gl_Position.z + gl_Position.w) * 0.5;\n");
        }
        if info.builtins.layer {
            ss.push_str(&format!("  gl_Layer = gpu_Layer[{i}];\n"));
        }
        if info.builtins.viewport_index {
            ss.push_str(&format!("  gl_ViewportIndex = gpu_ViewportIndex[{i}];\n"));
        }
        ss.push_str("  EmitVertex();\n");
    }
    ss.push_str("}\n");
    ss
}

// ------------------------------------------------------------ GLSL patch
/// Stage patch prelude (before compat-source resolution upstream).
pub fn glsl_patch(stage: GlEnum, caps: Caps) -> String {
    let mut ss = String::from("#version 430\n");
    match stage {
        GL_VERTEX_SHADER => {
            ss.push_str("#extension GL_ARB_shader_draw_parameters : enable\n");
            ss.push_str("#define GPU_ARB_shader_draw_parameters\n");
            ss.push_str("#define gpu_BaseInstance gl_BaseInstanceARB\n");
            ss.push_str("#define GPU_ARB_clip_control\n");
            if caps.layered_rendering {
                ss.push_str("#extension GL_ARB_shader_viewport_layer_array: enable\n");
            }
            if !caps.layered_rendering && caps.vertex_shader_layer {
                ss.push_str("#extension GL_AMD_vertex_shader_layer: enable\n");
            }
            if !caps.layered_rendering && caps.vertex_shader_viewport_index {
                ss.push_str("#extension GL_AMD_vertex_shader_viewport_index: enable\n");
            }
            if caps.native_barycentric {
                ss.push_str("#extension GL_AMD_shader_explicit_vertex_parameter: enable\n");
            }
            ss.push_str("#define gpu_InstanceIndex (gl_InstanceID + gpu_BaseInstance)\n");
            ss.push_str("#define gpu_Array(_type) _type[]\n");
            ss.push_str("#define GPU_VERTEX_SHADER\n");
        }
        GL_GEOMETRY_SHADER => {
            if caps.native_barycentric {
                ss.push_str("#extension GL_AMD_shader_explicit_vertex_parameter: enable\n");
            }
            ss.push_str("#define GPU_ARB_clip_control\n");
            ss.push_str("#define gpu_Array(_type) _type[]\n");
            ss.push_str("#define GPU_GEOMETRY_SHADER\n");
        }
        GL_FRAGMENT_SHADER => {
            if caps.native_barycentric {
                ss.push_str("#extension GL_AMD_shader_explicit_vertex_parameter: enable\n");
            }
            if caps.framebuffer_fetch {
                ss.push_str("#extension GL_EXT_shader_framebuffer_fetch: enable\n");
            }
            if caps.derivative_control {
                ss.push_str("#extension GL_ARB_derivative_control: enable\n");
                ss.push_str("#define GPU_ARB_derivative_control\n");
            }
            if caps.stencil_export {
                ss.push_str("#extension GL_ARB_shader_stencil_export: enable\n");
                ss.push_str("#define GPU_ARB_shader_stencil_export\n");
            }
            ss.push_str("#define GPU_ARB_clip_control\n");
            ss.push_str("#define gpu_Array(_type) _type[]\n");
            ss.push_str("#define GPU_FRAGMENT_SHADER\n");
        }
        GL_COMPUTE_SHADER => {
            ss.push_str("#define gpu_Array(_type) _type[]\n");
            ss.push_str("#define GPU_COMPUTE_SHADER\n");
            ss.push_str("#define GPU_ARB_clip_control\n");
        }
        _ => debug_assert!(false),
    }
    ss
}
pub fn stage_name(stage: GlEnum) -> &'static str {
    match stage {
        GL_VERTEX_SHADER => "vertex", GL_GEOMETRY_SHADER => "geometry",
        GL_FRAGMENT_SHADER => "fragment", GL_COMPUTE_SHADER => "compute",
        _ => "",
    }
}
/// Comment out `#line` directives for consistent error reporting.
pub fn neutralize_line_directives(source: &str) -> String {
    let mut out = source.to_string();
    let mut start = 0;
    while let Some(pos) = out[start..].find("#line ") {
        let pos = start + pos;
        out.replace_range(pos..pos + 2, "//");
        start = pos + 2;
    }
    out
}

// ------------------------------------------------------------- GLShader
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    CreateProgram { program: GlUint },
    ObjectLabel { kind: GlEnum, id: GlUint, name: String },
    CreateShader { stage: GlEnum, shader: GlUint },
    ShaderSource { shader: GlUint, byte_len: usize },
    CompileShader { shader: GlUint },
    DeleteShader { shader: GlUint },
    ShaderFree { shader: GlUint },
    ProgramFree { program: GlUint },
    AttachShader { program: GlUint, shader: GlUint },
    LinkProgram { program: GlUint },
    UseProgram { program: GlUint },
    UniformFloat { location: i32, comp_len: i32, array_size: i32 },
    UniformInt { location: i32, comp_len: i32, array_size: i32 },
    PrintLog { stage_label: &'static str, is_error: bool },
    DumpSource { file_name: String },
    DebugGroupBegin { name: String },
    DebugGroupEnd,
    ProgramBinary { program: GlUint, format: u32, size: usize },
    DeleteProgram { program: GlUint },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSource { pub source: String, pub source_ref: Option<String> }
impl GlSource {
    pub fn new(text: &str, is_dependency: bool) -> Self {
        if is_dependency {
            Self { source: String::new(), source_ref: Some(text.into()) }
        } else { Self { source: text.into(), source_ref: None } }
    }
    pub fn as_str(&self) -> &str { self.source_ref.as_deref().unwrap_or(&self.source) }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSources(pub Vec<GlSource>);
impl GlSources {
    /// Assignment skips empty sources (compiler may not keep them
    /// NUL-terminated).
    pub fn assign(&mut self, other: &[(&str, bool)]) {
        self.0.clear();
        for (text, is_dep) in other {
            if text.is_empty() { continue; }
            self.0.push(GlSource::new(text, *is_dep));
        }
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn sources_get(&self) -> Vec<String> {
        self.0.iter().map(|s| s.as_str().to_string()).collect()
    }
    pub fn to_string_joined(&self) -> String {
        self.0.iter().map(GlSource::as_str).collect()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSourcesBaked { pub comp: String, pub vert: String,
                            pub geom: String, pub frag: String }
impl GlSourcesBaked {
    pub fn size(&self) -> usize {
        [&self.comp, &self.vert, &self.geom, &self.frag].iter()
            .map(|s| if s.is_empty() { 0 } else { s.len() + 1 }).sum()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlProgram {
    pub program_id: GlUint, pub vert_shader: GlUint, pub geom_shader: GlUint,
    pub frag_shader: GlUint, pub compute_shader: GlUint,
}
impl GlProgram {
    pub fn destroy(&self, actions: &mut Vec<GlAction>) {
        for shader in [self.vert_shader, self.geom_shader,
                       self.frag_shader, self.compute_shader] {
            actions.push(GlAction::ShaderFree { shader });
        }
        actions.push(GlAction::ProgramFree { program: self.program_id });
    }
    /// `program_link`: create if needed, attach present stages, link.
    pub fn program_link(&mut self, name: &str, next_id: &mut dyn FnMut() -> GlUint,
                        actions: &mut Vec<GlAction>) {
        if self.program_id == 0 {
            self.program_id = next_id();
            actions.push(GlAction::CreateProgram { program: self.program_id });
            actions.push(GlAction::ObjectLabel {
                kind: GL_PROGRAM, id: self.program_id, name: name.into() });
        }
        for shader in [self.vert_shader, self.geom_shader,
                       self.frag_shader, self.compute_shader] {
            if shader != 0 {
                actions.push(GlAction::AttachShader { program: self.program_id, shader });
            }
        }
        actions.push(GlAction::LinkProgram { program: self.program_id });
    }
}

/// Specialization state: types + values.
#[derive(Clone, Debug, Default)]
pub struct SpecConstants { pub types: Vec<ShaderType>, pub values: Vec<u32> }

/// `GLShader`.
#[derive(Debug, Default)]
pub struct GlShader {
    pub name: String,
    pub program_cache: Vec<(Vec<u32>, GlProgram)>,
    pub main_program_index: Option<usize>,
    pub is_codegen_only: bool,
    pub vertex_sources: GlSources,
    pub geometry_sources: GlSources,
    pub fragment_sources: GlSources,
    pub compute_sources: GlSources,
    pub specialization_constant_names: Vec<String>,
    pub constants: SpecConstants,
    pub compilation_failed: bool,
    pub debug_source: String,
    pub skip_preprocessor: bool,
    pub debug_gpu: bool,
    pub debug_log_source_on_error: bool,
    pub caps: Caps,
    pub actions: Vec<GlAction>,
}
impl GlShader {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn has_specialization_constants(&self) -> bool {
        !self.constants.types.is_empty()
    }
    /// `init`: record constant names, create main program variant.
    pub fn init(&mut self, constant_names: Vec<String>, constants: SpecConstants,
                is_codegen_only: bool, next_id: &mut dyn FnMut() -> GlUint) {
        self.is_codegen_only = is_codegen_only;
        self.specialization_constant_names = constant_names;
        self.constants = constants;
        let key = self.constants.values.clone();
        let idx = self.program_cache.iter().position(|(k, _)| *k == key)
            .unwrap_or_else(|| {
                self.program_cache.push((key, GlProgram::default()));
                self.program_cache.len() - 1
            });
        self.main_program_index = Some(idx);
        if self.program_cache[idx].1.program_id == 0 {
            let program = next_id();
            self.program_cache[idx].1.program_id = program;
            self.actions.push(GlAction::CreateProgram { program });
            self.actions.push(GlAction::ObjectLabel {
                kind: GL_PROGRAM, id: program, name: self.name.clone() });
        }
    }
    fn main_program(&mut self) -> &mut GlProgram {
        let idx = self.main_program_index.expect("init first");
        &mut self.program_cache[idx].1
    }
    pub fn is_compute(&self) -> bool {
        if !self.vertex_sources.is_empty() { return false; }
        if !self.compute_sources.is_empty() { return true; }
        self.main_program_index
            .and_then(|i| self.program_cache.get(i))
            .is_some_and(|(_, p)| p.compute_shader != 0)
    }
    pub fn get_sources(&self) -> GlSourcesBaked {
        GlSourcesBaked { comp: self.compute_sources.to_string_joined(),
            vert: self.vertex_sources.to_string_joined(),
            geom: self.geometry_sources.to_string_joined(),
            frag: self.fragment_sources.to_string_joined() }
    }

    /// `create_shader_stage`. `compile_ok`/`log` stand in for driver
    /// results; sources are patched in slots 0/1.
    pub fn create_shader_stage(&mut self, stage: GlEnum, sources_in: Vec<String>,
                               stage_sources: &mut GlSources,
                               constants_state: &SpecConstants,
                               compile_ok: bool, log: &str,
                               next_id: &mut dyn FnMut() -> GlUint) -> GlUint {
        let mut sources = sources_in;
        let mut constants_source = String::new();
        if self.has_specialization_constants() {
            constants_source = constants_declare(
                &self.specialization_constant_names, &constants_state.types,
                &constants_state.values);
            if sources.is_empty() {
                sources = stage_sources.sources_get();
            }
        }
        while sources.len() <= SOURCES_INDEX_SPECIALIZATION_CONSTANTS {
            sources.push(String::new());
        }
        sources[SOURCES_INDEX_VERSION] = glsl_patch(stage, self.caps);
        sources[SOURCES_INDEX_SPECIALIZATION_CONSTANTS] = constants_source;
        if self.is_codegen_only {
            while stage_sources.0.len() <= SOURCES_INDEX_SPECIALIZATION_CONSTANTS {
                stage_sources.0.push(GlSource::default());
            }
            stage_sources.0[SOURCES_INDEX_VERSION].source =
                sources[SOURCES_INDEX_VERSION].clone();
            stage_sources.0[SOURCES_INDEX_SPECIALIZATION_CONSTANTS].source =
                sources[SOURCES_INDEX_SPECIALIZATION_CONSTANTS].clone();
        }
        if self.debug_log_source_on_error {
            self.debug_source += &format!("\n\n----------{}----------\n\n", stage_name(stage));
            for s in &sources { self.debug_source += s; }
        }
        if self.is_codegen_only { return 0; }
        let shader = next_id();
        if shader == 0 {
            self.compilation_failed = true;
            return 0;
        }
        self.actions.push(GlAction::CreateShader { stage, shader });
        let concat: String = sources.concat();
        let full_name = format!("{}_{}", self.name, stage_name(stage));
        self.actions.push(GlAction::DumpSource { file_name: format!("{full_name}.glsl") });
        if !self.skip_preprocessor {
            self.actions.push(GlAction::DumpSource {
                file_name: format!("{full_name}.expanded.glsl") });
        }
        let concat = neutralize_line_directives(&concat);
        self.actions.push(GlAction::ShaderSource { shader, byte_len: concat.len() });
        self.actions.push(GlAction::CompileShader { shader });
        if (!compile_ok || self.debug_gpu) && !log.is_empty() {
            let label = match stage {
                GL_VERTEX_SHADER => "VertShader", GL_GEOMETRY_SHADER => "GeomShader",
                GL_FRAGMENT_SHADER => "FragShader", _ => "ComputeShader",
            };
            self.actions.push(GlAction::PrintLog { stage_label: label, is_error: !compile_ok });
        }
        if !compile_ok {
            self.actions.push(GlAction::DeleteShader { shader });
            self.compilation_failed = true;
            return 0;
        }
        self.actions.push(GlAction::ObjectLabel {
            kind: stage, id: shader, name: self.name.clone() });
        shader
    }
    fn update_program_and_sources(&self, stage_sources: &mut GlSources,
                                  sources: &[(&str, bool)]) {
        let store = self.has_specialization_constants() || self.is_codegen_only;
        if store && stage_sources.is_empty() {
            stage_sources.assign(sources);
        }
    }
    /// One `*_shader_from_glsl` entry point.
    pub fn stage_from_glsl(&mut self, stage: GlEnum, sources: &[(&str, bool)],
                           compile_ok: bool, next_id: &mut dyn FnMut() -> GlUint) {
        let mut stage_sources = match stage {
            GL_VERTEX_SHADER => std::mem::take(&mut self.vertex_sources),
            GL_GEOMETRY_SHADER => std::mem::take(&mut self.geometry_sources),
            GL_FRAGMENT_SHADER => std::mem::take(&mut self.fragment_sources),
            _ => std::mem::take(&mut self.compute_sources),
        };
        self.update_program_and_sources(&mut stage_sources, sources);
        let owned: Vec<String> = sources.iter().map(|(s, _)| s.to_string()).collect();
        let constants = self.constants.clone();
        let shader = self.create_shader_stage(stage, owned, &mut stage_sources,
                                              &constants, compile_ok, "", next_id);
        match stage {
            GL_VERTEX_SHADER => { self.vertex_sources = stage_sources;
                                  self.main_program().vert_shader = shader; }
            GL_GEOMETRY_SHADER => { self.geometry_sources = stage_sources;
                                    self.main_program().geom_shader = shader; }
            GL_FRAGMENT_SHADER => { self.fragment_sources = stage_sources;
                                    self.main_program().frag_shader = shader; }
            _ => { self.compute_sources = stage_sources;
                   self.main_program().compute_shader = shader; }
        }
    }
    /// `finalize`: geometry injection, link, post-finalize.
    pub fn finalize(&mut self, info: Option<&CreateInfo>, link_ok: bool,
                    next_id: &mut dyn FnMut() -> GlUint) -> bool {
        if self.compilation_failed { return false; }
        if let Some(info) = info {
            if do_geometry_shader_injection(info, self.caps) {
                let source = workaround_geometry_shader_source(info, self.caps);
                self.stage_from_glsl(GL_GEOMETRY_SHADER,
                                     &[("version", false), ("", false), (&source, false)],
                                     true, next_id);
            }
        }
        if self.is_codegen_only { return true; }
        let name = self.name.clone();
        let mut actions = std::mem::take(&mut self.actions);
        self.main_program().program_link(&name, next_id, &mut actions);
        self.actions = actions;
        self.post_finalize(link_ok)
    }
    pub fn post_finalize(&mut self, link_ok: bool) -> bool {
        if !link_ok {
            self.actions.push(GlAction::PrintLog { stage_label: "Linking", is_error: true });
            return false;
        }
        self.is_codegen_only = false;
        true
    }
    /// `program_get`: cached specialized variant, compiled on demand.
    pub fn program_get(&mut self, constants_state: Option<&SpecConstants>,
                       compile_ok: bool, link_ok: bool,
                       next_id: &mut dyn FnMut() -> GlUint) -> usize {
        let Some(constants_state) = constants_state else {
            return self.main_program_index.expect("main program");
        };
        debug_assert!(self.has_specialization_constants());
        let key = constants_state.values.clone();
        let idx = self.program_cache.iter().position(|(k, _)| *k == key)
            .unwrap_or_else(|| {
                self.program_cache.push((key, GlProgram::default()));
                self.program_cache.len() - 1
            });
        if self.program_cache[idx].1.program_id != 0 { return idx; }
        let stages = [
            (GL_VERTEX_SHADER, std::mem::take(&mut self.vertex_sources)),
            (GL_GEOMETRY_SHADER, std::mem::take(&mut self.geometry_sources)),
            (GL_FRAGMENT_SHADER, std::mem::take(&mut self.fragment_sources)),
            (GL_COMPUTE_SHADER, std::mem::take(&mut self.compute_sources)),
        ];
        let mut shaders = [0; 4];
        let mut restored = Vec::new();
        for (i, (stage, mut sources)) in stages.into_iter().enumerate() {
            if !sources.is_empty() {
                shaders[i] = self.create_shader_stage(stage, Vec::new(), &mut sources,
                                                      constants_state, compile_ok, "", next_id);
            }
            restored.push(sources);
        }
        self.vertex_sources = restored.remove(0);
        self.geometry_sources = restored.remove(0);
        self.fragment_sources = restored.remove(0);
        self.compute_sources = restored.remove(0);
        {
            let program = &mut self.program_cache[idx].1;
            program.vert_shader = shaders[0];
            program.geom_shader = shaders[1];
            program.frag_shader = shaders[2];
            program.compute_shader = shaders[3];
        }
        if self.is_codegen_only {
            let program_id = next_id();
            self.program_cache[idx].1.program_id = program_id;
            self.actions.push(GlAction::CreateProgram { program: program_id });
            self.actions.push(GlAction::ObjectLabel {
                kind: GL_PROGRAM, id: program_id, name: self.name.clone() });
            return idx;
        }
        self.actions.push(GlAction::DebugGroupBegin {
            name: "GPU_DEBUG_SHADER_SPECIALIZATION_GROUP".into() });
        self.actions.push(GlAction::DebugGroupBegin { name: self.name.clone() });
        let name = self.name.clone();
        let mut actions = std::mem::take(&mut self.actions);
        self.program_cache[idx].1.program_link(&name, next_id, &mut actions);
        self.actions = actions;
        debug_assert!(link_ok);
        self.actions.push(GlAction::DebugGroupEnd);
        self.actions.push(GlAction::DebugGroupEnd);
        idx
    }
    pub fn bind(&mut self, constants_state: Option<&SpecConstants>,
                next_id: &mut dyn FnMut() -> GlUint) {
        let idx = self.program_get(constants_state, true, true, next_id);
        let program = self.program_cache[idx].1.program_id;
        self.actions.push(GlAction::UseProgram { program });
    }
    pub fn unbind(&mut self, debug_build: bool) {
        if debug_build { self.actions.push(GlAction::UseProgram { program: 0 }); }
    }
    pub fn uniform_float(&mut self, location: i32, comp_len: i32, array_size: i32) {
        debug_assert!(matches!(comp_len, 1 | 2 | 3 | 4 | 9 | 16));
        self.actions.push(GlAction::UniformFloat { location, comp_len, array_size });
    }
    pub fn uniform_int(&mut self, location: i32, comp_len: i32, array_size: i32) {
        debug_assert!(matches!(comp_len, 1 | 2 | 3 | 4));
        self.actions.push(GlAction::UniformInt { location, comp_len, array_size });
    }
}

// ---------------------------------------------------- subprocess compiler
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkerState { CompilationRequested, CompilationReady,
                       CompilationFinished, #[default] Available }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind { Compute, Graphics, GraphicsWithGeometry }
/// Shared-memory source header layout decision (`compile`).
pub fn classify_sources(sources: &GlSourcesBaked) -> SourceKind {
    if !sources.comp.is_empty() {
        debug_assert!(sources.vert.is_empty() && sources.geom.is_empty()
                      && sources.frag.is_empty());
        SourceKind::Compute
    } else {
        debug_assert!(!sources.vert.is_empty() && !sources.frag.is_empty());
        if sources.geom.is_empty() { SourceKind::Graphics }
        else { SourceKind::GraphicsWithGeometry }
    }
}
/// Worker shared-memory/semaphore naming: pid + timestamp + pipe id.
pub fn worker_name(pid: u32, time_ms: u64, pipe_id: usize) -> String {
    format!("BLENDER_SHADER_COMPILER_{pid}_{time_ms}_{pipe_id}")
}

/// `GLCompilerWorker` protocol over stand-in IPC.
#[derive(Debug)]
pub struct GlCompilerWorker {
    pub state: WorkerState,
    pub compilation_start: f64,
    pub name: String,
    pub shared: Vec<u8>,
    pub subprocess_running: bool,
    pub start_signals: u32,
    pub close_signals: u32,
}
impl GlCompilerWorker {
    pub fn new(pid: u32, time_ms: u64, pipe_id: usize, shared_size: usize) -> Self {
        Self { state: WorkerState::Available, compilation_start: 0.0,
               name: worker_name(pid, time_ms, pipe_id),
               shared: vec![0; shared_size], subprocess_running: true,
               start_signals: 0, close_signals: 0 }
    }
    /// Destructor: close semaphore, then start so the subprocess can
    /// reach the close check.
    pub fn destroy(&mut self) {
        self.close_signals += 1;
        self.start_signals += 1;
    }
    /// `compile`: pack sources NUL-separated into shared memory.
    pub fn compile(&mut self, sources: &GlSourcesBaked, now: f64) -> SourceKind {
        debug_assert_eq!(self.state, WorkerState::Available);
        let mut offset = 0;
        for src in [&sources.comp, &sources.vert, &sources.geom, &sources.frag] {
            if !src.is_empty() {
                self.shared[offset..offset + src.len()].copy_from_slice(src.as_bytes());
                offset += src.len() + 1;
            }
        }
        debug_assert!(offset <= self.shared.len());
        let kind = classify_sources(sources);
        self.start_signals += 1;
        self.state = WorkerState::CompilationRequested;
        self.compilation_start = now;
        kind
    }
    pub fn is_lost(&self, now: f64) -> bool {
        !self.subprocess_running
            || (self.state == WorkerState::CompilationRequested
                && now - self.compilation_start > WORKER_TIMEOUT_SECONDS)
    }
    /// `block_until_ready`: poll end semaphore; on loss, delete the
    /// cached binary named by a `SOURCE_HASH:` prefix. Returns the path
    /// to delete, if any.
    pub fn block_until_ready(&mut self, end_ready: &mut dyn Iterator<Item = bool>,
                             now: &dyn Fn() -> f64, cache_dir: &str)
                             -> Result<(), Option<String>> {
        debug_assert!(matches!(self.state,
            WorkerState::CompilationRequested | WorkerState::CompilationReady));
        if self.state == WorkerState::CompilationReady { return Ok(()); }
        loop {
            if end_ready.next().unwrap_or(false) { break; }
            if self.is_lost(now()) {
                let shared = String::from_utf8_lossy(&self.shared);
                let delete = shared.strip_prefix("SOURCE_HASH:")
                    .map(|rest| format!("{cache_dir}/{}",
                                        rest.split('\0').next().unwrap_or("")));
                return Err(delete);
            }
        }
        self.state = WorkerState::CompilationReady;
        Ok(())
    }
    /// `load_program_binary`.
    pub fn load_program_binary(&mut self, program: GlUint, binary_format: u32,
                               binary_size: usize, end_ready: &mut dyn Iterator<Item = bool>,
                               now: &dyn Fn() -> f64,
                               actions: &mut Vec<GlAction>) -> bool {
        if self.block_until_ready(end_ready, now, "").is_err() { return false; }
        self.state = WorkerState::CompilationFinished;
        if binary_size > 0 {
            actions.push(GlAction::DebugGroupBegin { name: "Load Binary".into() });
            actions.push(GlAction::ProgramBinary {
                program, format: binary_format, size: binary_size });
            actions.push(GlAction::DebugGroupEnd);
            return true;
        }
        false
    }
    pub fn release(&mut self) { self.state = WorkerState::Available; }
}

/// Async-vs-local decision shared by compile/specialize paths.
pub fn do_async_compilation(sources: &GlSourcesBaked, shared_sources_capacity: usize) -> bool {
    sources.size() <= shared_sources_capacity
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codegen_tables() {
        assert_eq!(type_str(ShaderType::Ushort3), "uvec3");
        assert_eq!(component_type(ShaderType::Bool), ShaderType::Int);
        assert_eq!(image_format_str("SFLOAT_16_16_16_16"), "rgba16f");
        assert_eq!(image_type_str(ImageType { kind: ImageKind::Uint,
            shape: ImageShape::Dim2, array: true }, false), "usampler2DArray ");
        assert_eq!(qualifier_str(Qualifiers::default()), "restrict writeonly readonly ");
    }
    #[test]
    fn resources_and_constants() {
        let mut info = CreateInfo::default();
        info.compilation_constants.push(CompilationConstant {
            ty: ShaderType::Bool, name: "USE_X".into(), value: 1 });
        info.push_constants.push(PushConstant {
            ty: ShaderType::Float4x4, name: "ModelMatrix".into(), array_size: 0 });
        info.specialization_constant_count = 1;
        let out = resources_declare(&info, 570, "gl_shader.cc");
        assert!(out.contains("const bool USE_X=true;"));
        assert!(out.contains("layout(location = 0) uniform mat4 ModelMatrix;"));
        let c = constants_declare(&["F".into()], &[ShaderType::Float],
                                  &[f32::NAN.to_bits()]);
        assert!(c.contains("uintBitsToFloat("));
    }
    #[test]
    fn vertex_fragment_interfaces() {
        let mut info = CreateInfo::default();
        info.vertex_inputs.push(VertIn { index: 0, ty: ShaderType::Float3, name: "pos".into() });
        info.builtins.clip_control = true;
        info.builtins.layer = true;
        let caps = Caps { layered_rendering: true, ..Default::default() };
        let vert = vertex_interface_declare(&info, caps);
        assert!(vert.contains("#define gpu_Layer gl_Layer"));
        assert!(vert.contains("main_function_"));
        info.fragment_outputs.push(FragOut { index: 0, blend: DualBlend::Src1,
                                             ty: ShaderType::Float4, name: "col".into() });
        let frag = fragment_interface_declare(&info, caps);
        assert!(frag.contains("layout(location = 0, index = 1) out vec4 col;"));
        assert!(frag.contains("layout(depth_unchanged) out float gl_FragDepth;"));
    }
    #[test]
    fn geometry_injection_and_workaround() {
        let mut info = CreateInfo::default();
        info.builtins.barycentric_coord = true;
        info.vertex_out_interfaces.push(StageInterface {
            name: "iface".into(), instance_name: "v".into(),
            inouts: vec![InOut { interp: Interpolation::Smooth,
                                 ty: ShaderType::Float2, name: "uv".into() }] });
        assert!(do_geometry_shader_injection(&info, Caps::default()));
        let src = workaround_geometry_shader_source(&info, Caps::default());
        assert!(src.contains("v_out.uv = v_in[0].uv;"));
        assert!(src.contains("gpu_BaryCoordNoPersp = gpu_BaryCoord = vec3(0, 1, 0);"));
        assert_eq!(src.matches("EmitVertex();").count(), 3);
    }
    #[test]
    fn patch_and_line_directives() {
        let patch = glsl_patch(GL_FRAGMENT_SHADER,
            Caps { framebuffer_fetch: true, stencil_export: true, ..Default::default() });
        assert!(patch.starts_with("#version 430\n"));
        assert!(patch.contains("GL_EXT_shader_framebuffer_fetch"));
        // Upstream overwrites the first two bytes of "#line " with '/'
        // (concat_source[start_pos] and [start_pos + 1]), so "#line"
        // becomes "//ine", not "//line".
        assert_eq!(neutralize_line_directives("#line 1 \"x\"\n#line 2"),
                   "//ine 1 \"x\"\n//ine 2");
    }
    #[test]
    fn shader_lifecycle_and_specialization_cache() {
        let mut shader = GlShader::new("test");
        let mut id = 0;
        let mut next = || { id += 1; id };
        shader.init(vec!["USE_X".into()],
                    SpecConstants { types: vec![ShaderType::Bool], values: vec![0] },
                    false, &mut next);
        shader.stage_from_glsl(GL_VERTEX_SHADER,
            &[("version", false), ("", false), ("void main(){}", false)], true, &mut next);
        shader.stage_from_glsl(GL_FRAGMENT_SHADER,
            &[("version", false), ("", false), ("void main(){}", false)], true, &mut next);
        assert!(shader.finalize(None, true, &mut next));
        let idx = shader.program_get(
            Some(&SpecConstants { types: vec![ShaderType::Bool], values: vec![1] }),
            true, true, &mut next);
        assert_ne!(idx, shader.main_program_index.unwrap());
        // Cached: second lookup returns same variant without recompiling.
        let compiles = shader.actions.iter()
            .filter(|a| matches!(a, GlAction::CompileShader { .. })).count();
        let idx2 = shader.program_get(
            Some(&SpecConstants { types: vec![ShaderType::Bool], values: vec![1] }),
            true, true, &mut next);
        assert_eq!(idx, idx2);
        assert_eq!(shader.actions.iter()
            .filter(|a| matches!(a, GlAction::CompileShader { .. })).count(), compiles);
    }
    #[test]
    fn worker_protocol() {
        let mut worker = GlCompilerWorker::new(123, 456, 7, 1024);
        assert_eq!(worker.name, "BLENDER_SHADER_COMPILER_123_456_7");
        let sources = GlSourcesBaked { vert: "v".into(), frag: "f".into(),
                                       ..Default::default() };
        assert_eq!(worker.compile(&sources, 100.0), SourceKind::Graphics);
        assert!(!worker.is_lost(129.0));
        assert!(worker.is_lost(131.0));
        let mut actions = Vec::new();
        assert!(worker.load_program_binary(9, 0x1234, 64,
                                           &mut [true].into_iter(), &|| 101.0,
                                           &mut actions));
        assert_eq!(worker.state, WorkerState::CompilationFinished);
        worker.release();
        assert_eq!(worker.state, WorkerState::Available);
        assert!(do_async_compilation(&sources, 1024));
    }
}
