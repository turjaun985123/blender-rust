//! Private shader types: log items, patched descriptors, compiler queue and async compilation handles.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_private.hh";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: backend Shader and ShaderCompiler subclasses are represented by shared state and recorded actions";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity { Error, Warning, Note, Info }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogCursor {
    pub source: i32, pub row: i32, pub column: i32,
    pub file_name_and_error_line: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogItem { pub cursor: LogCursor, pub severity: Severity, pub message: String }
pub trait LogParser {
    fn parse_line(&self, line: &str) -> LogItem;
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    pub vertex: Vec<String>, pub fragment: Vec<String>,
    pub compute: Vec<String>, pub geometry: Vec<String>,
}
impl Sources {
    pub fn combined(&self, stage: &str) -> String {
        let parts = match stage {
            "vertex" => &self.vertex, "fragment" => &self.fragment,
            "compute" => &self.compute, _ => &self.geometry,
        };
        parts.concat()
    }
    pub fn is_compute(&self) -> bool { !self.compute.is_empty() }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatchedCreateInfo {
    pub name: String,
    pub defines: Vec<(String, String)>,
    pub sources: Sources,
    pub builtins: u64,
    pub is_codegen_only: bool,
}
impl PatchedCreateInfo {
    pub fn add_define(&mut self, name: &str, value: &str) {
        if let Some(existing) = self.defines.iter_mut().find(|(n, _)| n == name) {
            existing.1 = value.to_string();
        } else { self.defines.push((name.into(), value.into())); }
    }
    pub fn defines_declare(&self) -> String {
        self.defines.iter().map(|(k, v)| {
            if v.is_empty() { format!("#define {k}\n") }
            else { format!("#define {k} {v}\n") }
        }).collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Compile(String), Bind(ShaderHandle), Free(ShaderHandle),
    PrintLog { name: String, stage: String },
    DumpSource { name: String, stage: String },
}
#[derive(Debug)]
pub struct Shader {
    pub handle: ShaderHandle, pub name: String,
    pub interface_inputs: Vec<(String, i32)>,
    pub parent: Option<ShaderHandle>,
    pub srgb_target: bool,
    pub actions: Vec<Action>,
}
impl Shader {
    pub fn new(handle: ShaderHandle, name: &str) -> Self {
        Self { handle, name: name.into(), interface_inputs: Vec::new(),
            parent: None, srgb_target: false, actions: Vec::new() }
    }
    pub fn uniform_location(&self, name: &str) -> i32 {
        self.interface_inputs.iter().find(|(n, _)| n == name)
            .map_or(-1, |(_, loc)| *loc)
    }
    pub fn print_log(&mut self, stage: &str) {
        self.actions.push(Action::PrintLog {
            name: self.name.clone(), stage: stage.into() });
    }
    pub fn dump_source(&mut self, stage: &str) {
        self.actions.push(Action::DumpSource {
            name: self.name.clone(), stage: stage.into() });
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilationPriority { Low, Normal, High }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AsyncCompilationHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobState { Pending, Ready, Cancelled }
#[derive(Debug)]
struct ParallelWork {
    info: PatchedCreateInfo, state: JobState, priority: CompilationPriority,
}
#[derive(Debug, Default)]
pub struct ShaderCompiler {
    pub threads_count: u32, pub paused: bool,
    jobs: HashMap<AsyncCompilationHandle, ParallelWork>,
    next_handle: u32, next_shader: u32,
    pub actions: Vec<Action>,
}
impl ShaderCompiler {
    pub fn new(threads_count: u32) -> Self {
        Self { threads_count: threads_count.max(1), ..Self::default() }
    }
    pub fn compile(&mut self, info: &PatchedCreateInfo) -> ShaderHandle {
        self.actions.push(Action::Compile(info.name.clone()));
        self.next_shader += 1;
        ShaderHandle(self.next_shader)
    }
    pub fn async_compilation(&mut self, info: PatchedCreateInfo,
                             priority: CompilationPriority) -> AsyncCompilationHandle {
        self.next_handle += 1;
        let handle = AsyncCompilationHandle(self.next_handle);
        self.jobs.insert(handle, ParallelWork {
            info, state: JobState::Pending, priority });
        handle
    }
    pub fn pump(&mut self) -> bool {
        if self.paused { return false; }
        let rank = |p: CompilationPriority| match p {
            CompilationPriority::High => 0, CompilationPriority::Normal => 1,
            CompilationPriority::Low => 2 };
        let next = self.jobs.iter()
            .filter(|(_, j)| j.state == JobState::Pending)
            .min_by_key(|(_, j)| rank(j.priority)).map(|(h, _)| *h);
        match next {
            Some(h) => {
                if let Some(j) = self.jobs.get_mut(&h) { j.state = JobState::Ready; }
                true
            }
            None => false,
        }
    }
    pub fn async_is_ready(&self, handle: AsyncCompilationHandle) -> bool {
        self.jobs.get(&handle).is_some_and(|j| j.state == JobState::Ready)
    }
    pub fn async_finalize(&mut self, handle: AsyncCompilationHandle) -> Option<ShaderHandle> {
        let job = self.jobs.remove(&handle)?;
        if job.state != JobState::Ready { return None; }
        Some(self.compile(&job.info))
    }
    pub fn async_cancel(&mut self, handle: AsyncCompilationHandle) {
        if let Some(job) = self.jobs.get_mut(&handle) { job.state = JobState::Cancelled; }
        self.jobs.remove(&handle);
    }
    pub fn has_pending_work(&self) -> bool {
        self.jobs.values().any(|j| j.state == JobState::Pending)
    }
    pub fn wait_for_all(&mut self) { while self.pump() {} }
    pub fn pause(&mut self) { self.paused = true; }
    pub fn resume(&mut self) { self.paused = false; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn patched_defines_dedupe() {
        let mut info = PatchedCreateInfo { name: "demo".into(), ..Default::default() };
        info.add_define("FOO", "1");
        info.add_define("FOO", "2");
        assert_eq!(info.defines_declare(), "#define FOO 2\n");
    }
    #[test] fn compiler_queue() {
        let mut compiler = ShaderCompiler::new(2);
        let info = PatchedCreateInfo { name: "demo".into(), ..Default::default() };
        let handle = compiler.async_compilation(info, CompilationPriority::Normal);
        assert!(compiler.has_pending_work());
        compiler.wait_for_all();
        assert!(compiler.async_is_ready(handle));
        assert!(compiler.async_finalize(handle).is_some());
    }
    #[test] fn shader_locations() {
        let mut shader = Shader::new(ShaderHandle(1), "demo");
        shader.interface_inputs.push(("color".into(), 4));
        assert_eq!(shader.uniform_location("color"), 4);
        assert_eq!(shader.uniform_location("missing"), -1);
    }
}

