//! Rust port of upstream Blender file `source/blender/gpu/GPU_shader.hh`.
//! Upstream commit: 7d892b4e. Shader descriptor, interface bindings, uniforms, async compilation state and static cache.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_shader.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 601;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GLSL/MSL compilation, async compiler threads and backend program objects omitted";

pub const MAX_ATTR: usize = 15;
pub const NUM_UNIFORMS: usize = 17;
pub const NUM_UNIFORM_BLOCKS: usize = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CompilationPriority { Low = 0, #[default] Medium = 1, High = 2 }
pub type AsyncCompilationHandle = i64;
pub type AsyncSpecializationHandle = i64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum UniformBuiltin {
    #[default]
    Model = 0, View, ModelView, Projection, ViewProjection, Mvp,
    ModelInv, ViewInv, ModelViewInv, ProjectionInv, ViewProjectionInv,
    Normal, ClipPlanes, Color, BaseInstance, SrgbTransform,
    SceneLinearXform,
}
impl UniformBuiltin {
    pub fn name(self) -> &'static str {
        match self {
            Self::Model => "ModelMatrix",
            Self::View => "ViewMatrix",
            Self::ModelView => "ModelViewMatrix",
            Self::Projection => "ProjectionMatrix",
            Self::ViewProjection => "ViewProjectionMatrix",
            Self::Mvp => "ModelViewProjectionMatrix",
            Self::ModelInv => "ModelMatrixInverse",
            Self::ViewInv => "ViewMatrixInverse",
            Self::ModelViewInv => "ModelViewMatrixInverse",
            Self::ProjectionInv => "ProjectionMatrixInverse",
            Self::ViewProjectionInv => "ViewProjectionMatrixInverse",
            Self::Normal => "NormalMatrix",
            Self::ClipPlanes => "clipPlanes",
            Self::Color => "color",
            Self::BaseInstance => "baseInstance",
            Self::SrgbTransform => "srgbTransform",
            Self::SceneLinearXform => "sceneLinearXform",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum UniformBlockBuiltin {
    #[default]
    View = 0, Model, Info, DrwView, DrwModel, DrwInfos, DrwClipping,
}

/// One interface entry (attribute, uniform, sampler or buffer binding).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceEntry {
    pub name: String,
    pub location: i32,
    pub ty: i32,
}

/// Shader create-info descriptor (own-word summary of the interface a
/// shader declares; source text is carried, not compiled).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShaderCreateInfo {
    pub name: String,
    pub vertex_source: String,
    pub fragment_source: String,
    pub compute_source: String,
    pub attributes: Vec<InterfaceEntry>,
    pub uniforms: Vec<InterfaceEntry>,
    pub samplers: Vec<InterfaceEntry>,
    pub ubos: Vec<InterfaceEntry>,
    pub ssbos: Vec<InterfaceEntry>,
    pub tlas_bindings: Vec<InterfaceEntry>,
    pub constants: Vec<InterfaceEntry>,
    pub is_point_shader: bool,
}
impl ShaderCreateInfo {
    pub fn check_error(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("shader create-info has no name".to_string());
        }
        if self.vertex_source.is_empty() && self.compute_source.is_empty() {
            return Err("shader has neither vertex nor compute source".to_string());
        }
        if self.attributes.len() > MAX_ATTR {
            return Err(format!("too many attributes: {}", self.attributes.len()));
        }
        Ok(())
    }
    fn find<'a>(entries: &'a [InterfaceEntry], name: &str) -> Option<&'a InterfaceEntry> {
        entries.iter().find(|e| e.name == name)
    }
    pub fn ubo_binding(&self, name: &str) -> i32 {
        Self::find(&self.ubos, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn ssbo_binding(&self, name: &str) -> i32 {
        Self::find(&self.ssbos, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn sampler_binding(&self, name: &str) -> i32 {
        Self::find(&self.samplers, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn tlas_binding(&self, name: &str) -> i32 {
        Self::find(&self.tlas_bindings, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn uniform_location(&self, name: &str) -> i32 {
        Self::find(&self.uniforms, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn constant_location(&self, name: &str) -> i32 {
        Self::find(&self.constants, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn attribute_location(&self, name: &str) -> i32 {
        Self::find(&self.attributes, name).map(|e| e.location).unwrap_or(-1)
    }
    pub fn builtin_uniform_location(&self, builtin: UniformBuiltin) -> i32 {
        self.uniform_location(builtin.name())
    }
    pub fn uniform_block_location(&self, name: &str) -> i32 { self.ubo_binding(name) }
}

/// Preprocess stand-in: expands `#include "..."` lines from a supplied
/// table, one level deep, leaving unknown includes untouched.
pub fn preprocess_source(original: &str,
                         includes: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    for line in original.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("#include") {
            let name = rest.trim().trim_matches('"');
            if let Some(text) = includes(name) {
                out.push_str(&text);
                out.push('\n');
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue {
    Floats(Vec<f32>),
    Ints(Vec<i32>),
    Mat4([[f32; 4]; 4]),
    Mat3([[f32; 3]; 3]),
}
#[derive(Clone, Debug, PartialEq)]
pub enum ShaderAction {
    CreateFromInfo { name: String, python: bool },
    AsyncCompilation { handle: AsyncCompilationHandle, priority: CompilationPriority },
    AsyncFinalize { handle: AsyncCompilationHandle },
    AsyncCancel { handle: AsyncCompilationHandle },
    CompilerWaitForAll,
    CompilerPause,
    CompilerResume,
    CompilerResetPipelineTracking,
    Free,
    Bind,
    Unbind,
    Uniform { location: i32, value: UniformValue },
    AsyncSpecialization { handle: AsyncSpecializationHandle },
    WarmCache { limit: i32 },
    SetParent { parent: u32 },
    CompileStatic,
    CacheDirClearOld,
}

/// One shader object mirror.
#[derive(Clone, Debug)]
pub struct Shader {
    pub id: u32,
    pub info: ShaderCreateInfo,
    pub bound: bool,
    pub parent: Option<u32>,
    pub default_constants: Vec<u32>,
    pub actions: Vec<ShaderAction>,
}
impl Shader {
    pub fn create_from_info(id: u32, info: ShaderCreateInfo, python: bool)
        -> Result<Self, String> {
        info.check_error()?;
        let name = info.name.clone();
        Ok(Self {
            id, info, bound: false, parent: None, default_constants: Vec::new(),
            actions: vec![ShaderAction::CreateFromInfo { name, python }],
        })
    }
    pub fn name_get(&self) -> &str { &self.info.name }
    pub fn is_point_shader(&self) -> bool { self.info.is_point_shader }
    pub fn bind(&mut self, constants: Option<&[u32]>) {
        self.bound = true;
        if let Some(values) = constants {
            self.default_constants = values.to_vec();
        }
        self.actions.push(ShaderAction::Bind);
    }
    pub fn unbind(&mut self) {
        self.bound = false;
        self.actions.push(ShaderAction::Unbind);
    }
    pub fn free(&mut self) {
        self.bound = false;
        self.actions.push(ShaderAction::Free);
    }
    pub fn set_parent(&mut self, parent: u32) {
        self.parent = Some(parent);
        self.actions.push(ShaderAction::SetParent { parent });
    }
    pub fn warm_cache(&mut self, limit: i32) {
        self.actions.push(ShaderAction::WarmCache { limit });
    }
    fn set_uniform(&mut self, name: &str, value: UniformValue) {
        let location = self.info.uniform_location(name);
        self.actions.push(ShaderAction::Uniform { location, value });
    }
    pub fn uniform_float_ex(&mut self, location: i32, _length: i32,
                            _array_size: i32, value: &[f32]) {
        self.actions.push(ShaderAction::Uniform {
            location, value: UniformValue::Floats(value.to_vec()) });
    }
    pub fn uniform_int_ex(&mut self, location: i32, _length: i32,
                          _array_size: i32, value: &[i32]) {
        self.actions.push(ShaderAction::Uniform {
            location, value: UniformValue::Ints(value.to_vec()) });
    }
    pub fn uniform_1i(&mut self, name: &str, v: i32) {
        self.set_uniform(name, UniformValue::Ints(vec![v]));
    }
    pub fn uniform_1b(&mut self, name: &str, v: bool) {
        self.set_uniform(name, UniformValue::Ints(vec![i32::from(v)]));
    }
    pub fn uniform_1f(&mut self, name: &str, v: f32) {
        self.set_uniform(name, UniformValue::Floats(vec![v]));
    }
    pub fn uniform_2f(&mut self, name: &str, x: f32, y: f32) {
        self.set_uniform(name, UniformValue::Floats(vec![x, y]));
    }
    pub fn uniform_3f(&mut self, name: &str, x: f32, y: f32, z: f32) {
        self.set_uniform(name, UniformValue::Floats(vec![x, y, z]));
    }
    pub fn uniform_4f(&mut self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        self.set_uniform(name, UniformValue::Floats(vec![x, y, z, w]));
    }
    pub fn uniform_2fv(&mut self, name: &str, data: [f32; 2]) {
        self.set_uniform(name, UniformValue::Floats(data.to_vec()));
    }
    pub fn uniform_3fv(&mut self, name: &str, data: [f32; 3]) {
        self.set_uniform(name, UniformValue::Floats(data.to_vec()));
    }
    pub fn uniform_4fv(&mut self, name: &str, data: [f32; 4]) {
        self.set_uniform(name, UniformValue::Floats(data.to_vec()));
    }
    pub fn uniform_2iv(&mut self, name: &str, data: [i32; 2]) {
        self.set_uniform(name, UniformValue::Ints(data.to_vec()));
    }
    pub fn uniform_3iv(&mut self, name: &str, data: [i32; 3]) {
        self.set_uniform(name, UniformValue::Ints(data.to_vec()));
    }
    pub fn uniform_mat4(&mut self, name: &str, data: [[f32; 4]; 4]) {
        self.set_uniform(name, UniformValue::Mat4(data));
    }
    pub fn uniform_mat3(&mut self, name: &str, data: [[f32; 3]; 3]) {
        self.set_uniform(name, UniformValue::Mat3(data));
    }
    pub fn uniform_mat3_as_mat4(&mut self, name: &str, data: [[f32; 3]; 3]) {
        let mut m = [[0.0; 4]; 4];
        for col in 0..3 {
            for row in 0..3 { m[col][row] = data[col][row]; }
        }
        m[3][3] = 1.0;
        self.set_uniform(name, UniformValue::Mat4(m));
    }
    pub fn uniform_1f_array(&mut self, name: &str, values: &[f32]) {
        self.set_uniform(name, UniformValue::Floats(values.to_vec()));
    }
    pub fn uniform_2fv_array(&mut self, name: &str, values: &[[f32; 2]]) {
        self.set_uniform(name, UniformValue::Floats(
            values.iter().flatten().copied().collect()));
    }
    pub fn uniform_4fv_array(&mut self, name: &str, values: &[[f32; 4]]) {
        self.set_uniform(name, UniformValue::Floats(
            values.iter().flatten().copied().collect()));
    }
    pub fn attribute_len(&self) -> u32 { self.info.attributes.len() as u32 }
    pub fn ssbo_input_len(&self) -> u32 { self.info.ssbos.len() as u32 }
    pub fn attribute_info(&self, location: i32) -> Option<(&str, i32)> {
        self.info.attributes.iter().find(|e| e.location == location)
            .map(|e| (e.name.as_str(), e.ty))
    }
    pub fn ssbo_input_info(&self, location: i32) -> Option<&str> {
        self.info.ssbos.iter().find(|e| e.location == location)
            .map(|e| e.name.as_str())
    }
    pub fn default_constant_state(&self) -> &[u32] { &self.default_constants }
    pub fn free_safe(slot: &mut Option<Shader>) {
        if let Some(mut shader) = slot.take() { shader.free(); }
    }
}

/// Async compilation queue mirror: handles complete when pumped.
#[derive(Clone, Debug, Default)]
pub struct ShaderCompiler {
    pub pending: Vec<(AsyncCompilationHandle, ShaderCreateInfo, CompilationPriority)>,
    pub ready: Vec<(AsyncCompilationHandle, ShaderCreateInfo)>,
    pub specializations: Vec<(AsyncSpecializationHandle, u32, Vec<u32>)>,
    pub paused: bool,
    next_handle: i64,
    next_shader_id: u32,
    pub actions: Vec<ShaderAction>,
}
impl ShaderCompiler {
    pub fn new() -> Self {
        Self { next_handle: 1, next_shader_id: 1, ..Self::default() }
    }
    pub fn async_compilation(&mut self, info: ShaderCreateInfo,
                             priority: CompilationPriority)
        -> AsyncCompilationHandle {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.pending.push((handle, info, priority));
        self.actions.push(ShaderAction::AsyncCompilation { handle, priority });
        handle
    }
    /// Complete the highest-priority pending job (mirror pump).
    pub fn pump_one(&mut self) -> bool {
        if self.paused || self.pending.is_empty() { return false; }
        let idx = self.pending.iter().enumerate()
            .max_by_key(|(_, (_, _, p))| *p).map(|(i, _)| i).unwrap();
        let (handle, info, _) = self.pending.remove(idx);
        self.ready.push((handle, info));
        true
    }
    pub fn async_is_ready(&self, handle: AsyncCompilationHandle) -> bool {
        self.ready.iter().any(|(h, _)| *h == handle)
    }
    pub fn async_finalize(&mut self, handle: &mut AsyncCompilationHandle)
        -> Option<Shader> {
        let pos = self.ready.iter().position(|(h, _)| *h == *handle)?;
        let (_, info) = self.ready.remove(pos);
        self.actions.push(ShaderAction::AsyncFinalize { handle: *handle });
        *handle = 0;
        let id = self.next_shader_id;
        self.next_shader_id += 1;
        Shader::create_from_info(id, info, false).ok()
    }
    pub fn async_cancel(&mut self, handle: &mut AsyncCompilationHandle) {
        self.pending.retain(|(h, _, _)| *h != *handle);
        self.ready.retain(|(h, _)| *h != *handle);
        self.actions.push(ShaderAction::AsyncCancel { handle: *handle });
        *handle = 0;
    }
    pub fn has_pending_work(&self) -> bool { !self.pending.is_empty() }
    pub fn wait_for_all(&mut self) {
        let was_paused = self.paused;
        self.paused = false;
        while self.pump_one() {}
        self.paused = was_paused;
        self.actions.push(ShaderAction::CompilerWaitForAll);
    }
    pub fn pause(&mut self) {
        self.paused = true;
        self.actions.push(ShaderAction::CompilerPause);
    }
    pub fn resume(&mut self) {
        self.paused = false;
        self.actions.push(ShaderAction::CompilerResume);
    }
    pub fn reset_frame_pipeline_tracking(&mut self) {
        self.actions.push(ShaderAction::CompilerResetPipelineTracking);
    }
    pub fn async_specialization(&mut self, shader_id: u32, constants: Vec<u32>,
                                _priority: CompilationPriority)
        -> AsyncSpecializationHandle {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.specializations.push((handle, shader_id, constants));
        self.actions.push(ShaderAction::AsyncSpecialization { handle });
        handle
    }
    pub fn async_specialization_is_ready(&self,
                                         handle: AsyncSpecializationHandle) -> bool {
        self.specializations.iter().any(|(h, _, _)| *h == handle)
    }
    pub fn async_specialization_cancel(&mut self,
                                       handle: &mut AsyncSpecializationHandle) {
        self.specializations.retain(|(h, _, _)| *h != *handle);
        *handle = 0;
    }
    pub fn compile_static(&mut self) {
        self.actions.push(ShaderAction::CompileStatic);
    }
    pub fn cache_dir_clear_old(&mut self) {
        self.actions.push(ShaderAction::CacheDirClearOld);
    }
}

/// Registry of named create-infos plus the currently bound shader.
#[derive(Clone, Debug, Default)]
pub struct ShaderRegistry {
    pub infos: Vec<ShaderCreateInfo>,
    pub bound: Option<u32>,
    next_id: u32,
}
impl ShaderRegistry {
    pub fn new() -> Self { Self { next_id: 1, ..Self::default() } }
    pub fn register(&mut self, info: ShaderCreateInfo) { self.infos.push(info); }
    pub fn create_info_get(&self, name: &str) -> Option<&ShaderCreateInfo> {
        self.infos.iter().find(|i| i.name == name)
    }
    pub fn create_from_info_name(&mut self, name: &str) -> Option<Shader> {
        let info = self.create_info_get(name)?.clone();
        let id = self.next_id;
        self.next_id += 1;
        Shader::create_from_info(id, info, false).ok()
    }
    pub fn bind(&mut self, shader: &mut Shader, constants: Option<&[u32]>) {
        shader.bind(constants);
        self.bound = Some(shader.id);
    }
    pub fn unbind(&mut self) { self.bound = None; }
    pub fn get_bound(&self) -> Option<u32> { self.bound }
}

/// Lazily-compiled static shader slot (single-threaded mirror of the
/// atomic/mutex upstream type).
#[derive(Clone, Debug, Default)]
pub struct StaticShader {
    pub info_name: String,
    pub shader: Option<Shader>,
    pub failed: bool,
    pub compilation_handle: AsyncCompilationHandle,
}
impl StaticShader {
    pub fn new(info_name: impl Into<String>) -> Self {
        Self { info_name: info_name.into(), ..Self::default() }
    }
    pub fn is_ready(&self) -> bool { self.shader.is_some() || self.failed }
    pub fn ensure_compile_async(&mut self, compiler: &mut ShaderCompiler,
                                registry: &ShaderRegistry) {
        if self.is_ready() { return; }
        if self.compilation_handle != 0 {
            if compiler.async_is_ready(self.compilation_handle) {
                let mut handle = self.compilation_handle;
                self.shader = compiler.async_finalize(&mut handle);
                self.compilation_handle = handle;
                self.failed = self.shader.is_none();
            }
            return;
        }
        if let Some(info) = registry.create_info_get(&self.info_name) {
            self.compilation_handle = compiler.async_compilation(
                info.clone(), CompilationPriority::High);
        } else {
            self.failed = true;
        }
    }
    pub fn get(&mut self, compiler: &mut ShaderCompiler,
               registry: &mut ShaderRegistry) -> Option<&Shader> {
        if !self.is_ready() {
            if self.compilation_handle != 0 {
                compiler.wait_for_all();
                let mut handle = self.compilation_handle;
                self.shader = compiler.async_finalize(&mut handle);
                self.compilation_handle = handle;
            } else {
                self.shader = registry.create_from_info_name(&self.info_name);
            }
            self.failed = self.shader.is_none();
        }
        self.shader.as_ref()
    }
    pub fn set(&mut self, shader: Shader) {
        debug_assert!(self.shader.is_none());
        self.shader = Some(shader);
    }
}

/// Lazily-created singleton cache slot.
#[derive(Clone, Debug, Default)]
pub struct StaticShaderCache<T> {
    pub cache: Option<T>,
}
impl<T> StaticShaderCache<T> {
    pub fn get_or_init(&mut self, init: impl FnOnce() -> T) -> &mut T {
        self.cache.get_or_insert_with(init)
    }
    pub fn release(&mut self) { self.cache = None; }
    pub fn is_initialized(&self) -> bool { self.cache.is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info() -> ShaderCreateInfo {
        ShaderCreateInfo {
            name: "test".to_string(),
            vertex_source: "void main() {}".to_string(),
            uniforms: vec![InterfaceEntry {
                name: "color".to_string(), location: 3, ty: 0 }],
            attributes: vec![InterfaceEntry {
                name: "pos".to_string(), location: 0, ty: 0 }],
            ..ShaderCreateInfo::default()
        }
    }
    #[test]
    fn shader_and_async() {
        let mut shader = Shader::create_from_info(1, info(), false).unwrap();
        assert_eq!(shader.info.uniform_location("color"), 3);
        assert_eq!(shader.info.uniform_location("missing"), -1);
        shader.uniform_4f("color", 1.0, 0.0, 0.0, 1.0);
        assert!(matches!(shader.actions.last(),
            Some(ShaderAction::Uniform { location: 3, .. })));
        let mut compiler = ShaderCompiler::new();
        let mut handle = compiler.async_compilation(info(), CompilationPriority::High);
        assert!(compiler.has_pending_work());
        compiler.wait_for_all();
        assert!(compiler.async_is_ready(handle));
        assert!(compiler.async_finalize(&mut handle).is_some());
        assert_eq!(handle, 0);
        let src = preprocess_source("#include \"a.glsl\"\nmain",
            &|name| (name == "a.glsl").then(|| "lib".to_string()));
        assert!(src.starts_with("lib\nmain"));
    }
}
