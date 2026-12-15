//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work_gpu.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work_gpu.cpp";
pub const ORIGINAL_LINES: u32 = 1385;
pub const STATUS: &str = "written-partial: device queue/memory/interop and integrator kernels are recording stand-ins; SoA member table is summarized";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub offset:i32, pub stride:i32, pub pass_stride:i32, pub window_width:i32,
    pub window_height:i32 }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
impl KernelWorkTile { pub fn work_size(&self)->i32{ self.w*self.h*self.num_samples } }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceKernel { Reset, InitFromCamera, InitFromBake, IntersectClosest,
    ShadeSurface, ShadeSurfaceRaytrace, IntersectMnee, ShadeVolume,
    ShadeVolumeRayMarching, ShadeDedicatedLight, IntersectShadow, ShadeShadow,
    ShadeLightNee, ShadowPathMneePending, CompactMainPaths, CompactShadowPaths,
    AdaptiveFilterX, AdaptiveFilterY, CryptomattePostprocess,
    VolumeGuidingDenoise, ShadowCatcherCountSplits, Num }
pub const NUM_INTEGRATOR_KERNELS:usize=22;
#[derive(Clone,Copy,Debug,Default)]
pub struct QueueCounter { pub num_queued:[i32;NUM_INTEGRATOR_KERNELS],
    pub cache_miss:i32 }
#[derive(Default,Debug)]
pub struct DeviceQueue { pub enqueued:Vec<(DeviceKernel,i32)>,
    pub execution_initialized:bool, pub synchronized:bool, pub error:bool,
    pub concurrent_states:i32, pub sort_partitions:i32,
    pub supports_local_atomic_sort:bool }
impl DeviceQueue {
    pub fn init_execution(&mut self){ self.execution_initialized=true; }
    pub fn enqueue(&mut self,k:DeviceKernel,work:i32){ self.enqueued.push((k,work)); }
    pub fn synchronize(&mut self)->bool{ self.synchronized=true; !self.error } }
#[derive(Clone,Copy,Debug)]
pub struct RenderStatistics { pub occupancy:f32 }
/// One SoA member: (name, element size, feature bit); shadow state repeats it.
#[derive(Clone,Copy,Debug)]
pub struct StateMember { pub name:&'static str, pub size:usize, pub feature:u64 }
pub const STATE_MEMBERS:&[StateMember]=&[
    StateMember{name:"path",size:64,feature:0}, StateMember{name:"ray",size:48,feature:0},
    StateMember{name:"throughput",size:12,feature:0},
    StateMember{name:"volume_stack",size:8,feature:1},
    StateMember{name:"guiding",size:32,feature:2},
    StateMember{name:"shadow",size:40,feature:0}];
pub fn estimate_single_state_size(kernel_features:u64,volume_stack_size:i32)->usize{
    STATE_MEMBERS.iter().filter(|m|m.feature==0
        || kernel_features&(1u64<<m.feature)!=0)
        .map(|m|if m.name=="volume_stack"{m.size*volume_stack_size.max(1) as usize}
                 else{m.size}).sum() }
fn divide_up(a:i32,b:i32)->i32{ if b==0{0}else{(a+b-1)/b} }

pub struct PathTraceWorkGpu { pub queue:DeviceQueue, pub params:BufferParams,
    pub kernel_features:u64, pub volume_stack_size:i32, pub max_shaders:i32,
    pub scrambling_distance:f32, pub has_shadow_catcher:bool,
    pub max_num_paths:i32, pub min_num_active_main_paths:i32,
    pub max_active_main_path_index:i32, pub num_sort_partitions:i32,
    pub soa_features:u64, pub soa_volume_stack_size:i32, pub soa_allocations:usize,
    pub queue_counter:QueueCounter, pub queued_paths:Vec<i32>,
    pub num_queued_paths:i32, pub next_main_path_index:i32,
    pub next_shadow_path_index:i32, pub sort_counter_size:usize,
    pub partition_offsets_size:usize, pub cancel_requested:bool,
    pub interop_use_checked:bool, pub interop_use:bool,
    pub tiles_remaining:Vec<KernelWorkTile>, pub active_main_paths:i32 }
impl PathTraceWorkGpu {
    pub fn new(params:BufferParams)->Self{ Self{queue:DeviceQueue::default(),params,
        kernel_features:0,volume_stack_size:0,max_shaders:0,scrambling_distance:1.0,
        has_shadow_catcher:false,max_num_paths:0,min_num_active_main_paths:0,
        max_active_main_path_index:0,num_sort_partitions:0,soa_features:u64::MAX,
        soa_volume_stack_size:-1,soa_allocations:0,queue_counter:QueueCounter::default(),
        queued_paths:Vec::new(),num_queued_paths:0,next_main_path_index:0,
        next_shadow_path_index:0,sort_counter_size:0,partition_offsets_size:0,
        cancel_requested:false,interop_use_checked:false,interop_use:false,
        tiles_remaining:Vec::new(),active_main_paths:0} }
    pub fn alloc_integrator_soa(&mut self){
        if self.soa_features==self.kernel_features
            && self.soa_volume_stack_size==self.volume_stack_size { return; }
        self.soa_features=self.kernel_features;
        self.soa_volume_stack_size=self.volume_stack_size;
        self.soa_allocations=0;
        let single=estimate_single_state_size(self.kernel_features,
                                              self.volume_stack_size);
        self.max_num_paths=self.queue.concurrent_states.max(0);
        let _=single;
        // 1:4 busy:total ratio keeps the device occupied.
        self.min_num_active_main_paths=self.max_num_paths/4;
        self.soa_allocations=STATE_MEMBERS.iter()
            .filter(|m|m.feature==0||self.kernel_features&(1u64<<m.feature)!=0).count()*2; }
    pub fn alloc_integrator_queue(&mut self){
        if self.queued_paths.len()!=self.max_num_paths.max(0) as usize {
            self.queued_paths=vec![0;self.max_num_paths.max(0) as usize]; } }
    pub fn alloc_integrator_sorting(&mut self){
        self.num_sort_partitions=self.queue.sort_partitions.max(1);
        if self.num_sort_partitions>1 && self.queue.supports_local_atomic_sort {
            self.partition_offsets_size=
                ((self.max_shaders+1)*self.num_sort_partitions) as usize;
        } else {
            self.sort_counter_size=
                (self.max_shaders*self.num_sort_partitions).max(0) as usize; } }
    pub fn alloc_integrator_path_split(&mut self){
        self.next_shadow_path_index=0; self.next_main_path_index=0; }
    pub fn alloc_work_memory(&mut self){ self.alloc_integrator_soa();
        self.alloc_integrator_queue(); self.alloc_integrator_sorting();
        self.alloc_integrator_path_split(); }
    pub fn init_execution(&mut self){ self.queue.init_execution(); }
    pub fn update_queue_counter_and_cache(&mut self)->bool{
        if !self.queue.synchronize() { return false; }
        if self.queue_counter.cache_miss!=0 {
            self.queue_counter.cache_miss=0; } // image cache reload would run here
        true }
    pub fn get_most_queued_kernel(&self)->DeviceKernel{
        let mut best=DeviceKernel::Num; let mut best_n=0;
        for i in 0..NUM_INTEGRATOR_KERNELS {
            if i==DeviceKernel::ShadowPathMneePending as usize { continue; }
            if self.queue_counter.num_queued[i]>best_n {
                best_n=self.queue_counter.num_queued[i];
                best=kernel_from_index(i); } }
        best }
    pub fn enqueue_reset(&mut self){
        self.queue.enqueue(DeviceKernel::Reset,self.max_num_paths);
        self.queue_counter=QueueCounter::default();
        self.max_active_main_path_index=0; self.active_main_paths=0; }
    /// Schedule more tiles while active paths are below the busy threshold.
    /// Returns (enqueued_anything, finished).
    pub fn enqueue_work_tiles(&mut self)->(bool,bool){
        if self.tiles_remaining.is_empty() {
            return (false,self.active_main_paths==0
                && self.get_most_queued_kernel()==DeviceKernel::Num); }
        if self.active_main_paths>=self.min_num_active_main_paths
            && self.max_active_main_path_index>0 { return (false,false); }
        let mut enqueued=false;
        while let Some(tile)=self.tiles_remaining.first().copied() {
            if self.max_active_main_path_index+tile.work_size()>self.max_num_paths
                && enqueued { break; }
            self.tiles_remaining.remove(0);
            self.queue.enqueue(DeviceKernel::InitFromCamera,tile.work_size());
            self.max_active_main_path_index+=tile.work_size();
            self.active_main_paths+=tile.work_size(); enqueued=true;
            if self.active_main_paths>=self.min_num_active_main_paths { break; }
        }
        (enqueued,false) }
    pub fn enqueue_path_iteration(&mut self)->bool{
        let kernel=self.get_most_queued_kernel();
        if kernel==DeviceKernel::Num { return false; }
        let limit=self.kernel_max_active_main_path_index(kernel);
        self.enqueue_path_iteration_kernel(kernel,limit); true }
    pub fn enqueue_path_iteration_kernel(&mut self,kernel:DeviceKernel,limit:i32){
        if Self::kernel_uses_sorting(kernel) && self.num_sort_partitions>0 {
            self.compute_sorted_queued_paths(kernel,limit); }
        else { self.compute_queued_paths(kernel); }
        self.queue.enqueue(kernel,limit); }
    pub fn compute_queued_paths(&mut self,kernel:DeviceKernel){
        self.num_queued_paths=self.queue_counter.num_queued[kernel as usize]; }
    pub fn compute_sorted_queued_paths(&mut self,kernel:DeviceKernel,limit:i32){
        self.compute_queued_paths(kernel);
        self.num_queued_paths=self.num_queued_paths.min(limit); }
    pub fn compact_main_paths(&mut self,num_active:i32){
        self.queue.enqueue(DeviceKernel::CompactMainPaths,num_active);
        self.max_active_main_path_index=num_active; }
    pub fn compact_shadow_paths(&mut self,force:bool){
        if force || self.next_shadow_path_index>0 {
            self.queue.enqueue(DeviceKernel::CompactShadowPaths,
                               self.next_shadow_path_index); } }
    pub fn num_active_main_paths_paths(&self)->i32{ self.active_main_paths }
    pub fn render_samples(&mut self,stats:&mut RenderStatistics,
            tiles:Vec<KernelWorkTile>){
        // Tile scheduler cap is max paths / 8 for greedy multi-tile filling.
        let _tile_state_cap=self.max_num_paths/8;
        self.tiles_remaining=tiles; self.enqueue_reset();
        let mut iterations=0u64; let mut busy_accum=0u64;
        loop {
            let (enqueued,finished)=self.enqueue_work_tiles();
            if enqueued && !self.update_queue_counter_and_cache() { break; }
            if self.cancel_requested { break; }
            if finished { break; }
            if self.enqueue_path_iteration()
                && !self.update_queue_counter_and_cache() { break; }
            if self.cancel_requested { break; }
            busy_accum+=self.num_active_main_paths_paths().max(0) as u64;
            iterations+=1;
            if iterations>1_000_000 { break; } // safety, kernels drain in reality
            // Stand-in drain: queued work completes each iteration.
            self.queue_counter.num_queued=[0;NUM_INTEGRATOR_KERNELS];
            if self.tiles_remaining.is_empty() { self.active_main_paths=0; }
        }
        stats.occupancy=if iterations>0 && self.max_num_paths>0
            { busy_accum as f32/iterations as f32/self.max_num_paths as f32 }
            else { 0.0 }; }
    pub fn should_use_graphics_interop(&mut self,device_supports:bool,
            display_supports:bool)->bool{
        if !self.interop_use_checked { self.interop_use_checked=true;
            self.interop_use=device_supports&&display_supports; }
        self.interop_use }
    pub fn copy_to_display_naive(&mut self,pass_mode:PassMode,num_samples:i32)->bool{
        let _=(pass_mode,num_samples);
        self.queue.enqueue(DeviceKernel::Num,0); self.queue.enqueued.pop();
        self.queue.synchronize() }
    pub fn copy_to_display_interop(&mut self,device_supports:bool,
            display_supports:bool)->bool{
        if !self.should_use_graphics_interop(device_supports,display_supports) {
            return false; }
        self.queue.synchronize() }
    pub fn destroy_gpu_resources(&mut self){ self.interop_use_checked=false;
        self.interop_use=false; }
    pub fn adaptive_sampling_convergence_check_count_active(&mut self,
            _threshold:f32,_reset:bool,active_pixels:i32)->i32{ active_pixels }
    pub fn adaptive_sampling_converge_filter_count_active(&mut self,
            threshold:f32,reset:bool,active_pixels:i32)->i32{
        let n=self.adaptive_sampling_convergence_check_count_active(
            threshold,reset,active_pixels);
        if n>0 { self.enqueue_adaptive_sampling_filter_x();
                 self.enqueue_adaptive_sampling_filter_y(); }
        n }
    pub fn enqueue_adaptive_sampling_filter_x(&mut self){
        self.queue.enqueue(DeviceKernel::AdaptiveFilterX,self.params.height); }
    pub fn enqueue_adaptive_sampling_filter_y(&mut self){
        self.queue.enqueue(DeviceKernel::AdaptiveFilterY,self.params.width); }
    pub fn cryptomatte_postproces(&mut self){
        self.queue.enqueue(DeviceKernel::CryptomattePostprocess,
                           self.params.width*self.params.height); }
    pub fn denoise_volume_guiding_buffers(&mut self){
        self.queue.enqueue(DeviceKernel::VolumeGuidingDenoise,
                           self.params.width*self.params.height); }
    pub fn copy_render_buffers_from_device(&mut self)->bool{
        self.queue.synchronize() }
    pub fn copy_render_buffers_to_device(&mut self)->bool{ self.queue.synchronize() }
    pub fn zero_render_buffers(&mut self)->bool{ self.queue.synchronize() }
    pub fn has_shadow_catcher(&self)->bool{ self.has_shadow_catcher }
    pub fn shadow_catcher_count_possible_splits(&mut self)->i32{
        if self.max_active_main_path_index==0 || !self.has_shadow_catcher {
            return 0; }
        self.queue.enqueue(DeviceKernel::ShadowCatcherCountSplits,
                           self.max_active_main_path_index);
        self.num_queued_paths }
    pub fn kernel_uses_sorting(k:DeviceKernel)->bool{
        matches!(k,DeviceKernel::ShadeSurface|DeviceKernel::ShadeSurfaceRaytrace) }
    pub fn kernel_creates_shadow_paths(k:DeviceKernel)->bool{ matches!(k,
        DeviceKernel::ShadeSurface|DeviceKernel::ShadeSurfaceRaytrace
        |DeviceKernel::IntersectMnee|DeviceKernel::ShadeVolume
        |DeviceKernel::ShadeVolumeRayMarching|DeviceKernel::ShadeDedicatedLight) }
    pub fn kernel_creates_ao_paths(&self,k:DeviceKernel)->bool{
        self.kernel_features&(1<<3)!=0 && Self::kernel_uses_sorting(k) }
    pub fn kernel_is_shadow_path(k:DeviceKernel)->bool{ matches!(k,
        DeviceKernel::IntersectShadow|DeviceKernel::ShadeShadow
        |DeviceKernel::ShadeLightNee) }
    pub fn kernel_max_active_main_path_index(&self,k:DeviceKernel)->i32{
        if Self::kernel_is_shadow_path(k){self.next_shadow_path_index}
        else{self.max_active_main_path_index} }
    pub fn sort_partition_divisor(&self)->i32{
        divide_up(self.max_num_paths,self.num_sort_partitions.max(1)) }
}
pub fn kernel_from_index(i:usize)->DeviceKernel{ match i{
    0=>DeviceKernel::Reset,1=>DeviceKernel::InitFromCamera,
    2=>DeviceKernel::InitFromBake,3=>DeviceKernel::IntersectClosest,
    4=>DeviceKernel::ShadeSurface,5=>DeviceKernel::ShadeSurfaceRaytrace,
    6=>DeviceKernel::IntersectMnee,7=>DeviceKernel::ShadeVolume,
    8=>DeviceKernel::ShadeVolumeRayMarching,9=>DeviceKernel::ShadeDedicatedLight,
    10=>DeviceKernel::IntersectShadow,11=>DeviceKernel::ShadeShadow,
    12=>DeviceKernel::ShadeLightNee,13=>DeviceKernel::ShadowPathMneePending,
    14=>DeviceKernel::CompactMainPaths,15=>DeviceKernel::CompactShadowPaths,
    16=>DeviceKernel::AdaptiveFilterX,17=>DeviceKernel::AdaptiveFilterY,
    18=>DeviceKernel::CryptomattePostprocess,19=>DeviceKernel::VolumeGuidingDenoise,
    20=>DeviceKernel::ShadowCatcherCountSplits,_=>DeviceKernel::Num } }
#[cfg(test)] mod tests { use super::*;
  fn gpu()->PathTraceWorkGpu{ let mut g=PathTraceWorkGpu::new(
      BufferParams{width:8,height:8,..Default::default()});
    g.queue.concurrent_states=1024; g.max_shaders=16; g.queue.sort_partitions=4;
    g.alloc_work_memory(); g }
  #[test] fn alloc_sets_busy_threshold(){ let g=gpu();
    assert_eq!(g.max_num_paths,1024); assert_eq!(g.min_num_active_main_paths,256);
    assert_eq!(g.sort_counter_size,64); }
  #[test] fn most_queued_skips_sentinel(){ let mut g=gpu();
    g.queue_counter.num_queued[DeviceKernel::ShadowPathMneePending as usize]=99;
    g.queue_counter.num_queued[DeviceKernel::ShadeSurface as usize]=5;
    assert_eq!(g.get_most_queued_kernel(),DeviceKernel::ShadeSurface); }
  #[test] fn render_drains_tiles(){ let mut g=gpu();
    let mut s=RenderStatistics{occupancy:0.0};
    g.render_samples(&mut s,vec![KernelWorkTile{w:8,h:8,num_samples:1,
        ..Default::default()}]);
    assert!(g.tiles_remaining.is_empty()); } }
