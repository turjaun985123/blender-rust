//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work.h";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written-partial: Device/Film/DeviceScene/RenderBuffers are stand-ins; logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug)]
pub struct RenderStatistics { pub occupancy:f32 }
impl Default for RenderStatistics { fn default()->Self{ Self{occupancy:1.0} } }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceType { Cpu, Gpu, Dummy }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub window_x:i32, pub window_y:i32, pub offset:i32, pub stride:i32,
    pub pass_stride:i32 }
#[derive(Clone,Debug,Default)]
pub struct RenderBuffers { pub params:BufferParams, pub buffer:Vec<f32> }
#[derive(Clone,Copy,Debug,Default)]
pub struct PassAccessInfo { pub ty:i32, pub mode:PassMode, pub offset:i32,
    pub use_sample_count:bool, pub use_approximate_shadow_catcher:bool,
    pub use_approximate_shadow_catcher_background:bool, pub show_active_pixels:bool }
pub const PASS_NONE:i32=0; pub const PASS_UNUSED:i32=-1;
#[derive(Clone,Copy,Debug,Default)]
pub struct Destination { pub num_components:i32, pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Source { pub num_components:i32, pub offset:i32 }
/// Per-device path-tracing work (CPU pixel-wise or GPU tile-wise).
pub trait PathTraceWork {
    fn alloc_work_memory(&mut self) {}
    fn init_execution(&mut self);
    fn deinit_execution(&mut self) {}
    fn render_samples(&mut self,stats:&mut RenderStatistics,start_sample:i32,
                      samples_num:i32,sample_offset:i32);
    fn copy_to_display(&mut self,pass_mode:PassMode,num_samples:i32);
    fn destroy_gpu_resources(&mut self);
    fn copy_render_buffers_from_device(&mut self)->bool;
    fn copy_render_buffers_to_device(&mut self)->bool;
    fn zero_render_buffers(&mut self)->bool;
    fn adaptive_sampling_converge_filter_count_active(&mut self,threshold:f32,
                                                      reset:bool)->i32;
    fn denoise_volume_guiding_buffers(&mut self);
    fn cryptomatte_postproces(&mut self);
    fn guiding_init_kernel_globals(&mut self,_train:bool) {}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkKind { Cpu, Gpu }
/// Factory choice: CPU device -> CPU work, dummy -> none, else GPU work.
pub fn create_kind(device:DeviceType)->Option<WorkKind>{ match device{
    DeviceType::Cpu=>Some(WorkKind::Cpu), DeviceType::Dummy=>None,
    DeviceType::Gpu=>Some(WorkKind::Gpu) } }
#[derive(Debug,Default)]
pub struct PathTraceWorkBase { pub device_type:DeviceType, pub buffers:RenderBuffers,
    pub effective_big_tile_params:BufferParams, pub effective_buffer_params:BufferParams,
    pub effective_denoised_big_tile_params:BufferParams,
    pub effective_denoised_buffer_params:BufferParams, pub cancel_requested:bool }
impl Default for DeviceType { fn default()->Self{ DeviceType::Cpu } }
impl PathTraceWorkBase {
    pub fn is_cancel_requested(&self)->bool{ self.cancel_requested }
    pub fn has_multiple_works(&self)->bool{
        !(self.effective_big_tile_params.width==self.effective_buffer_params.width
          && self.effective_big_tile_params.height==self.effective_buffer_params.height
          && self.effective_big_tile_params.full_x==self.effective_buffer_params.full_x
          && self.effective_big_tile_params.full_y==self.effective_buffer_params.full_y) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn factory(){ assert_eq!(create_kind(DeviceType::Dummy),None);
    assert_eq!(create_kind(DeviceType::Cpu),Some(WorkKind::Cpu)); } }
