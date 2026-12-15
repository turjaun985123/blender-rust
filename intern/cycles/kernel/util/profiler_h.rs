//! Rust mirror of upstream `intern/cycles/kernel/util/profiler.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/profiler.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

pub const SHADER_MASK: i32 = 0x203F_FFFF; // ~(smooth|cast_shadow|use_mis|exclude_any)
/// Stand-in profiling state: event stack plus optional shader tag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profiler {
    pub enabled: bool, // false on GPU builds, where the macros expand to nothing
    pub events: Vec<String>,
    pub current_event: Option<String>,
    pub shader_object: i32,
    pub shader: i32,
}
impl Profiler {
    pub fn new(enabled: bool) -> Self { Self { enabled, ..Default::default() } }
    pub fn init(&mut self, event: &str) { self.set_event(event); }
    pub fn set_event(&mut self, event: &str) {
        if self.enabled {
            self.current_event = Some(event.to_string());
            self.events.push(event.to_string());
        }
    }
    pub fn init_for_shader(&mut self, event: &str) { self.set_event(event); }
    pub fn set_shader(&mut self, object: i32, shader: i32) {
        if self.enabled { self.shader_object = object; self.shader = shader & SHADER_MASK; }
    }
}
pub const PROFILING_MACROS: &[&str] = &["PROFILING_INIT", "PROFILING_EVENT",
    "PROFILING_INIT_FOR_SHADER", "PROFILING_SHADER"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn gpu_noop_and_cpu_records() {
        let mut gpu = Profiler::new(false);
        gpu.init("x"); gpu.set_shader(1, 7);
        assert!(gpu.events.is_empty() && gpu.shader == 0);
        let mut cpu = Profiler::new(true);
        cpu.init_for_shader("shade"); cpu.set_shader(2, 5 | (1 << 27));
        assert_eq!(cpu.events.len(), 1);
        assert_eq!(cpu.shader, 5);
    }
}
