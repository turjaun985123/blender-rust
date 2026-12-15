//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work.cpp";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: Film/DeviceScene/display pass lookup are stand-ins";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeviceType { Cpu, Gpu, Dummy }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WorkKind { Cpu, Gpu }
pub fn create_kind(d:DeviceType)->Option<WorkKind>{ match d{
    DeviceType::Cpu=>Some(WorkKind::Cpu), DeviceType::Dummy=>None,
    DeviceType::Gpu=>Some(WorkKind::Gpu) } }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub window_x:i32, pub window_y:i32, pub offset:i32, pub stride:i32,
    pub pass_stride:i32 }
#[derive(Clone,Debug,Default)]
pub struct RenderBuffers { pub params:BufferParams, pub buffer:Vec<f32> }
pub const PASS_NONE:i32=0; pub const PASS_UNUSED:i32=-1;
#[derive(Clone,Copy,Debug,Default)]
pub struct PassAccessInfo { pub ty:i32, pub mode:PassMode, pub offset:i32,
    pub use_sample_count:bool, pub use_approximate_shadow_catcher:bool,
    pub use_approximate_shadow_catcher_background:bool, pub show_active_pixels:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct Destination { pub num_components:i32, pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Source { pub num_components:i32, pub offset:i32 }
/// Film/display configuration needed for display pass access.
#[derive(Clone,Copy,Debug,Default)]
pub struct DisplayConfig { pub display_pass_type:i32, pub display_pass_present:bool,
    pub noisy_offset:i32, pub denoised_offset:i32,
    pub use_approximate_shadow_catcher:bool, pub transparent_background:bool,
    pub show_active_pixels:bool }

pub struct PathTraceWorkBase { pub buffers:RenderBuffers,
    pub effective_big_tile_params:BufferParams, pub effective_buffer_params:BufferParams,
    pub effective_denoised_big_tile_params:BufferParams,
    pub effective_denoised_buffer_params:BufferParams, pub cancel_requested:bool,
    pub device_copies_from:usize, pub device_copies_to:usize }
impl PathTraceWorkBase {
    pub fn new()->Self{ Self{buffers:RenderBuffers::default(),
        effective_big_tile_params:BufferParams::default(),
        effective_buffer_params:BufferParams::default(),
        effective_denoised_big_tile_params:BufferParams::default(),
        effective_denoised_buffer_params:BufferParams::default(),
        cancel_requested:false,device_copies_from:0,device_copies_to:0} }
    pub fn set_effective_buffer_params(&mut self,big:BufferParams,eff:BufferParams,
            denoised_big:BufferParams,denoised_eff:BufferParams){
        self.effective_big_tile_params=big; self.effective_buffer_params=eff;
        self.effective_denoised_big_tile_params=denoised_big;
        self.effective_denoised_buffer_params=denoised_eff; }
    pub fn has_multiple_works(&self)->bool{
        !(self.effective_big_tile_params.width==self.effective_buffer_params.width
          && self.effective_big_tile_params.height==self.effective_buffer_params.height
          && self.effective_big_tile_params.full_x==self.effective_buffer_params.full_x
          && self.effective_big_tile_params.full_y==self.effective_buffer_params.full_y) }
    fn slice_floats(&self)->(usize,usize){ // (offset_in_floats, data_floats)
        let p=&self.effective_buffer_params;
        let row=p.width as usize*p.pass_stride as usize;
        let off_y=(p.full_y-self.effective_big_tile_params.full_y) as usize;
        (off_y*row,row*p.height as usize) }
    pub fn copy_to_render_buffers(&mut self,dst:&mut RenderBuffers){
        self.device_copies_from+=1; // copy_render_buffers_from_device()
        let (off,n)=self.slice_floats();
        for i in 0..n { if i<self.buffers.buffer.len() && off+i<dst.buffer.len() {
            dst.buffer[off+i]=self.buffers.buffer[i]; } } }
    pub fn copy_from_render_buffers(&mut self,src:&RenderBuffers){
        let (off,n)=self.slice_floats();
        for i in 0..n { if off+i<src.buffer.len() && i<self.buffers.buffer.len() {
            self.buffers.buffer[i]=src.buffer[off+i]; } }
        self.device_copies_to+=1; }
    /// Only denoised passes are copied; offset is in pixels of the denoised size.
    pub fn copy_from_denoised_render_buffers(&mut self,src:&RenderBuffers,
            denoised_pass_offsets:&[i32]){
        let p=self.effective_denoised_buffer_params;
        let off_y=(p.full_y-self.effective_denoised_big_tile_params.full_y) as usize;
        let pixel_off=off_y*p.width as usize;
        let pixels=(p.width*p.height).max(0) as usize;
        for &po in denoised_pass_offsets { if po<0 { continue; }
            for i in 0..pixels {
                let s=(pixel_off+i)*p.pass_stride as usize+po as usize;
                let d=i*p.pass_stride as usize+po as usize;
                if s<src.buffer.len() && d<self.buffers.buffer.len() {
                    self.buffers.buffer[d]=src.buffer[s]; } } }
        self.device_copies_to+=1; }
    pub fn slice_destination(&self,mut dst:Destination)->Destination{
        let off_y=(self.effective_buffer_params.full_y
            +self.effective_buffer_params.window_y)
            -(self.effective_big_tile_params.full_y
              +self.effective_big_tile_params.window_y);
        dst.offset+=off_y*self.effective_buffer_params.width; dst }
    pub fn slice_source(&self,mut src:Source)->Source{
        let off_y=self.effective_buffer_params.full_y
                 -self.effective_big_tile_params.full_y;
        src.offset+=off_y*self.effective_buffer_params.width; src }
    pub fn get_display_pass_access_info(&self,cfg:&DisplayConfig,
            pass_mode:PassMode)->PassAccessInfo{
        if !cfg.display_pass_present { return PassAccessInfo::default(); }
        let mut info=PassAccessInfo{ty:cfg.display_pass_type,offset:PASS_UNUSED,
            use_sample_count:true,..Default::default()};
        if pass_mode==PassMode::Denoised { info.mode=PassMode::Denoised;
            info.offset=cfg.denoised_offset; }
        if info.offset==PASS_UNUSED { info.mode=PassMode::Noisy;
            info.offset=cfg.noisy_offset; }
        info.use_approximate_shadow_catcher=cfg.use_approximate_shadow_catcher;
        info.use_approximate_shadow_catcher_background=
            cfg.use_approximate_shadow_catcher && !cfg.transparent_background;
        if info.mode==PassMode::Denoised
            && (self.effective_denoised_buffer_params.width
                    !=self.effective_buffer_params.width
                || self.effective_denoised_buffer_params.height
                    !=self.effective_buffer_params.height) {
            // Upscaled denoised result: sample-count filtering would be wrong.
            info.use_sample_count=false;
            info.use_approximate_shadow_catcher_background=false; }
        info.show_active_pixels=cfg.show_active_pixels; info }
    pub fn get_display_destination_template(&self,texture_size:(i32,i32),
            mode:PassMode,num_components:i32)->Destination{
        let (big,eff)=if mode==PassMode::Denoised
            {(self.effective_denoised_big_tile_params,
              self.effective_denoised_buffer_params)}
            else {(self.effective_big_tile_params,self.effective_buffer_params)};
        let tx=eff.full_x-big.full_x+eff.window_x-big.window_x;
        let ty=eff.full_y-big.full_y+eff.window_y-big.window_y;
        Destination{num_components,offset:ty*texture_size.0+tx,stride:texture_size.0} }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn slice_copy_offset(){ let mut w=PathTraceWorkBase::new();
    let p=BufferParams{width:2,height:1,full_y:1,pass_stride:1,..Default::default()};
    w.set_effective_buffer_params(BufferParams{width:2,height:2,..Default::default()},
        p,p,p); w.buffers.buffer=vec![7.0,8.0];
    let mut dst=RenderBuffers{buffer:vec![0.0;4],..Default::default()};
    w.copy_to_render_buffers(&mut dst); assert_eq!(dst.buffer,vec![0.0,0.0,7.0,8.0]);
    assert!(w.has_multiple_works()); }
  #[test] fn denoised_fallback_noisy(){ let w=PathTraceWorkBase::new();
    let cfg=DisplayConfig{display_pass_type:3,display_pass_present:true,
      noisy_offset:5,denoised_offset:PASS_UNUSED,..Default::default()};
    let i=w.get_display_pass_access_info(&cfg,PassMode::Denoised);
    assert_eq!(i.mode,PassMode::Noisy); assert_eq!(i.offset,5); } }
