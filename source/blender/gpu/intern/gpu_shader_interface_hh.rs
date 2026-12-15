//! Reflected shader interface: grouped inputs, name storage, builtin uniform tables and lookups.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_interface.hh";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written-partial: backend subclasses that fill the interface from native reflection are represented by the shared input model";


pub const POINT_SIZE_BIT: u64 = 1 << 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind { Attribute, UniformBuffer, Uniform, StorageBuffer, AccelerationStructure, Constant }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderInput {
    pub kind: InputKind,
    pub name_offset: u32, pub name_hash: u32,
    pub binding: i32, pub location: i32,
    pub image_format: String,
}
pub fn hash_string(text: &str) -> u32 {
    let mut hash: u32 = 5381;
    for b in text.bytes() { hash = hash.wrapping_mul(33).wrapping_add(b as u32); }
    hash
}
/// Strip a trailing array subscript so `name[3]` registers as `name`.
pub fn strip_array_suffix(name: &str) -> &str {
    if name.ends_with(']') {
        if let Some(open) = name.rfind('[') { return &name[..open]; }
    }
    name
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniformBuiltin {
    ModelMatrix, ViewMatrix, ProjectionMatrix, ModelViewMatrix,
    ModelViewProjectionMatrix, NormalMatrix, ClipPlanes, Color,
    SrgbTransform, ViewportSize, PointSize,
}
pub fn builtin_uniform_name(builtin: UniformBuiltin) -> &'static str {
    match builtin {
        UniformBuiltin::ModelMatrix => "ModelMatrix",
        UniformBuiltin::ViewMatrix => "ViewMatrix",
        UniformBuiltin::ProjectionMatrix => "ProjectionMatrix",
        UniformBuiltin::ModelViewMatrix => "ModelViewMatrix",
        UniformBuiltin::ModelViewProjectionMatrix => "ModelViewProjectionMatrix",
        UniformBuiltin::NormalMatrix => "NormalMatrix",
        UniformBuiltin::ClipPlanes => "clipPlanes",
        UniformBuiltin::Color => "color",
        UniformBuiltin::SrgbTransform => "srgbTransform",
        UniformBuiltin::ViewportSize => "viewportSize",
        UniformBuiltin::PointSize => "pointSize",
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniformBlockBuiltin { ModelBlock, ViewBlock, ClipBlock, GlobalsBlock }
pub fn builtin_uniform_block_name(builtin: UniformBlockBuiltin) -> &'static str {
    match builtin {
        UniformBlockBuiltin::ModelBlock => "model_block",
        UniformBlockBuiltin::ViewBlock => "view_block",
        UniformBlockBuiltin::ClipBlock => "clip_block",
        UniformBlockBuiltin::GlobalsBlock => "globals_block",
    }
}

/// Inputs are stored grouped: attributes, uniform buffers, uniforms,
/// storage buffers, acceleration structures, constants. Names live in one
/// shared buffer addressed by offset, as in the original layout.
#[derive(Debug, Default)]
pub struct ShaderInterface {
    inputs: Vec<ShaderInput>,
    name_buffer: String,
    pub attr_len: usize, pub ubo_len: usize, pub uniform_len: usize,
    pub ssbo_len: usize, pub tlas_len: usize, pub constant_len: usize,
    pub shader_builtins: u64,
    builtin_uniform_locations: Vec<i32>,
    builtin_block_bindings: Vec<i32>,
}
impl ShaderInterface {
    pub fn new() -> Self { Self::default() }
    fn set_input_name(&mut self, name: &str) -> (u32, u32) {
        let clean = strip_array_suffix(name);
        let offset = self.name_buffer.len() as u32;
        self.name_buffer.push_str(clean);
        self.name_buffer.push('\0');
        (offset, hash_string(clean))
    }
    pub fn add_input(&mut self, kind: InputKind, name: &str, binding: i32, location: i32) {
        let (name_offset, name_hash) = self.set_input_name(name);
        self.inputs.push(ShaderInput { kind, name_offset, name_hash,
            binding, location, image_format: String::new() });
        match kind {
            InputKind::Attribute => self.attr_len += 1,
            InputKind::UniformBuffer => self.ubo_len += 1,
            InputKind::Uniform => self.uniform_len += 1,
            InputKind::StorageBuffer => self.ssbo_len += 1,
            InputKind::AccelerationStructure => self.tlas_len += 1,
            InputKind::Constant => self.constant_len += 1,
        }
    }
    pub fn input_name(&self, input: &ShaderInput) -> &str {
        let start = input.name_offset as usize;
        let rest = &self.name_buffer[start.min(self.name_buffer.len())..];
        rest.split('\0').next().unwrap_or("")
    }
    fn group(&self, kind: InputKind) -> Vec<&ShaderInput> {
        self.inputs.iter().filter(|i| i.kind == kind).collect()
    }
    fn lookup_name(&self, kind: InputKind, name: &str) -> Option<&ShaderInput> {
        let hash = hash_string(strip_array_suffix(name));
        self.group(kind).into_iter()
            .find(|i| i.name_hash == hash && self.input_name(i) == strip_array_suffix(name))
    }
    fn lookup_binding(&self, kind: InputKind, binding: i32) -> Option<&ShaderInput> {
        self.group(kind).into_iter().find(|i| i.binding == binding)
    }
    pub fn attr_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::Attribute, name)
    }
    pub fn attr_get_binding(&self, binding: i32) -> Option<&ShaderInput> {
        self.lookup_binding(InputKind::Attribute, binding)
    }
    pub fn ubo_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::UniformBuffer, name)
    }
    pub fn ubo_get_binding(&self, binding: i32) -> Option<&ShaderInput> {
        self.lookup_binding(InputKind::UniformBuffer, binding)
    }
    pub fn uniform_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::Uniform, name)
    }
    pub fn texture_get_binding(&self, binding: i32) -> Option<&ShaderInput> {
        self.lookup_binding(InputKind::Uniform, binding)
    }
    pub fn ssbo_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::StorageBuffer, name)
    }
    pub fn ssbo_get_binding(&self, binding: i32) -> Option<&ShaderInput> {
        self.lookup_binding(InputKind::StorageBuffer, binding)
    }
    pub fn tlas_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::AccelerationStructure, name)
    }
    pub fn constant_get_name(&self, name: &str) -> Option<&ShaderInput> {
        self.lookup_name(InputKind::Constant, name)
    }
    pub fn is_point_shader(&self) -> bool { self.shader_builtins & POINT_SIZE_BIT != 0 }
    pub fn set_builtin_uniform(&mut self, builtin: UniformBuiltin, location: i32) {
        let index = builtin as usize;
        if self.builtin_uniform_locations.len() <= index {
            self.builtin_uniform_locations.resize(index + 1, -1);
        }
        self.builtin_uniform_locations[index] = location;
    }
    pub fn uniform_builtin(&self, builtin: UniformBuiltin) -> i32 {
        self.builtin_uniform_locations.get(builtin as usize).copied().unwrap_or(-1)
    }
    pub fn set_builtin_block(&mut self, builtin: UniformBlockBuiltin, binding: i32) {
        let index = builtin as usize;
        if self.builtin_block_bindings.len() <= index {
            self.builtin_block_bindings.resize(index + 1, -1);
        }
        self.builtin_block_bindings[index] = binding;
    }
    pub fn ubo_builtin(&self, builtin: UniformBlockBuiltin) -> i32 {
        self.builtin_block_bindings.get(builtin as usize).copied().unwrap_or(-1)
    }
    /// Bitmask of bindings actually used by a group (binding < 32).
    pub fn valid_bindings(&self, kind: InputKind) -> u32 {
        self.group(kind).iter()
            .filter(|i| (0..32).contains(&i.binding))
            .fold(0u32, |mask, i| mask | (1u32 << i.binding))
    }
    pub fn sort_inputs(&mut self) {
        self.inputs.sort_by(|a, b| (a.kind as u8, a.binding)
            .cmp(&(b.kind as u8, b.binding)));
    }
    pub fn debug_print(&self) -> String {
        let mut out = format!("inputs={} attr={} ubo={} uniform={} ssbo={} tlas={} constant={}\n",
            self.inputs.len(), self.attr_len, self.ubo_len, self.uniform_len,
            self.ssbo_len, self.tlas_len, self.constant_len);
        for input in &self.inputs {
            out.push_str(&format!("  {:?} {} binding={} location={}\n",
                input.kind, self.input_name(input), input.binding, input.location));
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lookups_and_names() {
        let mut iface = ShaderInterface::new();
        iface.add_input(InputKind::Attribute, "pos", 0, 0);
        iface.add_input(InputKind::Uniform, "weights[4]", 1, 3);
        iface.add_input(InputKind::UniformBuffer, "block", 2, -1);
        assert_eq!(iface.attr_get_name("pos").unwrap().binding, 0);
        assert_eq!(iface.uniform_get_name("weights").unwrap().location, 3);
        assert_eq!(iface.ubo_get_binding(2).unwrap().binding, 2);
        assert!(iface.ssbo_get_name("none").is_none());
        assert_eq!(iface.valid_bindings(InputKind::Uniform), 0b10);
    }
    #[test] fn builtins() {
        let mut iface = ShaderInterface::new();
        iface.shader_builtins = POINT_SIZE_BIT;
        assert!(iface.is_point_shader());
        iface.set_builtin_uniform(UniformBuiltin::Color, 7);
        assert_eq!(iface.uniform_builtin(UniformBuiltin::Color), 7);
        assert_eq!(iface.uniform_builtin(UniformBuiltin::ModelMatrix), -1);
        assert_eq!(builtin_uniform_name(UniformBuiltin::ModelMatrix), "ModelMatrix");
    }
}

