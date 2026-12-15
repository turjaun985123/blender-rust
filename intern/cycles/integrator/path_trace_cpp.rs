//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace.cpp";
pub const ORIGINAL_LINES: u32 = 1616;
pub const STATUS: &str = "written-partial: devices/denoiser/display/output/guiding field are callback stand-ins; report text summarized";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeviceType { Cpu, Gpu, Dummy }
#[derive(Clone,Debug)]
pub struct DeviceInfo { pub ty:DeviceType, pub description:String, pub cpu_threads:i32,
    pub has_error:bool }
pub trait WorkOps {
    fn init_execution(&mut self); fn deinit_execution(&mut self);
    fn alloc_work_memory(&mut self); fn load_kernels(&mut self);
    fn render_samples(&mut self,start:i32,num:i32,offset:i32)->f32;
    fn adaptive_count_active(&mut self,threshold:f32,reset:bool)->u32;
    fn cryptomatte_postproces(&mut self);
    fn denoise_volume_guiding_buffers(&mut self);
    fn zero_render_buffers(&mut self);
    fn copy_to_display(&mut self,denoised:bool,num_samples:i32);
    fn destroy_gpu_resources(&mut self); fn has_error(&self)->bool;
    fn set_slice_params(&mut self,allocated:BufferParams,effective:BufferParams,
                        denoised_effective:BufferParams);
}
/// Scheduler callbacks the pipeline reports into / reschedules through.
pub trait SchedulerOps {
    fn report_path_trace_time(&mut self,time:f64,cancelled:bool);
    fn report_occupancy(&mut self,occupancy:f32);
    fn report_adaptive_filter_time(&mut self,time:f64,cancelled:bool);
    fn report_denoise_time(&mut self,time:f64);
    fn report_volume_guiding_denoise_time(&mut self,time:f64);
    fn report_display_update_time(&mut self,time:f64);
    fn report_rebalance_time(&mut self,time:f64,changed:bool);
    fn reschedule_on_converge(&mut self,work:&mut RenderWork)->bool;
    fn reschedule_on_idle(&mut self,work:&mut RenderWork)->bool;
    fn num_rendered_samples(&self)->i32;
    fn set_limit_samples_per_update(&mut self,limit:i32);
    fn set_denoiser_params(&mut self,p:DenoiseParams);
    fn set_adaptive_sampling(&mut self,a:AdaptiveSampling);
}
pub fn scale_window_y(window_y:i32,window_height:i32,scaled_height:i32,
        divider:f32)->i32{
    if window_y>=window_height { scaled_height }
    else { ((window_y as f32/divider) as i32).min(scaled_height) } }
/// Horizontal slice of the big tile for work `index`, weighted by balance info,
/// expanded by overscan for denoising borders.
pub fn slice_buffer_params(params:&BufferParams,divider:f32,full_res_height:i32,
        infos:&[WorkBalanceInfo],index:usize,overscan:i32)->BufferParams{
    let num_works=infos.len();
    let (mut y,mut end_y)=(0,0);
    for i in 0..=index {
        y=end_y;
        let slice_h=((full_res_height as f64*infos[i].weight).round() as i32).max(1);
        let remaining=(full_res_height-y).max(0);
        end_y=y+if i<num_works-1{slice_h.min(remaining)}else{remaining};
    }
    let window_y=scale_window_y(y,full_res_height,params.window_height,divider);
    let window_end_y=scale_window_y(end_y,full_res_height,params.window_height,divider);
    let slice_full_y=params.full_y+params.window_y+window_y;
    let mut slice=*params;
    slice.full_y=(slice_full_y-overscan).max(params.full_y);
    slice.window_y=slice_full_y-slice.full_y;
    slice.window_height=window_end_y-window_y;
    slice.height=slice.window_y+slice.window_height+overscan;
    slice.height=slice.height.min(params.height+params.full_y-slice.full_y);
    slice.update_offset_stride(); slice }
pub fn scale_buffer_params(params:&BufferParams,divider:f32)->BufferParams{
    let mut s=*params;
    s.window_x=(params.window_x as f32/divider) as i32;
    s.window_y=(params.window_y as f32/divider) as i32;
    s.window_width=((params.window_width as f32/divider) as i32).max(1);
    s.window_height=((params.window_height as f32/divider) as i32).max(1);
    s.width=((params.width as f32/divider) as i32)
        .max(s.window_x+s.window_width);
    s.height=((params.height as f32/divider) as i32)
        .max(s.window_y+s.window_height);
    s.full_x=(params.full_x as f32/divider) as i32;
    s.full_y=(params.full_y as f32/divider) as i32;
    s.full_width=((params.full_width as f32/divider) as i32).max(1);
    s.full_height=((params.full_height as f32/divider) as i32).max(1);
    s.update_offset_stride(); s }
fn next_power_of_two(x:u32)->u32{ if x<=1{1}else{1<<(32-(x-1).leading_zeros())} }
pub fn rebalance_weights(infos:&mut [WorkBalanceInfo])->bool{
    let n=infos.len(); if n<=1 { if n==1{infos[0].weight=1.0;} return false; }
    let avg=infos.iter().map(|i|i.time_spent).sum::<f64>()/n as f64;
    if avg==0.0 { return false; }
    let lerp=1.0/n as f64; let mut new_w=Vec::new(); let mut total=0.0;
    let mut big=false;
    for info in infos.iter() {
        let target=info.time_spent+(avg-info.time_spent)*lerp;
        let w=info.weight*target/info.time_spent;
        new_w.push(w); total+=w;
        if (1.0-target/avg).abs()>0.02 { big=true; } }
    if !big { return false; }
    for (info,w) in infos.iter_mut().zip(new_w){ info.weight=w/total;
        info.time_spent=0.0; }
    true }

pub struct PathTrace { pub devices:Vec<DeviceInfo>,
    pub work_balance_infos:Vec<WorkBalanceInfo>,
    pub full_params:BufferParams, pub big_tile_params:BufferParams,
    pub effective_big_tile_params:BufferParams,
    pub effective_denoised_big_tile_params:BufferParams,
    pub denoiser_params:DenoiseParams, pub has_denoiser:bool,
    pub guiding_params:GuidingParams, pub guiding_update_count:i32,
    pub render_state:RenderState, pub progress:Progress,
    pub render_cancel:RenderCancel, pub did_draw_after_reset:bool,
    pub has_display:bool, pub has_output_driver:bool,
    pub full_frame_processing:bool, pub num_samples_in_buffer:i32,
    pub tile_overscan:i32, pub use_volumes:bool, pub use_guiding:bool,
    pub train_guiding:bool, pub now:f64, pub status:String,
    pub progress_updates:usize, pub tile_writes:usize, pub display_updates:usize }
impl PathTrace {
    pub fn new(devices:Vec<DeviceInfo>)->Self{
        let n=devices.iter().filter(|d|d.ty!=DeviceType::Dummy).count();
        Self{devices,work_balance_infos:vec![WorkBalanceInfo{time_spent:0.0,
            occupancy:1.0,weight:if n>0{1.0/n as f64}else{0.0}};n],
        full_params:BufferParams::default(),big_tile_params:BufferParams::default(),
        effective_big_tile_params:BufferParams::default(),
        effective_denoised_big_tile_params:BufferParams::default(),
        denoiser_params:DenoiseParams::default(),has_denoiser:false,
        guiding_params:GuidingParams::default(),guiding_update_count:0,
        render_state:RenderState::default(),progress:Progress::default(),
        render_cancel:RenderCancel::default(),did_draw_after_reset:true,
        has_display:false,has_output_driver:false,full_frame_processing:false,
        num_samples_in_buffer:0,tile_overscan:0,use_volumes:false,
        use_guiding:false,train_guiding:false,now:0.0,status:String::new(),
        progress_updates:0,tile_writes:0,display_updates:0} }
    pub fn load_kernels<W:WorkOps>(&mut self,works:&mut [W]){
        for w in works{ w.load_kernels(); } }
    pub fn alloc_work_memory<W:WorkOps>(&mut self,works:&mut [W]){
        for w in works{ w.alloc_work_memory(); } }
    pub fn ready_to_reset(&self)->bool{ self.did_draw_after_reset }
    pub fn reset(&mut self,full:BufferParams,big_tile:BufferParams,
            reset_rendering:bool){
        self.full_params=full; self.big_tile_params=big_tile;
        self.render_state.need_reset_params=true;
        self.render_state.has_denoised_result=false;
        self.render_state.tile_written=false;
        if reset_rendering { self.did_draw_after_reset=false;
            self.num_samples_in_buffer=0; } }
    pub fn device_free(&mut self){
        self.big_tile_params=BufferParams::default();
        self.render_state.need_reset_params=true; }
    pub fn set_progress(&mut self,p:Progress){ self.progress=p; }
    pub fn is_cancel_requested(&self)->bool{
        self.render_cancel.is_requested||self.progress.cancel }
    pub fn cancel(&mut self){ self.render_cancel.is_requested=true; }
    pub fn render<W:WorkOps,S:SchedulerOps>(&mut self,works:&mut [W],sched:&mut S,
            work:RenderWork){
        self.render_cancel.is_rendering=true;
        self.render_pipeline(works,sched,work);
        self.render_cancel.is_rendering=false;
        self.render_cancel.is_requested=false; }
    pub fn render_pipeline<W:WorkOps,S:SchedulerOps>(&mut self,works:&mut [W],
            sched:&mut S,mut work:RenderWork){
        self.update_work_buffer_params_if_needed(works,&work);
        self.init_render_buffers(works,&work);
        if self.use_guiding { self.guiding_prepare_structures(); }
        if self.use_volumes {
            let rendered=sched.num_rendered_samples().max(0) as u32;
            let limit=next_power_of_two(rendered)-rendered;
            sched.set_limit_samples_per_update(limit as i32); }
        self.path_trace(works,sched,&work);
        if self.render_cancel.is_requested { return; }
        if self.use_guiding&&self.train_guiding { self.guiding_update_structures(); }
        self.adaptive_sample(works,sched,&mut work);
        if self.render_cancel.is_requested { return; }
        self.cryptomatte_postprocess(works,&work);
        if self.render_cancel.is_requested { return; }
        self.denoise(sched,&work);
        if self.render_cancel.is_requested { return; }
        self.denoise_volume_guiding_buffers(works,sched,&work);
        if self.render_cancel.is_requested { return; }
        if work.rebalance { self.rebalance(sched,&work); }
        self.write_tile_buffer(&work);
        self.update_display(works,sched,&work);
        self.progress_update_if_needed(&work);
        self.finalize_full_buffer_on_disk(&work); }
    pub fn render_init_kernel_execution<W:WorkOps>(&mut self,works:&mut [W]){
        for w in works{ w.init_execution(); } }
    pub fn render_deinit_kernel_execution<W:WorkOps>(&mut self,works:&mut [W]){
        for w in works{ w.deinit_execution(); } }
    fn update_allocated_work_buffer_params<W:WorkOps>(&mut self,works:&mut [W]){
        for (i,w) in works.iter_mut().enumerate() {
            let slice=slice_buffer_params(&self.big_tile_params,1.0,
                self.big_tile_params.window_height,&self.work_balance_infos,i,
                self.tile_overscan);
            w.set_slice_params(slice,slice,slice); } }
    fn update_effective_work_buffer_params<W:WorkOps>(&mut self,works:&mut [W],
            work:&RenderWork){
        let denoised_divider=work.denoised_resolution_divider;
        let divider=work.resolution_divider/denoised_divider;
        let denoised_big=scale_buffer_params(&self.big_tile_params,denoised_divider);
        let scaled_big=scale_buffer_params(&denoised_big,divider);
        let scaled_overscan=(self.tile_overscan as f32/divider) as i32;
        for (i,w) in works.iter_mut().enumerate() {
            let denoised_slice=slice_buffer_params(&denoised_big,denoised_divider,
                self.big_tile_params.window_height,&self.work_balance_infos,i,
                self.tile_overscan);
            let slice=slice_buffer_params(&scaled_big,work.resolution_divider,
                self.big_tile_params.window_height,&self.work_balance_infos,i,
                scaled_overscan);
            w.set_slice_params(slice,slice,denoised_slice); }
        self.effective_big_tile_params=scaled_big;
        self.effective_denoised_big_tile_params=denoised_big; }
    pub fn update_work_buffer_params_if_needed<W:WorkOps>(&mut self,
            works:&mut [W],work:&RenderWork){
        if self.render_state.need_reset_params {
            self.update_allocated_work_buffer_params(works); }
        if self.render_state.need_reset_params
            ||self.render_state.resolution_divider!=work.resolution_divider {
            self.update_effective_work_buffer_params(works,work); }
        self.render_state.resolution_divider=work.resolution_divider;
        self.render_state.need_reset_params=false; }
    pub fn init_render_buffers<W:WorkOps>(&mut self,works:&mut [W],
            work:&RenderWork){
        if work.init_render_buffers {
            for w in works{ w.zero_render_buffers(); }
            self.tile_buffer_read(); } }
    pub fn path_trace<W:WorkOps,S:SchedulerOps>(&mut self,works:&mut [W],
            sched:&mut S,work:&RenderWork){
        if work.num_samples==0 { return; }
        let start=self.now; let mut occupancy_accum=0.0f32;
        for (i,w) in works.iter_mut().enumerate() {
            if w.has_error() { continue; }
            let occ=w.render_samples(work.start_sample,work.num_samples,
                                     work.sample_offset);
            if i<self.work_balance_infos.len() {
                self.work_balance_infos[i].occupancy=occ; }
            occupancy_accum+=occ; }
        let n=works.len().max(1) as f32;
        sched.report_occupancy(occupancy_accum/n);
        sched.report_path_trace_time(self.now-start,self.is_cancel_requested());
        self.num_samples_in_buffer+=work.num_samples; }
    pub fn adaptive_sample<W:WorkOps,S:SchedulerOps>(&mut self,works:&mut [W],
            sched:&mut S,work:&mut RenderWork){
        if !work.adaptive_filter { return; }
        let mut did_reschedule_on_idle=false;
        loop {
            let start=self.now; let mut active=0u32;
            for w in works.iter_mut() {
                active+=w.adaptive_count_active(work.adaptive_threshold,
                                                 work.adaptive_reset); }
            sched.report_adaptive_filter_time(self.now-start,
                                              self.is_cancel_requested());
            if active==0 {
                if !sched.reschedule_on_converge(work) { break; }
            } else if did_reschedule_on_idle { break; }
            else if active<128*128 {
                if !sched.reschedule_on_idle(work) { break; }
                did_reschedule_on_idle=true;
            } else { break; }
        } }
    pub fn set_denoiser_params<S:SchedulerOps>(&mut self,sched:&mut S,
            params:DenoiseParams){
        self.denoiser_params=params;
        self.has_denoiser=params.use_;
        sched.set_denoiser_params(params); }
    pub fn set_adaptive_sampling<S:SchedulerOps>(&mut self,sched:&mut S,
            a:AdaptiveSampling){ sched.set_adaptive_sampling(a); }
    pub fn cryptomatte_postprocess<W:WorkOps>(&mut self,works:&mut [W],
            work:&RenderWork){
        if !work.cryptomatte_postprocess { return; }
        for w in works{ w.cryptomatte_postproces(); } }
    pub fn denoise<S:SchedulerOps>(&mut self,sched:&mut S,work:&RenderWork)->bool{
        if !work.tile_denoise||!self.has_denoiser { return false; }
        let start=self.now;
        // Multi-work denoising gathers into a big-tile work first (stand-in).
        self.render_state.has_denoised_result=true;
        sched.report_denoise_time(self.now-start); true }
    pub fn denoise_volume_guiding_buffers<W:WorkOps,S:SchedulerOps>(
            &mut self,works:&mut [W],sched:&mut S,work:&RenderWork){
        if !self.use_volumes||!work.volume_guiding_denoise { return; }
        let start=self.now;
        for w in works{ w.denoise_volume_guiding_buffers(); }
        sched.report_volume_guiding_denoise_time(self.now-start); }
    pub fn set_output_driver(&mut self,present:bool){ self.has_output_driver=present; }
    pub fn set_display_driver<W:WorkOps>(&mut self,works:&mut [W],present:bool){
        self.destroy_gpu_resources(works); self.has_display=present; }
    pub fn zero_display(&mut self){ self.did_draw_after_reset=false; }
    pub fn draw(&mut self)->bool{ if self.has_display {
        self.did_draw_after_reset=true; true } else { false } }
    pub fn flush_display(&mut self) {}
    pub fn update_display<W:WorkOps,S:SchedulerOps>(&mut self,works:&mut [W],
            sched:&mut S,work:&RenderWork){
        if !work.display_update||!self.has_display { return; }
        let start=self.now;
        for w in works{ w.copy_to_display(
            work.display_use_denoised_result&&self.render_state.has_denoised_result,
            self.num_samples_in_buffer); }
        self.display_updates+=1;
        sched.report_display_update_time(self.now-start); }
    pub fn rebalance<S:SchedulerOps>(&mut self,sched:&mut S,work:&RenderWork){
        let start=self.now;
        let changed=rebalance_weights(&mut self.work_balance_infos);
        if changed { self.render_state.need_reset_params=true; }
        let _=work; sched.report_rebalance_time(self.now-start,changed); }
    pub fn write_tile_buffer(&mut self,work:&RenderWork){
        if work.tile_write { self.tile_buffer_write();
            self.render_state.tile_written=true; } }
    pub fn finalize_full_buffer_on_disk(&mut self,work:&RenderWork){
        if work.full_write { self.full_frame_processing=true; } }
    pub fn get_num_samples_in_buffer(&self)->i32{ self.num_samples_in_buffer }
    pub fn tile_buffer_write(&mut self){ self.tile_writes+=1; }
    pub fn tile_buffer_read(&mut self) {}
    pub fn tile_buffer_write_to_disk(&mut self){ self.tile_writes+=1; }
    pub fn progress_update_if_needed(&mut self,_work:&RenderWork){
        self.progress_updates+=1; }
    pub fn progress_set_status(&mut self,status:&str,substatus:&str){
        self.status=if substatus.is_empty(){status.to_string()}
                    else{format!("{status} {substatus}")}; }
    pub fn copy_render_tile_from_device(&mut self)->bool{ true }
    pub fn get_num_render_tile_samples(&self)->i32{ self.num_samples_in_buffer }
    pub fn has_denoised_result(&self)->bool{ self.render_state.has_denoised_result }
    pub fn get_render_tile_size(&self)->(i32,i32){
        let p=if self.full_frame_processing{&self.full_params}
              else{&self.big_tile_params}; (p.window_width,p.window_height) }
    pub fn get_render_tile_offset(&self)->(i32,i32){
        let p=if self.full_frame_processing{&self.full_params}
              else{&self.big_tile_params};
        (p.full_x+p.window_x,p.full_y+p.window_y) }
    pub fn get_render_size(&self)->(i32,i32){
        (self.full_params.full_width,self.full_params.full_height) }
    pub fn get_render_tile_params(&self)->&BufferParams{
        if self.full_frame_processing{&self.full_params}else{&self.big_tile_params} }
    pub fn destroy_gpu_resources<W:WorkOps>(&mut self,works:&mut [W]){
        for w in works{ w.destroy_gpu_resources(); } }
    pub fn full_report(&self)->String{
        let mut s=String::from("Path Trace Summary\nDevices:\n");
        for d in &self.devices {
            s+=&format!("  {:?}: {}\n",d.ty,d.description); }
        s+=&format!("Works: {}\nSamples in buffer: {}\nDenoised: {}\n",
            self.work_balance_infos.len(),self.num_samples_in_buffer,
            self.render_state.has_denoised_result); s }
    pub fn set_guiding_params(&mut self,params:GuidingParams,reset:bool){
        self.guiding_params=params; self.use_guiding=params.use_guiding;
        self.train_guiding=params.train;
        if reset { self.guiding_update_count=0; } }
    pub fn guiding_prepare_structures(&mut self) {}
    pub fn guiding_update_structures(&mut self){ self.guiding_update_count+=1; }
}
pub fn device_type_description(ty:DeviceType)->&'static str{ match ty{
    DeviceType::Cpu=>"CPU",DeviceType::Gpu=>"GPU",DeviceType::Dummy=>"Dummy" } }
#[cfg(test)] mod tests { use super::*;
  #[derive(Default)] struct FakeWork{ samples:usize, slices:usize }
  impl WorkOps for FakeWork{
    fn init_execution(&mut self){} fn deinit_execution(&mut self){}
    fn alloc_work_memory(&mut self){} fn load_kernels(&mut self){}
    fn render_samples(&mut self,_:i32,n:i32,_:i32)->f32{ self.samples+=n as usize; 1.0 }
    fn adaptive_count_active(&mut self,_:f32,_:bool)->u32{ 0 }
    fn cryptomatte_postproces(&mut self){}
    fn denoise_volume_guiding_buffers(&mut self){}
    fn zero_render_buffers(&mut self){}
    fn copy_to_display(&mut self,_:bool,_:i32){}
    fn destroy_gpu_resources(&mut self){} fn has_error(&self)->bool{ false }
    fn set_slice_params(&mut self,_:BufferParams,_:BufferParams,_:BufferParams){
        self.slices+=1; } }
  #[derive(Default)] struct FakeSched{ rendered:i32 }
  impl SchedulerOps for FakeSched{
    fn report_path_trace_time(&mut self,_:f64,_:bool){}
    fn report_occupancy(&mut self,_:f32){}
    fn report_adaptive_filter_time(&mut self,_:f64,_:bool){}
    fn report_denoise_time(&mut self,_:f64){}
    fn report_volume_guiding_denoise_time(&mut self,_:f64){}
    fn report_display_update_time(&mut self,_:f64){}
    fn report_rebalance_time(&mut self,_:f64,_:bool){}
    fn reschedule_on_converge(&mut self,_:&mut RenderWork)->bool{ false }
    fn reschedule_on_idle(&mut self,_:&mut RenderWork)->bool{ false }
    fn num_rendered_samples(&self)->i32{ self.rendered }
    fn set_limit_samples_per_update(&mut self,_:i32){}
    fn set_denoiser_params(&mut self,_:DenoiseParams){}
    fn set_adaptive_sampling(&mut self,_:AdaptiveSampling){} }
  fn params()->BufferParams{ BufferParams{width:64,height:64,full_width:64,
      full_height:64,window_width:64,window_height:64,pass_stride:4,
      ..Default::default()} }
  #[test] fn slices_partition_height(){
    let infos=vec![WorkBalanceInfo{weight:0.25,..Default::default()},
                   WorkBalanceInfo{weight:0.75,..Default::default()}];
    let a=slice_buffer_params(&params(),1.0,64,&infos,0,0);
    let b=slice_buffer_params(&params(),1.0,64,&infos,1,0);
    assert_eq!(a.window_height,16); assert_eq!(b.window_height,48); }
  #[test] fn scale_halves(){ let s=scale_buffer_params(&params(),2.0);
    assert_eq!(s.window_width,32); }
  #[test] fn pipeline_renders_and_writes(){
    let mut pt=PathTrace::new(vec![DeviceInfo{ty:DeviceType::Cpu,
        description:"cpu".into(),cpu_threads:4,has_error:false}]);
    pt.reset(params(),params(),true); pt.has_display=true;
    let mut works=vec![FakeWork::default()]; let mut sched=FakeSched::default();
    let work=RenderWork{num_samples:4,init_render_buffers:true,tile_write:true,
        display_update:true,..Default::default()};
    pt.render(&mut works,&mut sched,work);
    assert_eq!(works[0].samples,4); assert_eq!(pt.tile_writes,1);
    assert_eq!(pt.display_updates,1); assert!(pt.full_report().contains("cpu")); } }
