//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work_cpu.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work_cpu.cpp";
pub const ORIGINAL_LINES: u32 = 470;
pub const STATUS: &str = "written-partial: TBB/OpenPGL/CPU kernels are closures and stand-ins";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub offset:i32, pub stride:i32, pub pass_stride:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug)]
pub struct RenderStatistics { pub occupancy:f32 }
/// Kernel entry points used by the CPU pipeline (closures in tests).
pub trait CpuKernels {
    fn integrator_init_from_camera(&mut self,tile:&KernelWorkTile,buf:&mut [f32])->bool;
    fn integrator_init_from_bake(&mut self,tile:&KernelWorkTile,buf:&mut [f32])->bool;
    fn integrator_megakernel(&mut self,shadow_catcher:bool,buf:&mut [f32]);
    fn adaptive_convergence_check(&mut self,x:i32,y:i32,threshold:f32,reset:bool,
                                  buf:&mut [f32])->bool; // true = converged
    fn adaptive_filter_x(&mut self,y:i32,buf:&mut [f32]);
    fn adaptive_filter_y(&mut self,x:i32,buf:&mut [f32]);
    fn cryptomatte_postprocess(&mut self,pixel_index:i32,buf:&mut [f32]);
    fn volume_guiding_filter_x(&mut self,y:i32,x:i32,buf:&mut [f32]);
    fn volume_guiding_filter_y(&mut self,x:i32,buf:&mut [f32]);
}
pub struct PathTraceWorkCpu { pub cpu_threads:i32, pub params:BufferParams,
    pub denoised_params:BufferParams, pub buffer:Vec<f32>,
    pub cancel_requested:bool, pub profiler_active:bool,
    pub has_bake:bool, pub has_shadow_catcher:bool, pub train_guiding:bool,
    pub exposure:f32, pub display_pass_present:bool,
    pub guiding_segments_pushed:usize, pub execution_initialized:bool }
impl PathTraceWorkCpu {
    pub fn new(cpu_threads:i32,params:BufferParams)->Self{
        Self{cpu_threads,params,denoised_params:params,
            buffer:vec![0.0;(params.width.max(0)*params.height.max(0)
                *params.pass_stride.max(0)) as usize],
            cancel_requested:false,profiler_active:false,has_bake:false,
            has_shadow_catcher:false,train_guiding:false,exposure:1.0,
            display_pass_present:true,guiding_segments_pushed:0,
            execution_initialized:false} }
    pub fn init_execution(&mut self){ self.execution_initialized=true; }
    pub fn deinit_execution(&mut self){ self.execution_initialized=false; }
    pub fn render_samples<K:CpuKernels>(&mut self,k:&mut K,
            stats:&mut RenderStatistics,start_sample:i32,samples_num:i32,
            sample_offset:i32){
        let (w,h)=(self.params.width as i64,self.params.height as i64);
        // Parallel-for over pixels in the original (TBB arena sized to the
        // device thread count); sequential here with identical tile setup.
        for index in 0..w*h {
            if self.cancel_requested { break; }
            let y=(index/w) as i32; let x=(index-y as i64*w) as i32;
            let tile=KernelWorkTile{ x:self.params.full_x+x, y:self.params.full_y+y,
                w:1,h:1,start_sample,num_samples:1,sample_offset,
                offset:self.params.offset,stride:self.params.stride };
            self.render_samples_full_pipeline(k,&tile,samples_num);
        }
        stats.occupancy=1.0; }
    pub fn render_samples_full_pipeline<K:CpuKernels>(&mut self,k:&mut K,
            work_tile:&KernelWorkTile,samples_num:i32){
        let mut tile=*work_tile;
        for _ in 0..samples_num {
            if self.cancel_requested { break; }
            let ok=if self.has_bake {
                    k.integrator_init_from_bake(&tile,&mut self.buffer) }
                else { k.integrator_init_from_camera(&tile,&mut self.buffer) };
            if !ok { break; }
            k.integrator_megakernel(false,&mut self.buffer);
            if self.train_guiding { self.guiding_push_sample_data(); }
            if self.has_shadow_catcher {
                // Shadow-catcher state runs without guiding training.
                let train=self.train_guiding; self.train_guiding=false;
                k.integrator_megakernel(true,&mut self.buffer);
                self.train_guiding=train; }
            tile.start_sample+=1;
        } }
    fn guiding_push_sample_data(&mut self){ self.guiding_segments_pushed+=1; }
    /// Map display texture, film-convert into it, unmap. Returns false when
    /// mapping fails or there is no display pass.
    pub fn copy_to_display<F>(&mut self,pass_mode:PassMode,num_samples:i32,
            mapped:Option<&mut [[u16;4]]>,mut convert:F)->bool
        where F:FnMut(&[f32],&BufferParams,f32,i32,&mut [[u16;4]]){
        let mapped=match mapped{ Some(m)=>m, None=>return false };
        if !self.display_pass_present { return false; }
        let params=if pass_mode==PassMode::Denoised{self.denoised_params}
                   else{self.params};
        convert(&self.buffer,&params,self.exposure,num_samples,mapped); true }
    pub fn destroy_gpu_resources(&mut self) {}
    pub fn copy_render_buffers_from_device(&mut self)->bool{ true }
    pub fn copy_render_buffers_to_device(&mut self)->bool{ true }
    pub fn zero_render_buffers(&mut self)->bool{
        for v in &mut self.buffer{ *v=0.0; } true }
    /// Convergence check + x-filter per row, then y-filter if any pixel active.
    pub fn adaptive_sampling_converge_filter_count_active<K:CpuKernels>(
            &mut self,k:&mut K,threshold:f32,reset:bool)->i32{
        let p=self.params; let mut num_active=0u32;
        for y in p.full_y..p.full_y+p.height {
            let mut row_converged=true; let mut row_active=0u32;
            for x in 0..p.width {
                if !k.adaptive_convergence_check(p.full_x+x,y,threshold,reset,
                        &mut self.buffer) {
                    row_active+=1; row_converged=false; } }
            num_active+=row_active;
            if !row_converged { k.adaptive_filter_x(y,&mut self.buffer); }
        }
        if num_active>0 {
            for x in p.full_x..p.full_x+p.width {
                k.adaptive_filter_y(x,&mut self.buffer); } }
        num_active as i32 }
    pub fn cryptomatte_postproces<K:CpuKernels>(&mut self,k:&mut K){
        let mut idx=0;
        for _y in 0..self.params.height { for _x in 0..self.params.width {
            k.cryptomatte_postprocess(idx,&mut self.buffer); idx+=1; } } }
    pub fn denoise_volume_guiding_buffers<K:CpuKernels>(&mut self,k:&mut K){
        let p=self.params;
        for y in p.full_y..p.full_y+p.height {
            for x in p.full_x..p.full_x+p.width {
                k.volume_guiding_filter_x(y,x,&mut self.buffer); } }
        for x in p.full_x..p.full_x+p.width {
            k.volume_guiding_filter_y(x,&mut self.buffer); } }
    pub fn guiding_init_kernel_globals(&mut self,field_present:bool,train:bool,
            transparent_max_bounce:i32,max_bounce:i32)->i32{
        self.train_guiding=train;
        if train { transparent_max_bounce+max_bounce+3 }
        else if field_present { 0 } else { 0 } }
}
#[cfg(test)] mod tests { use super::*;
  #[derive(Default)] struct Fake{ mega:usize, inits:usize }
  impl CpuKernels for Fake{
    fn integrator_init_from_camera(&mut self,_:&KernelWorkTile,_:&mut [f32])->bool{
        self.inits+=1; true }
    fn integrator_init_from_bake(&mut self,_:&KernelWorkTile,_:&mut [f32])->bool{ true }
    fn integrator_megakernel(&mut self,_:bool,b:&mut [f32]){ self.mega+=1;
        if !b.is_empty(){ b[0]+=1.0; } }
    fn adaptive_convergence_check(&mut self,x:i32,_:i32,_:f32,_:bool,_:&mut [f32])->bool{
        x%2==0 }
    fn adaptive_filter_x(&mut self,_:i32,_:&mut [f32]){}
    fn adaptive_filter_y(&mut self,_:i32,_:&mut [f32]){}
    fn cryptomatte_postprocess(&mut self,_:i32,_:&mut [f32]){}
    fn volume_guiding_filter_x(&mut self,_:i32,_:i32,_:&mut [f32]){}
    fn volume_guiding_filter_y(&mut self,_:i32,_:&mut [f32]){} }
  fn params()->BufferParams{ BufferParams{width:2,height:2,stride:2,pass_stride:4,
      ..Default::default()} }
  #[test] fn renders_each_pixel_sample(){ let mut w=PathTraceWorkCpu::new(2,params());
    let mut k=Fake::default(); let mut s=RenderStatistics{occupancy:0.0};
    w.render_samples(&mut k,&mut s,0,3,0);
    assert_eq!(k.inits,12); assert_eq!(s.occupancy,1.0); }
  #[test] fn adaptive_counts_active(){ let mut w=PathTraceWorkCpu::new(1,params());
    let mut k=Fake::default();
    assert_eq!(w.adaptive_sampling_converge_filter_count_active(&mut k,0.01,false),2); }
  #[test] fn cancel_stops(){ let mut w=PathTraceWorkCpu::new(1,params());
    w.cancel_requested=true; let mut k=Fake::default();
    let mut s=RenderStatistics{occupancy:0.0}; w.render_samples(&mut k,&mut s,0,4,0);
    assert_eq!(k.inits,0); } }
