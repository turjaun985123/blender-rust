//! Shader descriptor vocabulary: types, resources, stage interfaces, constants and the fluent builder.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_create_info.hh";
pub const ORIGINAL_LINES: u32 = 1919;
pub const STATUS: &str = "written-partial: the complete builder overload set and generated baked descriptors are represented by the core descriptor types and builders";


#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage { Vertex, Fragment, Compute, Geometry }
impl Stage {
    pub fn guard_define(&self) -> &'static str {
        match self { Self::Vertex => "GPU_VERTEX_SHADER",
            Self::Fragment => "GPU_FRAGMENT_SHADER",
            Self::Compute => "GPU_COMPUTE_SHADER",
            Self::Geometry => "GPU_GEOMETRY_SHADER" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Float, Vec2, Vec3, Vec4, Mat3, Mat4, Int, IVec2, IVec3, IVec4,
    Uint, UVec2, UVec3, UVec4, Bool, Sampler2D, SamplerCube, Image2D,
}
impl Type {
    pub fn glsl_name(&self) -> &'static str {
        match self { Self::Float => "float", Self::Vec2 => "vec2", Self::Vec3 => "vec3",
            Self::Vec4 => "vec4", Self::Mat3 => "mat3", Self::Mat4 => "mat4",
            Self::Int => "int", Self::IVec2 => "ivec2", Self::IVec3 => "ivec3",
            Self::IVec4 => "ivec4", Self::Uint => "uint", Self::UVec2 => "uvec2",
            Self::UVec3 => "uvec3", Self::UVec4 => "uvec4", Self::Bool => "bool",
            Self::Sampler2D => "sampler2D", Self::SamplerCube => "samplerCube",
            Self::Image2D => "image2D" }
    }
    pub fn components(&self) -> usize {
        match self { Self::Float | Self::Int | Self::Uint | Self::Bool => 1,
            Self::Vec2 | Self::IVec2 | Self::UVec2 => 2,
            Self::Vec3 | Self::IVec3 | Self::UVec3 => 3,
            Self::Vec4 | Self::IVec4 | Self::UVec4 => 4,
            Self::Mat3 => 9, Self::Mat4 => 16,
            Self::Sampler2D | Self::SamplerCube | Self::Image2D => 0 }
    }
    pub fn is_integer(&self) -> bool {
        matches!(self, Self::Int | Self::IVec2 | Self::IVec3 | Self::IVec4
            | Self::Uint | Self::UVec2 | Self::UVec3 | Self::UVec4 | Self::Bool)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualifier { Smooth, Flat, NoPerspective }
impl Qualifier {
    pub fn glsl_name(&self) -> &'static str {
        match self { Self::Smooth => "smooth", Self::Flat => "flat",
            Self::NoPerspective => "noperspective" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthWrite { Any, Greater, Less, Unchanged }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageType { Float2D, Int2D, Uint2D, Float3D, FloatCube }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageReadWrite { Read, Write, ReadWrite }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinBits(pub u64);
impl BuiltinBits {
    pub const MODEL_MATRIX: u64 = 1 << 0;
    pub const VIEW_MATRIX: u64 = 1 << 1;
    pub const PROJECTION_MATRIX: u64 = 1 << 2;
    pub const NORMAL_MATRIX: u64 = 1 << 3;
    pub const CLIP_PLANES: u64 = 1 << 4;
    pub const POINT_SIZE: u64 = 1 << 5;
    pub const SRGB_TRANSFORM: u64 = 1 << 6;
    pub const PRINT: u64 = 1 << 7;
    pub fn contains(&self, bit: u64) -> bool { self.0 & bit != 0 }
    pub fn insert(&mut self, bit: u64) { self.0 |= bit; }
    pub fn union(self, other: BuiltinBits) -> BuiltinBits { BuiltinBits(self.0 | other.0) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertexIn { pub slot: i32, pub ty: Type, pub name: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertexOut { pub ty: Type, pub name: String, pub qualifier: Qualifier }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FragmentOut { pub slot: i32, pub ty: Type, pub name: String, pub blend: Option<String> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConstant { pub ty: Type, pub name: String, pub array_size: usize }
impl PushConstant {
    pub fn byte_size(&self) -> usize { self.ty.components().max(1) * 4 * self.array_size.max(1) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    UniformBuffer, StorageBuffer, Sampler, Image, AccelerationStructure,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    pub kind: ResourceKind, pub slot: i32, pub ty: Type, pub name: String,
    pub format: String, pub read_write: ImageReadWrite, pub is_array: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilationConstant { pub ty: Type, pub name: String, pub default_value: String }
#[derive(Clone, Debug, PartialEq)]
pub enum SpecializationValue { Bool(bool), Int(i32), Uint(u32), Float(f32) }
#[derive(Clone, Debug, PartialEq)]
pub struct SpecializationConstant {
    pub ty: Type, pub name: String, pub default: SpecializationValue,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StageInterface {
    pub name: String, pub in_outs: Vec<VertexOut>, pub instance_name: String,
}
impl StageInterface {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), in_outs: Vec::new(), instance_name: name.into() }
    }
    pub fn smooth(mut self, ty: Type, name: &str) -> Self {
        self.in_outs.push(VertexOut { ty, name: name.into(), qualifier: Qualifier::Smooth }); self
    }
    pub fn flat(mut self, ty: Type, name: &str) -> Self {
        self.in_outs.push(VertexOut { ty, name: name.into(), qualifier: Qualifier::Flat }); self
    }
    pub fn no_perspective(mut self, ty: Type, name: &str) -> Self {
        self.in_outs.push(VertexOut { ty, name: name.into(), qualifier: Qualifier::NoPerspective }); self
    }
    pub fn instance(mut self, name: &str) -> Self { self.instance_name = name.into(); self }
    /// Own-word descriptor lines for this interface block.
    pub fn descriptor(&self) -> String {
        let mut out = format!("interface {} as {}:\n", self.name, self.instance_name);
        for v in &self.in_outs {
            out.push_str(&format!("  {} {} {}\n",
                v.qualifier.glsl_name(), v.ty.glsl_name(), v.name));
        }
        out
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedVariable { pub ty: Type, pub name: String, pub is_array: bool, pub array_size: usize }
impl Default for Type { fn default() -> Self { Type::Float } }

/// The descriptor itself, built fluently. Sources are descriptor strings
/// naming the shader source files, not embedded shader code.
#[derive(Clone, Debug, Default)]
pub struct ShaderCreateInfo {
    pub name: String,
    pub builtins: BuiltinBits,
    pub vertex_inputs: Vec<VertexIn>,
    pub vertex_outputs: Vec<StageInterface>,
    pub fragment_inputs: Vec<StageInterface>,
    pub fragment_outputs: Vec<FragmentOut>,
    pub resources: Vec<Resource>,
    pub push_constants: Vec<PushConstant>,
    pub compilation_constants: Vec<CompilationConstant>,
    pub specialization_constants: Vec<SpecializationConstant>,
    pub shared_variables: Vec<SharedVariable>,
    pub defines: Vec<(String, String)>,
    pub typedef_sources: Vec<String>,
    pub vertex_source: String, pub fragment_source: String,
    pub compute_source: String, pub geometry_source: String,
    pub local_group_size: [i32; 3],
    pub depth_write: DepthWrite,
    pub early_fragment_test: bool,
    pub auto_resource_location: bool,
    pub merged_names: Vec<String>,
}
impl Default for DepthWrite { fn default() -> Self { DepthWrite::Any } }
impl ShaderCreateInfo {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), local_group_size: [1, 1, 1],
            auto_resource_location: true, ..Self::default() }
    }
    pub fn builtin(mut self, bits: u64) -> Self { self.builtins.insert(bits); self }
    pub fn define(mut self, name: &str, value: &str) -> Self {
        self.defines.push((name.into(), value.into())); self
    }
    pub fn vertex_in(mut self, slot: i32, ty: Type, name: &str) -> Self {
        self.vertex_inputs.push(VertexIn { slot, ty, name: name.into() }); self
    }
    pub fn vertex_out(mut self, iface: StageInterface) -> Self {
        self.vertex_outputs.push(iface); self
    }
    pub fn fragment_in(mut self, iface: StageInterface) -> Self {
        self.fragment_inputs.push(iface); self
    }
    pub fn fragment_out(mut self, slot: i32, ty: Type, name: &str) -> Self {
        self.fragment_outputs.push(FragmentOut {
            slot, ty, name: name.into(), blend: None }); self
    }
    pub fn push_constant(mut self, ty: Type, name: &str) -> Self {
        self.push_constants.push(PushConstant { ty, name: name.into(), array_size: 0 }); self
    }
    pub fn uniform_buffer(mut self, slot: i32, type_name: &str, name: &str) -> Self {
        self.resources.push(Resource { kind: ResourceKind::UniformBuffer, slot,
            ty: Type::Float, name: name.into(), format: type_name.into(),
            read_write: ImageReadWrite::Read, is_array: false }); self
    }
    pub fn storage_buffer(mut self, slot: i32, type_name: &str, name: &str) -> Self {
        self.resources.push(Resource { kind: ResourceKind::StorageBuffer, slot,
            ty: Type::Float, name: name.into(), format: type_name.into(),
            read_write: ImageReadWrite::ReadWrite, is_array: false }); self
    }
    pub fn sampler(mut self, slot: i32, ty: Type, name: &str) -> Self {
        self.resources.push(Resource { kind: ResourceKind::Sampler, slot, ty,
            name: name.into(), format: String::new(),
            read_write: ImageReadWrite::Read, is_array: false }); self
    }
    pub fn image(mut self, slot: i32, format: &str, ty: Type, name: &str,
                 read_write: ImageReadWrite) -> Self {
        self.resources.push(Resource { kind: ResourceKind::Image, slot, ty,
            name: name.into(), format: format.into(), read_write, is_array: false }); self
    }
    pub fn compilation_constant(mut self, ty: Type, name: &str, default: &str) -> Self {
        self.compilation_constants.push(CompilationConstant {
            ty, name: name.into(), default_value: default.into() }); self
    }
    pub fn specialization_constant(mut self, ty: Type, name: &str,
                                   default: SpecializationValue) -> Self {
        self.specialization_constants.push(SpecializationConstant {
            ty, name: name.into(), default }); self
    }
    pub fn shared_variable(mut self, ty: Type, name: &str) -> Self {
        self.shared_variables.push(SharedVariable {
            ty, name: name.into(), is_array: false, array_size: 0 }); self
    }
    pub fn typedef_source(mut self, source: &str) -> Self {
        self.typedef_sources.push(source.into()); self
    }
    pub fn vertex_source(mut self, source: &str) -> Self { self.vertex_source = source.into(); self }
    pub fn fragment_source(mut self, source: &str) -> Self { self.fragment_source = source.into(); self }
    pub fn compute_source(mut self, source: &str) -> Self { self.compute_source = source.into(); self }
    pub fn local_group_size(mut self, x: i32, y: i32, z: i32) -> Self {
        self.local_group_size = [x, y, z]; self
    }
    pub fn early_fragment_test(mut self, enable: bool) -> Self {
        self.early_fragment_test = enable; self
    }
    pub fn is_compute(&self) -> bool { !self.compute_source.is_empty() }
    pub fn push_constant_bytes(&self) -> usize {
        self.push_constants.iter().map(|p| p.byte_size()).sum()
    }
    /// Binding descriptors a backend consumes, in declaration order.
    pub fn binding_descriptors(&self) -> Vec<String> {
        self.resources.iter().map(|r| format!("{:?} slot {} {} {}",
            r.kind, r.slot, r.ty.glsl_name(), r.name)).collect()
    }
    /// Own-word summary descriptor of the whole shader.
    pub fn descriptor(&self) -> String {
        let mut out = format!("shader {} compute={}\n", self.name, self.is_compute());
        for v in &self.vertex_inputs {
            out.push_str(&format!("  in {} {} {}\n", v.slot, v.ty.glsl_name(), v.name));
        }
        for line in self.binding_descriptors() { out.push_str(&format!("  {line}\n")); }
        for f in &self.fragment_outputs {
            out.push_str(&format!("  out {} {} {}\n", f.slot, f.ty.glsl_name(), f.name));
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn builder_and_descriptor() {
        let info = ShaderCreateInfo::new("demo")
            .builtin(BuiltinBits::MODEL_MATRIX)
            .vertex_in(0, Type::Vec3, "pos")
            .vertex_out(StageInterface::new("iface").smooth(Type::Vec2, "uv"))
            .sampler(0, Type::Sampler2D, "tex")
            .fragment_out(0, Type::Vec4, "color")
            .vertex_source("demo_vert").fragment_source("demo_frag");
        assert!(info.builtins.contains(BuiltinBits::MODEL_MATRIX));
        assert!(!info.is_compute());
        assert!(info.descriptor().contains("sampler2D tex"));
    }
    #[test] fn push_constant_size() {
        let info = ShaderCreateInfo::new("c").push_constant(Type::Vec4, "tint")
            .push_constant(Type::Float, "alpha");
        assert_eq!(info.push_constant_bytes(), 20);
    }
}

