//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace.h";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: Device/Film/denoiser/display/output drivers are stand-ins; logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub full_width:i32, pub full_height:i32, pub window_x:i32, pub window_y:i32,
    pub window_width:i32, pub window_height:i32, pub offset:i32, pub stride:i32,
    pub pass_stride:i32, pub exposure:f32 }
impl BufferParams {
    pub fn update_offset_stride(&mut self){
        self.stride=self.width;
        self.offset=(self.window_y*self.stride+self.window_x)*self.pass_stride; }
    pub fn is_empty(&self)->bool{ self.window_width==0||self.window_height==0 }
}
#[derive(Clone,Copy,Debug)]
pub struct RenderWork { pub resolution_divider:f32, pub denoised_resolution_divider:f32,
    pub init_render_buffers:bool, pub start_sample:i32, pub num_samples:i32,
    pub sample_offset:i32, pub adaptive_filter:bool, pub adaptive_threshold:f32,
    pub adaptive_reset:bool, pub cryptomatte_postprocess:bool, pub tile_write:bool,
    pub tile_denoise:bool, pub full_write:bool, pub display_update:bool,
    pub display_use_denoised_result:bool, pub rebalance:bool,
    pub volume_guiding_denoise:bool }
impl Default for RenderWork { fn default()->Self{ Self{resolution_divider:1.0,
    denoised_resolution_divider:1.0,init_render_buffers:false,start_sample:0,
    num_samples:0,sample_offset:0,adaptive_filter:false,adaptive_threshold:0.0,
    adaptive_reset:false,cryptomatte_postprocess:false,tile_write:false,
    tile_denoise:false,full_write:false,display_update:false,
    display_use_denoised_result:true,rebalance:false,volume_guiding_denoise:false} } }
#[derive(Clone,Copy,Debug,Default)]
pub struct WorkBalanceInfo { pub time_spent:f64, pub occupancy:f32, pub weight:f64 }
#[derive(Clone,Copy,Debug,Default)]
pub struct DenoiseParams { pub use_:bool, pub use_gpu:bool, pub interactive:bool,
    pub start_sample:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct AdaptiveSampling { pub use_:bool, pub threshold:f32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct GuidingParams { pub use_guiding:bool, pub train:bool, pub use_direct_light:bool,
    pub use_mis_weights:bool, pub max_bounces:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Progress { pub cancel:bool, pub status_samples:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct RenderState { pub need_reset_params:bool, pub resolution_divider:f32,
    pub has_denoised_result:bool, pub tile_written:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct RenderCancel { pub is_rendering:bool, pub is_requested:bool }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceType { Cpu, Gpu, Dummy }
#[derive(Clone,Debug)]
pub struct DeviceInfo { pub ty:DeviceType, pub description:String, pub cpu_threads:i32 }
/// Operations the orchestrator needs from each per-device work.
pub trait PathTraceWorkOps {
    fn init_execution(&mut self); fn deinit_execution(&mut self);
    fn alloc_work_memory(&mut self);
    fn render_samples(&mut self,start:i32,num:i32,offset:i32)->f32; // occupancy
    fn adaptive_count_active(&mut self,threshold:f32,reset:bool)->u32;
    fn cryptomatte_postproces(&mut self);
    fn denoise_volume_guiding_buffers(&mut self);
    fn zero_render_buffers(&mut self);
    fn copy_to_display(&mut self,denoised:bool,num_samples:i32);
    fn destroy_gpu_resources(&mut self);
    fn has_error(&self)->bool;
}
pub struct PathTrace { pub devices:Vec<DeviceInfo>, pub denoise_device_present:bool,
    pub num_works:usize, pub work_balance_infos:Vec<WorkBalanceInfo>,
    pub full_params:BufferParams, pub big_tile_params:BufferParams,
    pub effective_big_tile_params:BufferParams,
    pub effective_denoised_big_tile_params:BufferParams,
    pub denoiser_params:DenoiseParams, pub has_denoiser:bool,
    pub guiding_params:GuidingParams, pub guiding_update_count:i32,
    pub render_state:RenderState, pub progress:Progress,
    pub render_cancel:RenderCancel, pub did_draw_after_reset:bool,
    pub has_display:bool, pub has_output_driver:bool,
    pub full_frame_processing:bool, pub num_samples_in_buffer:i32,
    pub tile_overscan:i32, pub use_volumes:bool, pub train_guiding:bool }
impl PathTrace {
    pub fn new(devices:Vec<DeviceInfo>)->Self{
        let n=devices.iter().filter(|d|d.ty!=DeviceType::Dummy).count();
        Self{devices,denoise_device_present:false,num_works:n,
        work_balance_infos:vec![WorkBalanceInfo{time_spent:0.0,occupancy:1.0,
            weight:if n>0{1.0/n as f64}else{0.0}};n],
        full_params:BufferParams::default(),big_tile_params:BufferParams::default(),
        effective_big_tile_params:BufferParams::default(),
        effective_denoised_big_tile_params:BufferParams::default(),
        denoiser_params:DenoiseParams::default(),has_denoiser:false,
        guiding_params:GuidingParams::default(),guiding_update_count:0,
        render_state:RenderState::default(),progress:Progress::default(),
        render_cancel:RenderCancel::default(),did_draw_after_reset:true,
        has_display:false,has_output_driver:false,full_frame_processing:false,
        num_samples_in_buffer:0,tile_overscan:0,use_volumes:false,
        train_guiding:false} }
    pub fn ready_to_reset(&self)->bool{ self.did_draw_after_reset }
    pub fn has_denoised_result(&self)->bool{ self.render_state.has_denoised_result }
    pub fn get_render_tile_size(&self)->(i32,i32){
        let p=if self.full_frame_processing{&self.full_params}
              else{&self.big_tile_params};
        (p.window_width,p.window_height) }
    pub fn get_render_tile_offset(&self)->(i32,i32){
        let p=if self.full_frame_processing{&self.full_params}
              else{&self.big_tile_params};
        (p.full_x+p.window_x,p.full_y+p.window_y) }
    pub fn get_render_size(&self)->(i32,i32){
        (self.full_params.full_width,self.full_params.full_height) }
    pub fn get_render_tile_params(&self)->&BufferParams{
        if self.full_frame_processing{&self.full_params}else{&self.big_tile_params} }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn works_exclude_dummy(){ let p=PathTrace::new(vec![
      DeviceInfo{ty:DeviceType::Cpu,description:"cpu".into(),cpu_threads:4},
      DeviceInfo{ty:DeviceType::Dummy,description:String::new(),cpu_threads:0}]);
    assert_eq!(p.num_works,1); assert!(p.ready_to_reset()); } }
