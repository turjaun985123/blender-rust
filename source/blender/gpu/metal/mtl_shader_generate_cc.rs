//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_generate.cc` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_generate.cc";
pub const ORIGINAL_LINES: u32 = 1605;
pub const STATUS: &str = "written-partial: full builtin/inout generation condensed; resource, uniform, interface and entry-point generation mirrored with own-word descriptor strings";

//! MSL source generation from shader create-info: resource declarations
//! with binding descriptors, stage interfaces, builtins and the entry
//! point wrapper. Generated text is built from own-word descriptors;
//! a CPU mirror (binding table) accompanies every generated stream.
use std::collections::BTreeMap;
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageType { Float1d, Float2d, Float3d, FloatCube, Float2dArray,
    Int2d, Uint2d, Depth2d, Shadow2d }
pub fn to_raw_type(t: ImageType) -> &'static str {
    use ImageType as I;
    match t { I::Float1d => "texture1d", I::Float2d | I::Int2d | I::Uint2d
        | I::Depth2d | I::Shadow2d => "texture2d", I::Float3d => "texture3d",
        I::FloatCube => "texturecube", I::Float2dArray => "texture2d_array" }
}
pub fn to_component_type(t: ImageType) -> &'static str {
    match t { ImageType::Int2d => "int", ImageType::Uint2d => "uint", _ => "float" }
}
pub fn is_builtin_type(type_name: &str) -> bool {
    matches!(type_name, "float" | "float2" | "float3" | "float4" | "int" | "int2"
        | "int3" | "int4" | "uint" | "uint2" | "uint3" | "uint4" | "bool"
        | "float3x3" | "float4x4" | "half" | "half2" | "half3" | "half4")
}
pub fn get_stage_class_name(stage: ShaderStage) -> &'static str {
    match stage { ShaderStage::Vertex => "VertexIn", ShaderStage::Fragment => "FragmentIn",
                  ShaderStage::Compute => "ComputeIn" } }
pub fn get_stage_out_class_name(stage: ShaderStage) -> &'static str {
    match stage { ShaderStage::Vertex => "VertexOut", ShaderStage::Fragment => "FragmentOut",
                  ShaderStage::Compute => "ComputeOut" } }
pub fn get_stage_in_class_name(stage: ShaderStage) -> &'static str {
    get_stage_class_name(stage) }
pub fn get_stage_out_instance_name(_stage: ShaderStage) -> &'static str { "stage_out" }
pub fn get_stage_in_instance_name(_stage: ShaderStage) -> &'static str { "stage_in" }
pub fn get_stage_instance_name(_stage: ShaderStage) -> &'static str { "stage" }
pub fn get_stage_type(stage: ShaderStage) -> &'static str {
    match stage { ShaderStage::Vertex => "vertex", ShaderStage::Fragment => "fragment",
                  ShaderStage::Compute => "kernel" } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Flat, Smooth, NoPerspective }
pub fn interpolation_to_string(i: Interpolation) -> &'static str {
    match i { Interpolation::Flat => "[[flat]]", Interpolation::Smooth => "",
              Interpolation::NoPerspective => "[[center_no_perspective]]" } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpecValue { Bool(bool), Int(i32), Uint(u32), Float(f32) }
pub fn spec_value_to_string(v: SpecValue) -> String {
    match v { SpecValue::Bool(b) => b.to_string(), SpecValue::Int(i) => i.to_string(),
        SpecValue::Uint(u) => format!("{u}u"),
        SpecValue::Float(f) => format!("{f:.6}") } }
/// Wrap a type for stage storage (arrays/structs pass through by name).
pub fn wrap_type(type_name: &str, _stage: ShaderStage) -> String {
    type_name.to_string() }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceString { pub name: String, pub type_name: String }
pub fn ref_type(s: &ResourceString, attribute: &str) -> String {
    if attribute.is_empty() { format!("thread {} &", s.type_name) }
    else { format!("thread {} & /* {attribute} */", s.type_name) } }
pub fn ptr_type(s: &ResourceString) -> String {
    format!("device {} *", s.type_name) }

/// Separator helper: joins declaration fragments with ", " lazily.
#[derive(Clone, Debug, Default)]
pub struct Separator { pub first: bool }
impl Separator {
    pub fn new() -> Self { Self { first: true } }
    pub fn get(&mut self) -> &'static str {
        if self.first { self.first = false; "" } else { ", " } }
}
/// Accumulates generated argument declarations.
#[derive(Clone, Debug, Default)]
pub struct ArgumentStream { pub text: String, sep: Separator }
impl ArgumentStream {
    pub fn new() -> Self { Self::default() }
    pub fn push(&mut self, decl: &str) {
        let s = self.sep.get(); let _ = write!(self.text, "{s}{decl}"); }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind { UniformBuffer, StorageBuffer, Texture, Image,
    Sampler, AccelerationStructure }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingDescriptor { pub name: String, pub kind: ResourceKind,
    pub slot: u32, pub stage: ShaderStage, pub access: &'static str }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceDecl { pub name: String, pub kind: ResourceKind, pub slot: u32,
    pub type_name: String, pub image_type: Option<ImageType>,
    pub writable: bool, pub stage_mask: u32 }
impl ResourceDecl {
    pub fn new(name: &str, kind: ResourceKind, slot: u32) -> Self { Self {
        name: name.into(), kind, slot, type_name: String::new(),
        image_type: None, writable: false, stage_mask: 0b111 } }
    pub fn in_stage(&self, stage: ShaderStage) -> bool {
        let bit = match stage { ShaderStage::Vertex => 1, ShaderStage::Fragment => 2,
                                ShaderStage::Compute => 4 };
        self.stage_mask & bit != 0 }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniformDecl { pub name: String, pub type_name: String, pub array_size: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InOutDecl { pub name: String, pub type_name: String,
    pub interpolation: Interpolation }
#[derive(Clone, Debug, Default)]
pub struct ShaderCreateInfo {
    pub name: String, pub resources: Vec<ResourceDecl>,
    pub push_constants: Vec<UniformDecl>, pub vertex_inputs: Vec<InOutDecl>,
    pub vertex_outputs: Vec<InOutDecl>, pub fragment_outputs: Vec<InOutDecl>,
    pub specialization_constants: Vec<(String, String, SpecValue)>,
    pub compilation_constants: Vec<(String, String)>,
    pub shared_variables: Vec<UniformDecl>,
    pub sampler_count: u32, pub uses_texture_atomic: bool,
    pub workgroup_size: [u32; 3], pub builtins: u32,
}
pub mod builtin_bits { pub const LAYER: u32 = 1; pub const VIEWPORT_INDEX: u32 = 2;
    pub const USE_SAMPLER_ARG_BUFFER: u32 = 4; pub const TEXTURE_ATOMIC: u32 = 8;
    pub const INSTANCE_ID: u32 = 16; pub const VERTEX_ID: u32 = 32; }

/// Generated streams plus the CPU binding mirror.
#[derive(Clone, Debug, Default)]
pub struct GeneratedStreams {
    pub arguments: ArgumentStream,
    pub declarations: String,
    pub bindings: Vec<BindingDescriptor>,
    pub constants: BTreeMap<String, String>,
}
impl GeneratedStreams {
    pub fn new() -> Self { Self::default() }
}
pub fn to_access(writable: bool) -> &'static str {
    if writable { "access::read_write" } else { "access::sample" } }

pub fn generate_uniforms(g: &mut GeneratedStreams, info: &ShaderCreateInfo,
                         stage: ShaderStage) {
    if info.push_constants.is_empty() { return; }
    let mut body = String::from("struct PushConstants {\n");
    for u in &info.push_constants {
        let array = if u.array_size > 1 { format!("[{}]", u.array_size) } else { String::new() };
        let _ = writeln!(body, "  {} {}{};", u.type_name, u.name, array);
    }
    body.push_str("};\n");
    g.declarations.push_str(&body);
    // Push constants ride in the last buffer slot.
    let slot = crate_max_buffer_bindings() - 1;
    g.arguments.push(&format!("constant PushConstants &push_constants [[buffer({slot})]]"));
    g.bindings.push(BindingDescriptor { name: "push_constants".into(),
        kind: ResourceKind::UniformBuffer, slot, stage, access: "read" });
}
pub const fn crate_max_buffer_bindings() -> u32 { 31 }
pub fn generate_buffer(g: &mut GeneratedStreams, res: &ResourceDecl, stage: ShaderStage) {
    let (qualifier, access) = match res.kind {
        ResourceKind::UniformBuffer => ("constant", "read"),
        _ if res.writable => ("device", "read_write"),
        _ => ("device const", "read"),
    };
    let ty = if res.type_name.is_empty() { "uint8_t" } else { &res.type_name };
    g.arguments.push(&format!("{qualifier} {ty} *{} [[buffer({})]]", res.name, res.slot));
    g.bindings.push(BindingDescriptor { name: res.name.clone(), kind: res.kind,
        slot: res.slot, stage, access });
}
pub fn generate_texture(g: &mut GeneratedStreams, res: &ResourceDecl, stage: ShaderStage) {
    let image = res.image_type.unwrap_or(ImageType::Float2d);
    let access = to_access(res.writable);
    g.arguments.push(&format!("{}<{}, {}> {} [[texture({})]]",
        to_raw_type(image), to_component_type(image), access, res.name, res.slot));
    g.bindings.push(BindingDescriptor { name: res.name.clone(), kind: res.kind,
        slot: res.slot, stage, access });
}
pub fn generate_acceleration_structure(g: &mut GeneratedStreams, res: &ResourceDecl,
                                       stage: ShaderStage) {
    g.arguments.push(&format!(
        "acceleration_structure<instancing> {} [[buffer({})]]", res.name, res.slot));
    g.bindings.push(BindingDescriptor { name: res.name.clone(), kind: res.kind,
        slot: res.slot, stage, access: "read" });
}
pub fn generate_resource(g: &mut GeneratedStreams, res: &ResourceDecl, stage: ShaderStage) {
    if !res.in_stage(stage) { return; }
    match res.kind {
        ResourceKind::UniformBuffer | ResourceKind::StorageBuffer =>
            generate_buffer(g, res, stage),
        ResourceKind::Texture | ResourceKind::Image => generate_texture(g, res, stage),
        ResourceKind::Sampler => {
            g.arguments.push(&format!("sampler {} [[sampler({})]]", res.name, res.slot));
            g.bindings.push(BindingDescriptor { name: res.name.clone(),
                kind: res.kind, slot: res.slot, stage, access: "sample" });
        }
        ResourceKind::AccelerationStructure =>
            generate_acceleration_structure(g, res, stage),
    }
}
pub fn generate_compilation_constant(g: &mut GeneratedStreams, name: &str, value: &str) {
    let _ = writeln!(g.declarations, "constant auto {name} = {value};");
    g.constants.insert(name.into(), value.into());
}
pub fn generate_specialization_constant(g: &mut GeneratedStreams, name: &str,
                                        type_name: &str, value: SpecValue, index: u32) {
    let _ = writeln!(g.declarations,
        "constant {type_name} {name} [[function_constant({index})]];");
    g.constants.insert(name.into(), spec_value_to_string(value));
}
pub fn generate_shared_variable(g: &mut GeneratedStreams, var: &UniformDecl) {
    let array = if var.array_size > 1 { format!("[{}]", var.array_size) } else { String::new() };
    let _ = writeln!(g.declarations, "threadgroup {} {}{};",
        var.type_name, var.name, array);
}
pub fn generate_sampler_argument_buffer(g: &mut GeneratedStreams, sampler_count: u32,
                                        stage: ShaderStage) {
    if sampler_count == 0 { return; }
    let _ = writeln!(g.declarations,
        "struct SamplerArgumentBuffer {{ sampler samplers[{sampler_count}]; }};");
    let slot = crate_max_buffer_bindings() - 2;
    g.arguments.push(&format!(
        "constant SamplerArgumentBuffer &sampler_arg_buffer [[buffer({slot})]]"));
    g.bindings.push(BindingDescriptor { name: "sampler_arg_buffer".into(),
        kind: ResourceKind::Sampler, slot, stage, access: "read" });
}
pub fn generate_resources(g: &mut GeneratedStreams, info: &ShaderCreateInfo,
                          stage: ShaderStage) {
    for (name, value) in &info.compilation_constants {
        generate_compilation_constant(g, name, value); }
    for (i, (name, ty, value)) in info.specialization_constants.iter().enumerate() {
        generate_specialization_constant(g, name, ty, *value, i as u32); }
    if stage == ShaderStage::Compute {
        for var in &info.shared_variables { generate_shared_variable(g, var); } }
    generate_uniforms(g, info, stage);
    for res in &info.resources { generate_resource(g, res, stage); }
    if info.builtins & builtin_bits::USE_SAMPLER_ARG_BUFFER != 0 {
        generate_sampler_argument_buffer(g, info.sampler_count, stage); }
}
pub fn generate_vertex_attributes(g: &mut GeneratedStreams, info: &ShaderCreateInfo) {
    let mut body = format!("struct {} {{\n", get_stage_class_name(ShaderStage::Vertex));
    for (i, attr) in info.vertex_inputs.iter().enumerate() {
        let _ = writeln!(body, "  {} {} [[attribute({i})]];",
            attr.type_name, attr.name);
    }
    body.push_str("};\n");
    g.declarations.push_str(&body);
}
fn generate_inout(out: &mut String, decls: &[InOutDecl], with_location: bool) {
    for (i, d) in decls.iter().enumerate() {
        let loc = if with_location { format!(" [[user(locn{i})]]") } else { String::new() };
        let interp = interpolation_to_string(d.interpolation);
        let _ = writeln!(out, "  {} {}{}{};", d.type_name, d.name,
            if interp.is_empty() { String::new() } else { format!(" {interp}") }, loc);
    }
}
pub fn generate_vertex_out(g: &mut GeneratedStreams, info: &ShaderCreateInfo) {
    let mut body = format!("struct {} {{\n  float4 position [[position]];\n",
        get_stage_out_class_name(ShaderStage::Vertex));
    generate_inout(&mut body, &info.vertex_outputs, true);
    if info.builtins & builtin_bits::LAYER != 0 {
        body.push_str("  uint layer [[render_target_array_index]];\n"); }
    if info.builtins & builtin_bits::VIEWPORT_INDEX != 0 {
        body.push_str("  uint viewport [[viewport_array_index]];\n"); }
    body.push_str("};\n");
    g.declarations.push_str(&body);
}
pub fn generate_fragment_out(g: &mut GeneratedStreams, info: &ShaderCreateInfo) {
    let mut body = format!("struct {} {{\n",
        get_stage_out_class_name(ShaderStage::Fragment));
    for (i, d) in info.fragment_outputs.iter().enumerate() {
        let _ = writeln!(body, "  {} {} [[color({i})]];", d.type_name, d.name);
    }
    body.push_str("};\n");
    g.declarations.push_str(&body);
}
pub fn generate_vertex_interface(g: &mut GeneratedStreams, info: &ShaderCreateInfo) {
    generate_vertex_attributes(g, info); generate_vertex_out(g, info); }
pub fn generate_fragment_interface(g: &mut GeneratedStreams, info: &ShaderCreateInfo) {
    // Fragment inputs mirror vertex outputs.
    let mut body = format!("struct {} {{\n  float4 position [[position]];\n",
        get_stage_in_class_name(ShaderStage::Fragment));
    generate_inout(&mut body, &info.vertex_outputs, true);
    body.push_str("};\n");
    g.declarations.push_str(&body);
    generate_fragment_out(g, info);
}
pub fn generate_stage_interfaces(g: &mut GeneratedStreams, info: &ShaderCreateInfo,
                                 stage: ShaderStage) {
    match stage {
        ShaderStage::Vertex => generate_vertex_interface(g, info),
        ShaderStage::Fragment => generate_fragment_interface(g, info),
        ShaderStage::Compute => {}
    }
}
pub fn generate_builtins(g: &mut GeneratedStreams, info: &ShaderCreateInfo,
                         stage: ShaderStage) {
    if stage == ShaderStage::Vertex
        && info.builtins & builtin_bits::VERTEX_ID != 0 {
        g.arguments.push("uint vertex_id [[vertex_id]]");
    }
    if stage == ShaderStage::Vertex
        && info.builtins & builtin_bits::INSTANCE_ID != 0 {
        g.arguments.push("uint instance_id [[instance_id]]");
    }
    if stage == ShaderStage::Compute {
        g.arguments.push("uint3 thread_position [[thread_position_in_grid]]");
    }
}
/// Entry-point wrapper: (declarations+signature, binding mirror summary).
pub fn generate_entry_point(info: &ShaderCreateInfo, stage: ShaderStage,
                            entry_point_name: &str) -> (String, Vec<BindingDescriptor>) {
    let mut g = GeneratedStreams::new();
    generate_stage_interfaces(&mut g, info, stage);
    generate_resources(&mut g, info, stage);
    generate_builtins(&mut g, info, stage);
    let return_type = match stage {
        ShaderStage::Vertex => get_stage_out_class_name(stage),
        ShaderStage::Fragment => get_stage_out_class_name(stage),
        ShaderStage::Compute => "void",
    };
    let stage_in = match stage {
        ShaderStage::Vertex => format!("{} {} [[stage_in]]",
            get_stage_in_class_name(stage), get_stage_in_instance_name(stage)),
        ShaderStage::Fragment => format!("{} {} [[stage_in]]",
            get_stage_in_class_name(stage), get_stage_in_instance_name(stage)),
        ShaderStage::Compute => String::new(),
    };
    let mut args = ArgumentStream::new();
    if !stage_in.is_empty() { args.push(&stage_in); }
    if !g.arguments.is_empty() { args.push(&g.arguments.text.clone()); }
    let source = format!("{}// generated entry point (own-word descriptors)\n{} {} {}({}) {{\n}}\n",
        g.declarations, get_stage_type(stage), return_type, entry_point_name, args.text);
    (source, g.bindings)
}
pub fn available_buffer_slots(info: &ShaderCreateInfo) -> u32 {
    let used = info.resources.iter().filter(|r| matches!(r.kind,
        ResourceKind::UniformBuffer | ResourceKind::StorageBuffer
        | ResourceKind::AccelerationStructure)).count() as u32
        + (!info.push_constants.is_empty()) as u32;
    crate_max_buffer_bindings().saturating_sub(used)
}
#[derive(Clone, Debug, Default)]
pub struct PatchedShaderCreateInfo { pub info: ShaderCreateInfo,
    pub atomic_workaround_slot: Option<u32> }
/// Texture atomics need a workaround storage buffer; returns its slot
/// mask bit, or 0 when not required.
pub fn patch_create_info_atomic_workaround(patched: &mut PatchedShaderCreateInfo,
                                           original: &ShaderCreateInfo) -> u16 {
    patched.info = original.clone();
    if !original.uses_texture_atomic
        && original.builtins & builtin_bits::TEXTURE_ATOMIC == 0 {
        patched.atomic_workaround_slot = None; return 0;
    }
    let slot = available_buffer_slots(original).saturating_sub(1);
    let mut res = ResourceDecl::new("atomic_workaround_buffer",
        ResourceKind::StorageBuffer, slot);
    res.type_name = "uint".into(); res.writable = true;
    patched.info.resources.push(res);
    patched.atomic_workaround_slot = Some(slot);
    1u16 << (slot.min(15))
}

#[cfg(test)]
mod tests { use super::*;
    fn info() -> ShaderCreateInfo {
        let mut info = ShaderCreateInfo { name: "main".into(), ..Default::default() };
        info.push_constants.push(UniformDecl { name: "scale".into(),
            type_name: "float".into(), array_size: 1 });
        let mut ubo = ResourceDecl::new("ubo", ResourceKind::UniformBuffer, 0);
        ubo.type_name = "Uniforms".into(); info.resources.push(ubo);
        let mut tex = ResourceDecl::new("tex", ResourceKind::Texture, 0);
        tex.image_type = Some(ImageType::Float2d); info.resources.push(tex);
        info.vertex_inputs.push(InOutDecl { name: "pos".into(),
            type_name: "float3".into(), interpolation: Interpolation::Smooth });
        info.vertex_outputs.push(InOutDecl { name: "uv".into(),
            type_name: "float2".into(), interpolation: Interpolation::Flat });
        info.fragment_outputs.push(InOutDecl { name: "color".into(),
            type_name: "float4".into(), interpolation: Interpolation::Smooth });
        info
    }
    #[test] fn entry_point_and_bindings() {
        let (src, bindings) = generate_entry_point(&info(), ShaderStage::Vertex, "main_vert");
        assert!(src.contains("vertex VertexOut main_vert"));
        assert!(src.contains("[[attribute(0)]]"));
        assert!(src.contains("[[buffer(30)]]")); // push constants last slot
        assert_eq!(bindings.len(), 3);
        assert_eq!(available_buffer_slots(&info()), 29);
        let (frag, _) = generate_entry_point(&info(), ShaderStage::Fragment, "main_frag");
        assert!(frag.contains("[[color(0)]]"));
    }
    #[test] fn atomic_patch() {
        let mut patched = PatchedShaderCreateInfo::default();
        assert_eq!(patch_create_info_atomic_workaround(&mut patched, &info()), 0);
        let mut atomic = info(); atomic.uses_texture_atomic = true;
        let mask = patch_create_info_atomic_workaround(&mut patched, &atomic);
        assert_ne!(mask, 0); assert!(patched.atomic_workaround_slot.is_some());
        assert!(is_builtin_type("float3") && !is_builtin_type("MyStruct"));
        assert_eq!(spec_value_to_string(SpecValue::Uint(3)), "3u");
    }
}
