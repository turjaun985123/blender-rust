//! Shader object lifecycle: creation from descriptors, binding, uniform lookup, async compilation and the compiler queue.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader.cc";
pub const ORIGINAL_LINES: u32 = 1317;
pub const STATUS: &str = "written-partial: backend compile/link, on-disk cache, async worker threads and uniform upload are recorded as actions";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue {
    Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Int(i32), Bool(bool), Mat3([f32; 9]), Mat4([f32; 16]),
    FloatArray(Vec<f32>), Vec4Array(Vec<[f32; 4]>),
}
impl UniformValue {
    pub fn component_count(&self) -> usize {
        match self { Self::Float(_) | Self::Int(_) | Self::Bool(_) => 1,
            Self::Vec2(_) => 2, Self::Vec3(_) => 3, Self::Vec4(_) => 4,
            Self::Mat3(_) => 9, Self::Mat4(_) => 16,
            Self::FloatArray(v) => v.len(), Self::Vec4Array(v) => v.len() * 4 }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Compile { name: String, codegen_only: bool },
    Bind(ShaderHandle), Unbind, Free(ShaderHandle),
    DumpSource { name: String, stage: &'static str },
    SetUniform { shader: ShaderHandle, location: i32 },
    WarmCache { shader: ShaderHandle, limit: i32 },
    CacheClearOld, CompilerPause, CompilerResume, CompilerWaitAll,
}
#[derive(Clone, Debug, Default)]
pub struct CreateInfoRef { pub name: String, pub is_compute: bool, pub defines: Vec<(String, String)> }
impl CreateInfoRef {
    pub fn defines_declare(&self) -> String {
        self.defines.iter().map(|(k, v)| {
            if v.is_empty() { format!("#define {k}\n") } else { format!("#define {k} {v}\n") }
        }).collect()
    }
}
/// Defines every shader receives before its own sources.
pub fn standard_defines() -> Vec<&'static str> {
    vec!["GPU_FRAGMENT_SHADER", "GPU_VERTEX_SHADER", "GPU_COMPUTE_SHADER"]
}
pub fn preprocess_source(original: &str, defines: &[(String, String)]) -> String {
    let mut out = String::new();
    for (k, v) in defines {
        out.push_str(&format!("#define {k} {v}\n"));
    }
    out.push_str(original);
    out
}
pub fn check_error(info: &CreateInfoRef) -> Option<String> {
    if info.name.is_empty() { return Some("shader create info has no name".into()); }
    if info.name.chars().any(|c| c.is_whitespace()) {
        return Some("shader create info name contains whitespace".into());
    }
    None
}

#[derive(Debug)]
pub struct Shader {
    pub handle: ShaderHandle, pub name: String,
    pub uniforms: HashMap<String, i32>,
    pub attributes: Vec<String>,
    pub bindings: HashMap<String, i32>, // ubo/ssbo/sampler/image/tlas by name
    pub values: HashMap<String, UniformValue>,
    pub parent: Option<ShaderHandle>,
    pub is_point_shader: bool,
    pub srgb_target: bool,
}
impl Shader {
    pub fn uniform_location(&self, name: &str) -> i32 {
        self.uniforms.get(name).copied().unwrap_or(-1)
    }
    pub fn attribute_location(&self, name: &str) -> i32 {
        self.attributes.iter().position(|a| a == name).map_or(-1, |i| i as i32)
    }
    pub fn binding(&self, name: &str) -> i32 { self.bindings.get(name).copied().unwrap_or(-1) }
    pub fn set_uniform(&mut self, name: &str, value: UniformValue) -> bool {
        if self.uniform_location(name) < 0 { return false; }
        self.values.insert(name.to_string(), value); true
    }
    pub fn set_srgb_target(&mut self, use_srgb_to_linear: bool) { self.srgb_target = use_srgb_to_linear; }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilationPriority { Low, Normal, High }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AsyncHandle(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobState { Pending, Ready, Cancelled }
#[derive(Debug)]
struct Job { info: CreateInfoRef, state: JobState, priority: CompilationPriority }

#[derive(Debug, Default)]
pub struct ShaderCompiler {
    pub threads: u32, pub paused: bool,
    jobs: HashMap<AsyncHandle, Job>, next_job: u32,
    shaders: HashMap<ShaderHandle, Shader>, next_shader: u32,
    bound: Option<ShaderHandle>,
    infos: HashMap<String, CreateInfoRef>,
    pub actions: Vec<Action>,
}
impl ShaderCompiler {
    pub fn new(threads: u32) -> Self { Self { threads: threads.max(1), ..Self::default() } }
    pub fn register_info(&mut self, info: CreateInfoRef) {
        self.infos.insert(info.name.clone(), info);
    }
    pub fn info_get(&self, name: &str) -> Option<&CreateInfoRef> { self.infos.get(name) }
    pub fn compile(&mut self, info: &CreateInfoRef, codegen_only: bool) -> Option<ShaderHandle> {
        if check_error(info).is_some() { return None; }
        self.actions.push(Action::Compile { name: info.name.clone(), codegen_only });
        self.next_shader += 1;
        let handle = ShaderHandle(self.next_shader);
        self.shaders.insert(handle, Shader {
            handle, name: info.name.clone(), uniforms: HashMap::new(),
            attributes: Vec::new(), bindings: HashMap::new(), values: HashMap::new(),
            parent: None, is_point_shader: info.name.contains("point"), srgb_target: false,
        });
        Some(handle)
    }
    pub fn create_from_info_name(&mut self, name: &str) -> Option<ShaderHandle> {
        let info = self.infos.get(name)?.clone();
        self.compile(&info, false)
    }
    pub fn async_compilation(&mut self, info: CreateInfoRef, priority: CompilationPriority) -> AsyncHandle {
        self.next_job += 1;
        let h = AsyncHandle(self.next_job);
        self.jobs.insert(h, Job { info, state: JobState::Pending, priority });
        h
    }
    /// CPU mirror of worker progress: one pending job finishes per pump,
    /// highest priority first, unless paused.
    pub fn pump(&mut self) -> bool {
        if self.paused { return false; }
        let rank = |p: CompilationPriority| match p {
            CompilationPriority::High => 0, CompilationPriority::Normal => 1, CompilationPriority::Low => 2 };
        let next = self.jobs.iter()
            .filter(|(_, j)| j.state == JobState::Pending)
            .min_by_key(|(_, j)| rank(j.priority)).map(|(h, _)| *h);
        match next {
            Some(h) => { if let Some(j) = self.jobs.get_mut(&h) { j.state = JobState::Ready; } true }
            None => false,
        }
    }
    pub fn async_is_ready(&self, h: AsyncHandle) -> bool {
        self.jobs.get(&h).is_some_and(|j| j.state == JobState::Ready)
    }
    pub fn async_finalize(&mut self, h: AsyncHandle) -> Option<ShaderHandle> {
        let job = self.jobs.remove(&h)?;
        if job.state != JobState::Ready { return None; }
        self.compile(&job.info, false)
    }
    pub fn async_cancel(&mut self, h: AsyncHandle) {
        if let Some(j) = self.jobs.get_mut(&h) { j.state = JobState::Cancelled; }
        self.jobs.remove(&h);
    }
    pub fn has_pending_work(&self) -> bool {
        self.jobs.values().any(|j| j.state == JobState::Pending)
    }
    pub fn wait_for_all(&mut self) {
        self.actions.push(Action::CompilerWaitAll);
        while self.pump() {}
    }
    pub fn pause(&mut self) { self.paused = true; self.actions.push(Action::CompilerPause); }
    pub fn resume(&mut self) { self.paused = false; self.actions.push(Action::CompilerResume); }
    pub fn bind(&mut self, h: ShaderHandle) {
        self.bound = Some(h); self.actions.push(Action::Bind(h));
    }
    pub fn unbind(&mut self) { self.bound = None; self.actions.push(Action::Unbind); }
    pub fn bound(&self) -> Option<ShaderHandle> { self.bound }
    pub fn shader(&self, h: ShaderHandle) -> Option<&Shader> { self.shaders.get(&h) }
    pub fn shader_mut(&mut self, h: ShaderHandle) -> Option<&mut Shader> { self.shaders.get_mut(&h) }
    pub fn free(&mut self, h: ShaderHandle) {
        if self.bound == Some(h) { self.unbind(); }
        self.shaders.remove(&h);
        self.actions.push(Action::Free(h));
    }
    pub fn warm_cache(&mut self, h: ShaderHandle, limit: i32) {
        self.actions.push(Action::WarmCache { shader: h, limit });
    }
    pub fn dump_source(&mut self, name: &str, stage: &'static str) {
        self.actions.push(Action::DumpSource { name: name.to_string(), stage });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn info(name: &str) -> CreateInfoRef {
        CreateInfoRef { name: name.into(), is_compute: false, defines: vec![] }
    }
    #[test] fn compile_bind_free() {
        let mut c = ShaderCompiler::new(2);
        c.register_info(info("demo"));
        let h = c.create_from_info_name("demo").unwrap();
        c.bind(h); assert_eq!(c.bound(), Some(h));
        c.free(h); assert_eq!(c.bound(), None);
        assert!(c.create_from_info_name("missing").is_none());
    }
    #[test] fn async_priority_and_cancel() {
        let mut c = ShaderCompiler::new(1);
        let low = c.async_compilation(info("low"), CompilationPriority::Low);
        let high = c.async_compilation(info("high"), CompilationPriority::High);
        assert!(c.pump());
        assert!(c.async_is_ready(high));
        assert!(!c.async_is_ready(low));
        c.async_cancel(low);
        assert!(c.async_finalize(high).is_some());
        assert!(!c.has_pending_work());
    }
    #[test] fn error_and_defines() {
        assert!(check_error(&info("")).is_some());
        assert!(check_error(&info("a b")).is_some());
        let mut i = info("x"); i.defines.push(("FOO".into(), "1".into()));
        assert_eq!(i.defines_declare(), "#define FOO 1\n");
    }
}

