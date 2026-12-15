//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work_cpu.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work_cpu.h";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial: kernel globals/TBB arena are stand-ins; logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
#[derive(Clone,Debug,Default)]
pub struct ThreadKernelGlobalsCpu { pub thread_index:i32, pub train_guiding:bool,
    pub profiling:bool, pub guiding_field_present:bool,
    pub surface_distribution_present:bool, pub volume_distribution_present:bool,
    pub path_segment_storage_size:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct IntegratorStateCpu { pub render_pixel_index:i32, pub num_queued:i32 }
#[derive(Clone,Copy,Debug)]
pub struct RenderStatistics { pub occupancy:f32 }
impl Default for RenderStatistics { fn default()->Self{ Self{occupancy:1.0} } }
/// CPU work: schedules pixel-by-pixel; assumes a TBB-like arena whose size
/// matches the number of per-thread kernel globals.
pub struct PathTraceWorkCpu { pub cpu_threads:i32,
    pub kernel_thread_globals:Option<Vec<ThreadKernelGlobalsCpu>>,
    pub has_shadow_catcher:bool, pub has_bake:bool }
impl PathTraceWorkCpu {
    pub fn new(cpu_threads:i32)->Self{ Self{cpu_threads,
        kernel_thread_globals:None,has_shadow_catcher:false,has_bake:false} }
    pub fn init_execution(&mut self){
        self.kernel_thread_globals=Some((0..self.cpu_threads.max(1))
            .map(|i|ThreadKernelGlobalsCpu{thread_index:i,..Default::default()})
            .collect()); }
    pub fn deinit_execution(&mut self){ self.kernel_thread_globals=None; }
    pub fn destroy_gpu_resources(&mut self) {}
    /// Guiding storage size: transparent + max bounce + slack segments.
    pub fn guiding_storage_size(transparent_max_bounce:i32,max_bounce:i32)->i32{
        transparent_max_bounce+max_bounce+3 }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn globals_lifecycle(){ let mut w=PathTraceWorkCpu::new(4);
    w.init_execution(); assert_eq!(w.kernel_thread_globals.as_ref().unwrap().len(),4);
    w.deinit_execution(); assert!(w.kernel_thread_globals.is_none());
    assert_eq!(PathTraceWorkCpu::guiding_storage_size(8,12),23); } }
