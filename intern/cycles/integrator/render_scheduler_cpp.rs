//! Rust port of upstream Blender file `intern/cycles/integrator/render_scheduler.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/render_scheduler.cpp";
pub const ORIGINAL_LINES: u32 = 1360;
pub const STATUS: &str = "written-partial: wall clock is an injected `now`; TileManager/denoiser types are stand-ins";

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

pub const MAX_SAMPLES:i32=1_000_000;
#[derive(Clone,Copy,Debug,Default)]
pub struct TileManager { pub multiple_tiles:bool, pub done:bool }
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
fn is_power_of_two(x:i32)->bool{ x>0&&(x&(x-1))==0 }
fn next_power_of_two(x:u32)->u32{ if x<=1{1}else{1<<(32-(x-1).leading_zeros())} }
pub fn round_num_samples_to_power_of_2(num:u32)->u32{
    if num==1 { return 1; }
    if is_power_of_two(num as i32) { return num; }
    let up=next_power_of_two(num); let down=up-(up>>1);
    if up-num<=num-down { up } else { down } }
fn approximate_final_time(work:&RenderWork,time:f64)->f64{
    if work.resolution_divider==1.0 { time }
    else { time*(work.resolution_divider as f64).powi(2) } }

pub struct RenderScheduler { pub state:SchedulerState,
    pub first_path_trace_per_sample:f64, pub first_denoise_time:f64,
    pub first_display_update_time:f64,
    pub path_trace_time:TimeWithAverage, pub adaptive_filter_time:TimeWithAverage,
    pub denoise_time:TimeWithAverage, pub display_update_time:TimeWithAverage,
    pub rebalance_time:TimeWithAverage, pub volume_guiding_denoise_time:TimeWithAverage,
    pub need_schedule_cryptomatte:bool, pub need_schedule_rebalance_works:bool,
    pub sample_offset:i32, pub num_samples:i32, pub time_limit:f64,
    pub headless:bool, pub background:bool, pub pixel_size:i32,
    pub tile_manager:TileManager, pub buffer_params:BufferParams,
    pub denoiser_params:DenoiseParams, pub adaptive_sampling:AdaptiveSampling,
    pub use_progressive_noise_floor:bool, pub default_start_resolution_divider:i32,
    pub start_resolution_divider:i32, pub limit_samples_per_update:i32, pub now:f64 }
impl RenderScheduler {
    pub fn new(headless:bool,background:bool,pixel_size:i32,
            use_resolution_divider:bool,tile_manager:TileManager)->Self{
        Self{state:SchedulerState::default(),first_path_trace_per_sample:0.0,
        first_denoise_time:0.0,first_display_update_time:0.0,
        path_trace_time:TimeWithAverage::default(),
        adaptive_filter_time:TimeWithAverage::default(),
        denoise_time:TimeWithAverage::default(),
        display_update_time:TimeWithAverage::default(),
        rebalance_time:TimeWithAverage::default(),
        volume_guiding_denoise_time:TimeWithAverage::default(),
        need_schedule_cryptomatte:false,need_schedule_rebalance_works:false,
        sample_offset:0,num_samples:0,time_limit:0.0,headless,background,
        pixel_size:pixel_size.max(1),tile_manager,
        buffer_params:BufferParams::default(),denoiser_params:DenoiseParams::default(),
        adaptive_sampling:AdaptiveSampling::default(),
        use_progressive_noise_floor:!background,
        default_start_resolution_divider:if use_resolution_divider{pixel_size*8}else{0},
        start_resolution_divider:0,limit_samples_per_update:0,now:0.0} }
    pub fn set_need_schedule_cryptomatte(&mut self,v:bool){
        self.need_schedule_cryptomatte=v; }
    pub fn set_need_schedule_rebalance(&mut self,v:bool){
        self.need_schedule_rebalance_works=v; }
    pub fn is_background(&self)->bool{ self.background }
    pub fn set_denoiser_params(&mut self,p:DenoiseParams){ self.denoiser_params=p;
        if self.is_denoiser_interactive() {
            self.state.resolution_divider=self.pixel_size; } }
    pub fn is_denoiser_gpu_used(&self)->bool{ self.denoiser_params.use_gpu }
    pub fn is_denoiser_interactive(&self)->bool{
        self.denoiser_params.use_&&self.denoiser_params.interactive }
    pub fn set_limit_samples_per_update(&mut self,limit:i32){
        self.limit_samples_per_update=if self.limit_samples_per_update!=0
            {self.limit_samples_per_update.min(limit)}else{limit}; }
    pub fn set_adaptive_sampling(&mut self,a:AdaptiveSampling){
        self.adaptive_sampling=a; }
    pub fn is_adaptive_sampling_used(&self)->bool{ self.adaptive_sampling.use_ }
    pub fn set_sample_params(&mut self,num_samples:i32,use_subset:bool,
            subset_offset:i32,subset_length:i32){
        self.sample_offset=0; self.num_samples=num_samples.min(MAX_SAMPLES);
        if use_subset { self.sample_offset=subset_offset;
            self.num_samples=((subset_offset+subset_length)
                .min(self.num_samples)-subset_offset).max(0); } }
    pub fn get_num_samples(&self)->i32{ self.num_samples }
    pub fn get_sample_offset(&self)->i32{ self.sample_offset }
    pub fn set_time_limit(&mut self,t:f64){ self.time_limit=t; }
    pub fn get_time_limit(&self)->f64{ self.time_limit }
    pub fn get_rendered_sample(&self)->i32{ self.state.num_rendered_samples-1 }
    pub fn get_num_rendered_samples(&self)->i32{ self.state.num_rendered_samples }
    pub fn get_total_rendered_samples(&self)->i32{ self.state.total_rendered_samples }
    pub fn reset(&mut self,params:BufferParams){
        self.buffer_params=params; self.update_start_resolution_divider();
        if self.background||self.start_resolution_divider==0 {
            self.state.resolution_divider=1; }
        else { self.state.user_is_navigating=true;
            self.state.resolution_divider=self.start_resolution_divider; }
        let divider=self.state.resolution_divider;
        let navigating=self.state.user_is_navigating;
        self.state=SchedulerState::default();
        self.state.resolution_divider=divider;
        self.state.user_is_navigating=navigating;
        self.first_path_trace_per_sample=0.0; self.first_denoise_time=0.0;
        self.first_display_update_time=0.0;
        self.path_trace_time.reset(); self.denoise_time.reset();
        self.adaptive_filter_time.reset(); self.display_update_time.reset();
        self.rebalance_time.reset(); self.volume_guiding_denoise_time.reset(); }
    pub fn reset_for_next_tile(&mut self){ let p=self.buffer_params; self.reset(p); }
    pub fn render_work_reschedule_on_converge(&mut self,work:&mut RenderWork)->bool{
        if self.state.resolution_divider!=self.pixel_size { return false; }
        if self.render_work_reschedule_on_idle(work) { return true; }
        self.state.path_trace_finished=true;
        let (denoise,delayed,ready)=self.work_need_denoise();
        work.tile_denoise=denoise;
        work.display_update=self.work_need_update_display(delayed);
        work.display_use_denoised_result=ready; false }
    pub fn render_work_reschedule_on_idle(&mut self,work:&mut RenderWork)->bool{
        if !self.use_progressive_noise_floor { return false; }
        if self.state.resolution_divider!=self.pixel_size { return false; }
        if self.adaptive_sampling.use_
            && self.state.adaptive_sampling_threshold>self.adaptive_sampling.threshold {
            self.state.adaptive_sampling_threshold=
                (self.state.adaptive_sampling_threshold/2.0)
                    .max(self.adaptive_sampling.threshold);
            work.adaptive_threshold=self.state.adaptive_sampling_threshold;
            work.adaptive_reset=true; return true; }
        false }
    pub fn render_work_reschedule_on_cancel(&mut self,work:&mut RenderWork){
        self.state.num_rendered_samples-=work.path_trace_num_samples;
        self.state.total_rendered_samples-=work.path_trace_num_samples;
        let has_samples=self.state.num_rendered_samples!=0;
        let (tile_write,full_write)=(work.tile_write,work.full_write);
        *work=RenderWork::default();
        work.tile_write=tile_write; work.full_write=full_write;
        if !self.state.tile_result_was_written&&has_samples { work.tile_write=true; }
        if !self.state.full_frame_was_written { work.full_write=true; }
        if has_samples&&!self.state.full_frame_was_written {
            work.display_update=true; } }
    pub fn done(&self)->bool{
        if self.state.resolution_divider!=self.pixel_size { return false; }
        if self.state.path_trace_finished||self.state.time_limit_reached {
            return true; }
        self.state.total_rendered_samples>=self.num_samples }
    pub fn get_render_work(&mut self)->RenderWork{
        self.check_time_limit_reached();
        if self.done() {
            let mut work=RenderWork::default();
            work.resolution_divider=self.state.resolution_divider as f32;
            work.denoised_resolution_divider=work.resolution_divider;
            if self.denoiser_params.use_ {
                work.resolution_divider*=self.denoiser_params.upscale_factor.max(1.0); }
            if !self.set_postprocess_render_work(&mut work) {
                self.set_full_frame_render_work(&mut work); }
            if !work.has_work() { self.state.end_render_time=self.now; }
            self.update_state_for_render_work(&work); return work; }
        let mut work=RenderWork::default();
        if self.state.resolution_divider!=self.pixel_size {
            if self.state.user_is_navigating { self.state.user_is_navigating=false; }
            else if self.default_start_resolution_divider!=0 {
                self.state.resolution_divider=
                    if self.state.resolution_divider
                        >self.default_start_resolution_divider
                        {4*self.pixel_size}else{1}; }
            self.state.resolution_divider=
                self.state.resolution_divider.max(self.pixel_size);
            self.state.num_rendered_samples=0;
            self.state.total_rendered_samples=0;
            self.state.last_display_update_sample=-1; }
        work.resolution_divider=self.state.resolution_divider as f32;
        work.denoised_resolution_divider=work.resolution_divider;
        if self.denoiser_params.use_ {
            work.resolution_divider*=self.denoiser_params.upscale_factor.max(1.0); }
        if self.is_denoiser_interactive() { self.state.num_rendered_samples=0; }
        work.path_trace_start_sample=self.get_start_sample_to_path_trace();
        work.path_trace_num_samples=self.get_num_samples_to_path_trace();
        work.path_trace_sample_offset=self.sample_offset;
        work.init_render_buffers=work.path_trace_start_sample==self.sample_offset;
        work.rebalance=self.work_need_rebalance();
        self.state.num_rendered_samples+=work.path_trace_num_samples;
        self.state.total_rendered_samples+=work.path_trace_num_samples;
        work.adaptive_filter=self.work_need_adaptive_filter();
        work.adaptive_threshold=self.work_adaptive_threshold();
        work.adaptive_reset=false;
        work.volume_guiding_denoise=
            is_power_of_two(self.state.num_rendered_samples)&&!self.done();
        let (denoise,delayed,ready)=self.work_need_denoise();
        work.tile_denoise=denoise; work.tile_write=self.done();
        work.display_update=self.work_need_update_display(delayed);
        work.display_use_denoised_result=ready;
        if self.done() { self.set_postprocess_render_work(&mut work); }
        self.update_state_for_render_work(&work); work }
    fn update_state_for_render_work(&mut self,work:&RenderWork){
        if work.rebalance { self.state.last_rebalance_time=self.now;
            self.state.num_rebalance_requested+=1; }
        if work.display_update { self.state.last_display_update_time=self.now;
            self.state.last_display_update_sample=self.state.num_rendered_samples; }
        self.state.last_work_tile_was_denoised=work.tile_denoise;
        self.state.tile_result_was_written|=work.tile_write;
        self.state.full_frame_was_written|=work.full_write; }
    fn set_postprocess_render_work(&mut self,work:&mut RenderWork)->bool{
        if self.state.postprocess_work_scheduled { return false; }
        self.state.postprocess_work_scheduled=true;
        let mut any=false;
        if self.need_schedule_cryptomatte { work.cryptomatte_postprocess=true;
            any=true; }
        if self.denoiser_params.use_&&!self.state.last_work_tile_was_denoised {
            work.tile_denoise=!self.tile_manager.multiple_tiles; any=true; }
        if !self.state.tile_result_was_written { work.tile_write=true; any=true; }
        if any { work.display_update=true; } any }
    fn set_full_frame_render_work(&mut self,work:&mut RenderWork){
        if self.state.full_frame_work_scheduled||!self.tile_manager.multiple_tiles
            ||!self.tile_manager.done||self.state.full_frame_was_written { return; }
        self.state.full_frame_work_scheduled=true; work.full_write=true; }
    pub fn report_work_begin(&mut self,work:&RenderWork){
        if work.resolution_divider==self.pixel_size as f32
            && work.path_trace_num_samples!=0&&self.state.start_render_time==0.0 {
            self.state.start_render_time=self.now; } }
    fn usable_first(&self,w:&RenderWork)->bool{
        w.resolution_divider==self.pixel_size as f32
            &&w.path_trace_start_sample==self.sample_offset }
    fn reset_average_needed(&self,w:&RenderWork)->bool{
        w.resolution_divider!=self.pixel_size as f32 }
    pub fn report_path_trace_time(&mut self,work:&RenderWork,time:f64,cancelled:bool){
        self.path_trace_time.add_wall(time); if cancelled { return; }
        let approx=approximate_final_time(work,time);
        if self.usable_first(work)&&work.path_trace_num_samples>0 {
            self.first_path_trace_per_sample=
                approx/work.path_trace_num_samples as f64; }
        if self.reset_average_needed(work) { self.path_trace_time.reset_average(); }
        self.path_trace_time.add_average(approx,work.path_trace_num_samples); }
    pub fn report_path_trace_occupancy(&mut self,work:&RenderWork,occupancy:f32){
        self.state.occupancy_num_samples=work.path_trace_num_samples;
        self.state.occupancy=occupancy; }
    pub fn report_adaptive_filter_time(&mut self,work:&RenderWork,time:f64,
            cancelled:bool){
        self.adaptive_filter_time.add_wall(time); if cancelled { return; }
        let approx=approximate_final_time(work,time);
        if self.reset_average_needed(work) {
            self.adaptive_filter_time.reset_average(); }
        self.adaptive_filter_time.add_average(approx,work.path_trace_num_samples); }
    pub fn report_denoise_time(&mut self,work:&RenderWork,time:f64){
        self.denoise_time.add_wall(time);
        let approx=approximate_final_time(work,time);
        if self.usable_first(work) { self.first_denoise_time=approx; }
        if self.reset_average_needed(work) { self.denoise_time.reset_average(); }
        self.denoise_time.add_average(approx,1); }
    pub fn report_volume_guiding_denoise_time(&mut self,work:&RenderWork,time:f64){
        self.volume_guiding_denoise_time.add_wall(time);
        let approx=approximate_final_time(work,time);
        if self.reset_average_needed(work) {
            self.volume_guiding_denoise_time.reset_average(); }
        self.volume_guiding_denoise_time.add_average(
            approx,work.path_trace_num_samples); }
    pub fn report_display_update_time(&mut self,work:&RenderWork,time:f64){
        self.display_update_time.add_wall(time);
        let approx=approximate_final_time(work,time);
        if self.usable_first(work) { self.first_display_update_time=approx; }
        if self.reset_average_needed(work) {
            self.display_update_time.reset_average(); }
        self.display_update_time.add_average(approx,1);
        self.state.last_display_update_time=self.now; }
    pub fn report_rebalance_time(&mut self,work:&RenderWork,time:f64,changed:bool){
        self.rebalance_time.add_wall(time);
        if self.reset_average_needed(work) { self.rebalance_time.reset_average(); }
        self.rebalance_time.add_average(time,1);
        if changed { self.state.num_rebalance_changes+=1; }
        self.state.last_rebalance_changed=changed; }
    pub fn full_report(&self)->String{
        let wall=self.state.end_render_time-self.state.start_render_time;
        let mode=if self.headless{"Headless"}else if self.background{"Background"}
                 else{"Interactive"};
        let mut s=format!("\nRender Scheduler Summary\n\nMode: {mode}\nResolution: {}x{}\n",
            self.buffer_params.width,self.buffer_params.height);
        s+=&format!("\nAdaptive sampling:\n  Use: {}\n",self.adaptive_sampling.use_);
        if self.adaptive_sampling.use_ {
            s+=&format!("  Step: {}\n  Min Samples: {}\n  Threshold: {}\n",
                self.adaptive_sampling.adaptive_step,
                self.adaptive_sampling.min_samples,self.adaptive_sampling.threshold); }
        s+=&format!("\nDenoiser:\n  Use: {}\n",self.denoiser_params.use_);
        if self.state.num_rebalance_requested>0 {
            s+=&format!("\nRebalancer:\n  Number of requested rebalances: {}\n  \
                Number of performed rebalances: {}\n",
                self.state.num_rebalance_requested,self.state.num_rebalance_changes); }
        s+="\nTime (in seconds):\n";
        s+=&format!("  {:>20} {:>20} {:>20}\n","","Wall","Average");
        s+=&format!("  {:>20} {:>20} {:>20}\n","Path Tracing",
            self.path_trace_time.get_wall(),self.path_trace_time.get_average());
        if self.denoiser_params.use_ {
            s+=&format!("  {:>20} {:>20} {:>20}\n","Denoiser",
                self.denoise_time.get_wall(),self.denoise_time.get_average()); }
        s+=&format!("  {:>20} {:>20} {:>20}\n","Display Update",
            self.display_update_time.get_wall(),self.display_update_time.get_average());
        let total=self.path_trace_time.get_wall()+self.adaptive_filter_time.get_wall()
            +self.denoise_time.get_wall()+self.display_update_time.get_wall();
        s+=&format!("\n  Total: {total}\n\nRendered {} samples in {wall} seconds\n",
            self.state.total_rendered_samples);
        if !self.adaptive_sampling.use_&&self.state.total_rendered_samples>0 {
            s+=&format!("Average time per sample: {} seconds\n",
                wall/self.state.total_rendered_samples as f64); }
        s }
    pub fn guess_display_update_interval(&self)->f64{
        self.guess_interval_for_samples(self.state.num_rendered_samples) }
    fn guess_interval_for_samples(&self,n:i32)->f64{
        let mut interval=self.guess_interval_no_limit(n);
        if self.time_limit!=0.0&&self.state.start_render_time!=0.0 {
            let remaining=(self.time_limit-(self.now-self.state.start_render_time))
                .max(0.0);
            interval=interval.min(remaining); }
        interval }
    fn guess_interval_no_limit(&self,n:i32)->f64{
        if self.state.need_rebalance_at_next_work { return 0.1; }
        if self.state.last_rebalance_changed { return 0.2; }
        if self.headless { return 30.0; }
        if self.background { return if n<32{1.0}else{2.0}; }
        let t=self.path_trace_time.get_wall();
        if t<1.0{0.1}else if t<2.0{0.25}else if t<4.0{0.5}
        else if t<8.0||n<32{1.0}else{2.0} }
    pub fn calculate_num_samples_per_update(&self)->i32{
        let avg=self.path_trace_time.get_average();
        if avg==0.0 { return 1; }
        let per_second=(self.pixel_size*self.pixel_size) as f64/avg;
        ((per_second*self.guess_display_update_interval()) as i32).max(1) }
    pub fn get_start_sample_to_path_trace(&self)->i32{
        self.sample_offset+self.state.num_rendered_samples }
    pub fn get_num_samples_to_path_trace(&self)->i32{
        if self.state.resolution_divider!=self.pixel_size {
            return self.get_num_samples_during_navigation(
                self.state.resolution_divider); }
        if self.state.num_rendered_samples==0
            &&self.state.last_display_update_sample==-1 { return 1; }
        let per_update=self.calculate_num_samples_per_update();
        let pot=round_num_samples_to_power_of_2(per_update.max(1) as u32) as i32;
        let max_to_render=self.num_samples-self.state.total_rendered_samples;
        let mut num=pot.min(max_to_render);
        if self.state.occupancy_num_samples!=0&&(self.background||self.headless) {
            let mut occupy=self.state.occupancy_num_samples;
            let mut ratio=1.0f32;
            if self.state.occupancy>0.0&&self.state.occupancy<0.5 {
                ratio=0.7/self.state.occupancy;
                occupy=(self.state.occupancy_num_samples as f32*ratio).round() as i32; }
            let mut limit=0.0f64;
            if self.background {
                limit=if self.state.start_render_time==0.0
                    ||self.now-self.state.start_render_time<10.0{2.0}else{15.0}; }
            if self.time_limit!=0.0&&self.state.start_render_time!=0.0 {
                let remaining=(self.time_limit
                    -(self.now-self.state.start_render_time)).max(0.0);
                limit=if limit==0.0{remaining}else{limit.min(remaining)}; }
            if limit!=0.0 {
                let predicted=occupy as f64
                    *self.path_trace_time.get_last_sample_time()/ratio as f64;
                if predicted>limit {
                    occupy=(occupy as f64*(limit/predicted)).round() as i32; } }
            num=num.max(occupy.min(max_to_render)); }
        if self.limit_samples_per_update!=0&&!self.is_denoiser_interactive() {
            num=num.min(self.limit_samples_per_update); }
        if !self.adaptive_sampling.use_ { return num; }
        self.adaptive_sampling.align_samples(
            self.get_start_sample_to_path_trace()-self.sample_offset,num) }
    pub fn get_num_samples_during_navigation(&self,divider:i32)->i32{
        if self.is_denoise_active_during_update() { return 1; }
        let max_nav=self.num_samples.min(4);
        (divider/self.pixel_size).max(1).min(max_nav) }
    pub fn work_need_adaptive_filter(&self)->bool{
        self.adaptive_sampling.need_filter(self.get_rendered_sample()) }
    pub fn work_adaptive_threshold(&self)->f32{
        if !self.use_progressive_noise_floor { self.adaptive_sampling.threshold }
        else { self.state.adaptive_sampling_threshold
            .max(self.adaptive_sampling.threshold) } }
    /// (need_denoise, delayed, ready_to_display)
    pub fn work_need_denoise(&self)->(bool,bool,bool){
        if !self.denoiser_params.use_ { return (false,false,true); }
        if self.tile_manager.multiple_tiles { return (false,false,true); }
        if self.done() { return (true,false,true); }
        if self.background { return (false,false,true); }
        if self.is_denoiser_interactive() { return (true,false,true); }
        let finished=if self.state.resolution_divider==self.pixel_size
            {self.state.num_rendered_samples}else{1};
        if finished==self.denoiser_params.start_sample||finished==self.num_samples {
            return (true,false,true); }
        if finished<self.denoiser_params.start_sample {
            return (false,false,false); }
        let delayed=self.path_trace_time.get_wall()>4.0&&finished>=20
            &&(self.now-self.state.last_display_update_time)<1.0;
        (!delayed,delayed,true) }
    pub fn work_need_update_display(&self,denoiser_delayed:bool)->bool{
        if self.headless||denoiser_delayed { return false; }
        if !self.adaptive_sampling.use_ { return true; }
        if self.done()||self.state.last_display_update_sample==-1 { return true; }
        let interval=self.guess_interval_for_samples(
            self.state.last_display_update_sample);
        (self.now-self.state.last_display_update_time)>interval }
    pub fn work_need_rebalance(&mut self)->bool{
        if !self.need_schedule_rebalance_works { return false; }
        if self.state.resolution_divider!=self.pixel_size { return false; }
        if self.state.num_rendered_samples==0 {
            self.state.need_rebalance_at_next_work=true; return false; }
        if self.state.need_rebalance_at_next_work {
            self.state.need_rebalance_at_next_work=false; return true; }
        if self.state.last_rebalance_changed { return true; }
        (self.now-self.state.last_rebalance_time)>1.0 }
    fn update_start_resolution_divider(&mut self){
        if self.is_denoiser_interactive() { self.start_resolution_divider=1; return; }
        if self.default_start_resolution_divider==0 { return; }
        let long_axis=self.buffer_params.width.max(self.buffer_params.height);
        let max_for_size=long_axis/128;
        if self.start_resolution_divider==0 {
            self.start_resolution_divider=
                self.default_start_resolution_divider.min(max_for_size); return; }
        if self.first_path_trace_per_sample==0.0 { return; }
        let desired=self.guess_navigation_interval();
        let actual=self.first_path_trace_per_sample+self.first_denoise_time
            +self.first_display_update_time;
        let divider=self.calculate_resolution_divider_for_time(desired*1.4,actual);
        self.start_resolution_divider=divider.min(max_for_size); }
    pub fn guess_navigation_interval(&self)->f64{
        if self.is_denoise_active_during_update(){1.0/12.0}else{1.0/30.0} }
    pub fn is_denoise_active_during_update(&self)->bool{
        self.denoiser_params.use_&&self.denoiser_params.start_sample<=1 }
    fn check_time_limit_reached(&mut self){
        if self.time_limit==0.0||self.state.start_render_time==0.0 { return; }
        if self.now-self.state.start_render_time<self.time_limit { return; }
        self.state.time_limit_reached=true; self.state.end_render_time=self.now; }
    pub fn calculate_resolution_divider_for_time(&self,desired:f64,actual:f64)->i32{
        let ratio=actual/desired;
        let nav=self.get_num_samples_during_navigation(ratio.ceil() as i32);
        (nav as f64*ratio).sqrt().ceil() as i32 }
}
pub fn calculate_resolution_divider_for_resolution(mut w:i32,mut h:i32,res:i32)->i32{
    if res==i32::MAX { return 1; }
    let mut d=1;
    while w as i64*h as i64>res as i64*res as i64 {
        w=(w/2).max(1); h=(h/2).max(1); d<<=1; } d }
pub fn calculate_resolution_for_divider(w:i32,h:i32,divider:i32)->i32{
    ((w as f64*h as f64).sqrt().round() as i32)/divider.max(1) }
#[cfg(test)] mod tests { use super::*;
  fn sched()->RenderScheduler{ let mut s=RenderScheduler::new(false,true,1,false,
      TileManager::default());
    s.set_sample_params(8,false,0,0); s.reset(BufferParams{width:64,height:64}); s }
  #[test] fn subset_params(){ let mut s=sched(); s.set_sample_params(100,true,10,20);
    assert_eq!(s.get_sample_offset(),10); assert_eq!(s.get_num_samples(),20); }
  #[test] fn first_work_one_sample_then_done(){ let mut s=sched();
    let w=s.get_render_work(); assert_eq!(w.path_trace_num_samples,1);
    assert!(w.init_render_buffers);
    let mut guard=0; while !s.done()&&guard<100{ s.get_render_work(); guard+=1; }
    assert!(s.done()); let w=s.get_render_work(); assert!(w.tile_write); }
  #[test] fn round_pow2(){ assert_eq!(round_num_samples_to_power_of_2(1),1);
    assert_eq!(round_num_samples_to_power_of_2(12),16);
    assert_eq!(round_num_samples_to_power_of_2(10),8); }
  #[test] fn cancel_reschedule(){ let mut s=sched(); let mut w=s.get_render_work();
    s.render_work_reschedule_on_cancel(&mut w);
    assert_eq!(w.path_trace_num_samples,0); assert!(w.full_write); }
  #[test] fn report_mentions_mode(){ assert!(sched().full_report().contains("Background")); } }
