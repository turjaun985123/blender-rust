//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/globals.cpp` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/globals.cpp";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: OSL/OpenPGL construction is modelled by flags";

// Thread globals construction and profiling registration.
#[derive(Clone, Debug, Default)]
pub struct ProfilingState { pub active: bool, pub samples: u64 }
#[derive(Clone, Debug, Default)]
pub struct Profiler { pub registered: usize }
impl Profiler {
    pub fn add_state(&mut self) { self.registered += 1; }
    pub fn remove_state(&mut self) { self.registered = self.registered.saturating_sub(1); }
}
#[derive(Clone, Debug, Default)]
pub struct ThreadKernelGlobalsCpu {
    pub thread_index: i32, pub osl_thread_data: bool,
    pub path_segment_storage: bool, pub profiler: ProfilingState, pub profiling: bool,
}
impl ThreadKernelGlobalsCpu {
    /// WITH_OSL keeps osl globals + thread index; WITH_PATH_GUIDING
    /// allocates the per-thread path segment storage.
    pub fn new(with_osl: bool, with_path_guiding: bool, thread_index: i32) -> Self {
        Self { thread_index: if with_osl { thread_index } else { 0 },
               osl_thread_data: with_osl,
               path_segment_storage: with_path_guiding,
               ..Default::default() }
    }
    pub fn start_profiling(&mut self, cpu_profiler: &mut Profiler) {
        cpu_profiler.add_state(); self.profiling = true; self.profiler.active = true;
    }
    pub fn stop_profiling(&mut self, cpu_profiler: &mut Profiler) {
        cpu_profiler.remove_state(); self.profiling = false; self.profiler.active = false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn construction_and_profiling() {
        let mut kg = ThreadKernelGlobalsCpu::new(true, true, 3);
        assert_eq!(kg.thread_index, 3); assert!(kg.path_segment_storage);
        let mut p = Profiler::default();
        kg.start_profiling(&mut p); assert_eq!(p.registered, 1); assert!(kg.profiling);
        kg.stop_profiling(&mut p); assert_eq!(p.registered, 0); assert!(!kg.profiling);
        assert_eq!(ThreadKernelGlobalsCpu::new(false, false, 3).thread_index, 0);
    }
}
