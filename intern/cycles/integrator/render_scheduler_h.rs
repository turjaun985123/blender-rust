//! Rust port of upstream Blender file `intern/cycles/integrator/render_scheduler.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/render_scheduler.h";
pub const ORIGINAL_LINES: u32 = 520;
pub const STATUS: &str = "written-partial: SessionParams/TileManager are stand-ins; scheduling logic in cpp port";

#[derive(Clone,Copy,Debug)]
pub struct RenderWork { pub resolution_divider:f32, pub denoised_resolution_divider:f32,
    pub init_render_buffers:bool,
    pub path_trace_start_sample:i32, pub path_trace_num_samples:i32,
    pub path_trace_sample_offset:i32,
    pub adaptive_filter:bool, pub adaptive_threshold:f32, pub adaptive_reset:bool,
    pub cryptomatte_postprocess:bool, pub tile_write:bool, pub tile_denoise:bool,
    pub full_write:bool, pub display_update:bool, pub display_use_denoised_result:bool,
    pub rebalance:bool, pub volume_guiding_denoise:bool }
impl Default for RenderWork { fn default()->Self{ Self{resolution_divider:1.0,
    denoised_resolution_divider:1.0,init_render_buffers:false,
    path_trace_start_sample:0,path_trace_num_samples:0,path_trace_sample_offset:0,
    adaptive_filter:false,adaptive_threshold:0.0,adaptive_reset:false,
    cryptomatte_postprocess:false,tile_write:false,tile_denoise:false,
    full_write:false,display_update:false,display_use_denoised_result:true,
    rebalance:false,volume_guiding_denoise:false} } }
impl RenderWork { pub fn has_work(&self)->bool{
    self.path_trace_num_samples!=0||self.adaptive_filter||self.display_update
    ||self.tile_denoise||self.tile_write||self.full_write } }
#[derive(Clone,Copy,Debug,Default)]
pub struct DenoiseParams { pub use_:bool, pub use_gpu:bool, pub start_sample:i32,
    pub upscale_factor:f32, pub interactive:bool, pub passes:u32, pub type_name:&'static str }
#[derive(Clone,Copy,Debug)]
pub struct AdaptiveSampling { pub use_:bool, pub threshold:f32, pub min_samples:i32,
    pub adaptive_step:i32 }
impl Default for AdaptiveSampling { fn default()->Self{
    Self{use_:false,threshold:0.01,min_samples:0,adaptive_step:0} } }
impl AdaptiveSampling {
    pub fn need_filter(&self,rendered_sample:i32)->bool{
        self.use_ && self.adaptive_step>0
            && (rendered_sample+1)%self.adaptive_step==0 }
    /// Align a sample chunk to the adaptive step grid.
    pub fn align_samples(&self,start:i32,num:i32)->i32{
        if self.adaptive_step<=0 { return num; }
        let end=start+num; let aligned=((end+self.adaptive_step-1)
            /self.adaptive_step)*self.adaptive_step;
        (aligned-start).max(1).min(num.max(1)) }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct TimeWithAverage { pub total_wall_time:f64, pub average_accumulator:f64,
    pub num_average_times:i32, pub last_sample_time:f64 }
impl TimeWithAverage {
    pub fn reset(&mut self){ *self=Self::default(); }
    pub fn add_wall(&mut self,t:f64){ self.total_wall_time+=t; }
    pub fn add_average(&mut self,t:f64,n:i32){ self.average_accumulator+=t;
        self.num_average_times+=n; self.last_sample_time=t/n.max(1) as f64; }
    pub fn get_wall(&self)->f64{ self.total_wall_time }
    pub fn get_average(&self)->f64{ if self.num_average_times==0{0.0}
        else{self.average_accumulator/self.num_average_times as f64} }
    pub fn get_last_sample_time(&self)->f64{ self.last_sample_time }
    pub fn reset_average(&mut self){ self.average_accumulator=0.0;
        self.num_average_times=0; }
}

#[derive(Clone,Copy,Debug,Default)]
pub struct SessionParams { pub headless:bool, pub background:bool, pub pixel_size:i32,
    pub use_resolution_divider:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct TileManager { pub multiple_tiles:bool, pub done:bool }
impl TileManager { pub fn has_multiple_tiles(&self)->bool{ self.multiple_tiles } }
#[derive(Clone,Copy,Debug)]
pub struct SchedulerState { pub user_is_navigating:bool, pub resolution_divider:i32,
    pub num_rendered_samples:i32, pub total_rendered_samples:i32,
    pub last_display_update_time:f64, pub last_display_update_sample:i32,
    pub last_rebalance_time:f64, pub num_rebalance_requested:i32,
    pub num_rebalance_changes:i32, pub need_rebalance_at_next_work:bool,
    pub last_rebalance_changed:bool, pub adaptive_sampling_threshold:f32,
    pub last_work_tile_was_denoised:bool, pub tile_result_was_written:bool,
    pub postprocess_work_scheduled:bool, pub full_frame_work_scheduled:bool,
    pub full_frame_was_written:bool, pub path_trace_finished:bool,
    pub time_limit_reached:bool, pub start_render_time:f64, pub end_render_time:f64,
    pub occupancy_num_samples:i32, pub occupancy:f32 }
impl Default for SchedulerState { fn default()->Self{ Self{user_is_navigating:false,
    resolution_divider:1,num_rendered_samples:0,total_rendered_samples:0,
    last_display_update_time:0.0,last_display_update_sample:-1,
    last_rebalance_time:0.0,num_rebalance_requested:0,num_rebalance_changes:0,
    need_rebalance_at_next_work:false,last_rebalance_changed:false,
    adaptive_sampling_threshold:0.4,last_work_tile_was_denoised:false,
    tile_result_was_written:false,postprocess_work_scheduled:false,
    full_frame_work_scheduled:false,full_frame_was_written:false,
    path_trace_finished:false,time_limit_reached:false,start_render_time:0.0,
    end_render_time:0.0,occupancy_num_samples:0,occupancy:1.0} } }
#[derive(Clone,Copy,Debug,Default)]
pub struct FirstRenderTime { pub path_trace_per_sample:f64, pub denoise_time:f64,
    pub display_update_time:f64 }
pub struct RenderScheduler { pub state:SchedulerState,
    pub first_render_time:FirstRenderTime, pub path_trace_time:TimeWithAverage,
    pub adaptive_filter_time:TimeWithAverage, pub denoise_time:TimeWithAverage,
    pub display_update_time:TimeWithAverage, pub rebalance_time:TimeWithAverage,
    pub volume_guiding_denoise_time:TimeWithAverage,
    pub need_schedule_cryptomatte:bool, pub need_schedule_rebalance_works:bool,
    pub sample_offset:i32, pub num_samples:i32, pub time_limit:f64,
    pub headless:bool, pub background:bool, pub pixel_size:i32,
    pub tile_manager:TileManager, pub buffer_params:BufferParams,
    pub denoiser_params:DenoiseParams, pub adaptive_sampling:AdaptiveSampling,
    pub use_progressive_noise_floor:bool, pub default_start_resolution_divider:i32,
    pub start_resolution_divider:i32, pub limit_samples_per_update:i32,
    pub now:f64 }
impl RenderScheduler {
    pub fn new(tile_manager:TileManager,params:&SessionParams)->Self{
        Self{state:SchedulerState::default(),first_render_time:FirstRenderTime::default(),
        path_trace_time:TimeWithAverage::default(),
        adaptive_filter_time:TimeWithAverage::default(),
        denoise_time:TimeWithAverage::default(),
        display_update_time:TimeWithAverage::default(),
        rebalance_time:TimeWithAverage::default(),
        volume_guiding_denoise_time:TimeWithAverage::default(),
        need_schedule_cryptomatte:false,need_schedule_rebalance_works:false,
        sample_offset:0,num_samples:0,time_limit:0.0,headless:params.headless,
        background:params.background,pixel_size:params.pixel_size.max(1),
        tile_manager,buffer_params:BufferParams::default(),
        denoiser_params:DenoiseParams::default(),
        adaptive_sampling:AdaptiveSampling::default(),
        use_progressive_noise_floor:!params.background,
        default_start_resolution_divider:if params.use_resolution_divider
            {params.pixel_size*8}else{0},
        start_resolution_divider:0,limit_samples_per_update:0,now:0.0} }
    pub fn is_background(&self)->bool{ self.background }
    pub fn is_denoiser_gpu_used(&self)->bool{ self.denoiser_params.use_gpu }
    pub fn is_adaptive_sampling_used(&self)->bool{ self.adaptive_sampling.use_ }
    pub fn get_num_samples(&self)->i32{ self.num_samples }
    pub fn get_sample_offset(&self)->i32{ self.sample_offset }
    pub fn get_time_limit(&self)->f64{ self.time_limit }
    pub fn get_num_rendered_samples(&self)->i32{ self.state.num_rendered_samples }
    pub fn get_total_rendered_samples(&self)->i32{ self.state.total_rendered_samples }
}
pub fn calculate_resolution_divider_for_resolution(mut width:i32,mut height:i32,
        resolution:i32)->i32{
    if resolution==i32::MAX { return 1; }
    let mut divider=1;
    while width as i64*height as i64>resolution as i64*resolution as i64 {
        width=(width/2).max(1); height=(height/2).max(1); divider<<=1; }
    divider }
pub fn calculate_resolution_for_divider(width:i32,height:i32,divider:i32)->i32{
    ((width as f64*height as f64).sqrt().round() as i32)/divider.max(1) }
#[cfg(test)] mod tests { use super::*;
  #[test] fn divider_helpers(){
    assert_eq!(calculate_resolution_divider_for_resolution(1920,1080,i32::MAX),1);
    assert_eq!(calculate_resolution_divider_for_resolution(1024,1024,256),4);
    assert_eq!(calculate_resolution_for_divider(100,100,2),50); }
  #[test] fn work_bool(){ let mut w=RenderWork::default(); assert!(!w.has_work());
    w.tile_write=true; assert!(w.has_work()); } }
