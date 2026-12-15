//! Rust port of upstream Blender file `intern/cycles/integrator/pass_accessor_gpu.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor_gpu.cpp";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial: device queue/kernel arguments are recording stand-ins";

// GPU pass accessor implementation: builds film-convert arguments and enqueues
// the float and/or half kernel depending on which destination pointers exist.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassFamily { Depth, Mist, VolumeMajorant, SampleCount, Float, LightPath,
    Rgbe, Float3, Motion, Cryptomatte, ShadowCatcher, ShadowCatcherMatteWithShadow,
    Combined, Float4 }
impl PassFamily { pub fn kernel_index(&self)->i32{ (*self as i32)*2 } }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelFilmConvert { pub pass_offset:i32, pub exposure:f32, pub num_samples:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub window_x:i32, pub window_y:i32, pub window_width:i32,
    pub window_height:i32, pub stride:i32, pub pass_stride:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Destination { pub d_pixels:u64, pub d_pixels_half_rgba:u64,
    pub offset:i32, pub pixel_offset:i32, pub stride:i32 }
/// Argument block as passed to the device kernel (own-word field names).
#[derive(Clone,Copy,Debug)]
pub struct FilmConvertArgs { pub convert:KernelFilmConvert, pub dst:u64, pub src:u64,
    pub work_size:i32, pub window_width:i32, pub src_offset:i32, pub src_stride:i32,
    pub pixel_offset:i32, pub dst_offset:i32, pub dst_stride:i32 }
#[derive(Default,Debug)]
pub struct DeviceQueue { pub enqueued:Vec<(i32,FilmConvertArgs)>,
    pub execution_initialized:bool, pub synchronized:bool }
impl DeviceQueue {
    pub fn init_execution(&mut self){ self.execution_initialized=true; }
    pub fn enqueue(&mut self,kernel:i32,args:FilmConvertArgs){
        self.enqueued.push((kernel,args)); }
    pub fn synchronize(&mut self){ self.synchronized=true; } }

pub struct PassAccessorGpu { pub queue:DeviceQueue, pub pass_offset:i32,
    pub exposure:f32, pub num_samples:i32 }
impl PassAccessorGpu {
    pub fn new(pass_offset:i32,exposure:f32,num_samples:i32)->Self{
        Self{queue:DeviceQueue::default(),pass_offset,exposure,num_samples} }
    pub fn run_film_convert_kernels(&mut self,kernel:i32,src_device_ptr:u64,
            params:&BufferParams,dst:&Destination){
        let convert=KernelFilmConvert{pass_offset:self.pass_offset,
            exposure:self.exposure,num_samples:self.num_samples};
        let work_size=params.window_width*params.window_height;
        if work_size==0 { return; }
        let dst_stride=if dst.stride!=0{dst.stride}else{params.window_width};
        let offset=params.window_x*params.pass_stride
                 + params.window_y*params.stride*params.pass_stride;
        self.queue.init_execution();
        if dst.d_pixels!=0 {
            debug_assert_eq!(dst.stride,0,
                "custom stride for float destination is not implemented");
            self.queue.enqueue(kernel,FilmConvertArgs{convert,dst:dst.d_pixels,
                src:src_device_ptr,work_size,window_width:params.window_width,
                src_offset:offset,src_stride:params.stride,
                pixel_offset:dst.pixel_offset,dst_offset:dst.offset,dst_stride});
        }
        if dst.d_pixels_half_rgba!=0 {
            // Half-float kernel id directly follows the float one; it takes no
            // pixel_offset argument.
            self.queue.enqueue(kernel+1,FilmConvertArgs{convert,
                dst:dst.d_pixels_half_rgba,src:src_device_ptr,work_size,
                window_width:params.window_width,src_offset:offset,
                src_stride:params.stride,pixel_offset:0,dst_offset:dst.offset,
                dst_stride});
        }
        self.queue.synchronize();
    }
    pub fn get_pass(&mut self,family:PassFamily,src:u64,p:&BufferParams,d:&Destination){
        self.run_film_convert_kernels(family.kernel_index(),src,p,d) }
    pub fn get_pass_depth(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Depth,s,p,d) }
    pub fn get_pass_mist(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Mist,s,p,d) }
    pub fn get_pass_volume_majorant(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::VolumeMajorant,s,p,d) }
    pub fn get_pass_sample_count(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::SampleCount,s,p,d) }
    pub fn get_pass_float(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Float,s,p,d) }
    pub fn get_pass_light_path(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::LightPath,s,p,d) }
    pub fn get_pass_rgbe(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Rgbe,s,p,d) }
    pub fn get_pass_float3(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Float3,s,p,d) }
    pub fn get_pass_motion(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Motion,s,p,d) }
    pub fn get_pass_cryptomatte(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Cryptomatte,s,p,d) }
    pub fn get_pass_shadow_catcher(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::ShadowCatcher,s,p,d) }
    pub fn get_pass_shadow_catcher_matte_with_shadow(&mut self,s:u64,
            p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::ShadowCatcherMatteWithShadow,s,p,d) }
    pub fn get_pass_combined(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Combined,s,p,d) }
    pub fn get_pass_float4(&mut self,s:u64,p:&BufferParams,d:&Destination){
        self.get_pass(PassFamily::Float4,s,p,d) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn both_destinations_enqueue(){ let mut a=PassAccessorGpu::new(0,1.0,8);
    let p=BufferParams{window_width:4,window_height:2,stride:4,pass_stride:8,..Default::default()};
    let d=Destination{d_pixels:16,d_pixels_half_rgba:32,..Default::default()};
    a.get_pass_combined(64,&p,&d);
    assert_eq!(a.queue.enqueued.len(),2);
    assert_eq!(a.queue.enqueued[1].0,a.queue.enqueued[0].0+1);
    assert_eq!(a.queue.enqueued[0].1.work_size,8); assert!(a.queue.synchronized); }
  #[test] fn empty_window_noop(){ let mut a=PassAccessorGpu::new(0,1.0,1);
    a.get_pass_depth(1,&BufferParams::default(),
        &Destination{d_pixels:1,..Default::default()});
    assert!(a.queue.enqueued.is_empty()); } }
