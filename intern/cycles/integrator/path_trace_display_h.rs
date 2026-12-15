//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_display.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_display.h";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: DisplayDriver/graphics-interop are trait stand-ins; state logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DisplayParams { pub full_offset:(i32,i32), pub full_size:(i32,i32),
    pub size:(i32,i32) }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub full_x:i32, pub full_y:i32, pub full_width:i32,
    pub full_height:i32, pub window_x:i32, pub window_y:i32,
    pub window_width:i32, pub window_height:i32 }
impl BufferParams { pub fn display_params(&self)->DisplayParams{ DisplayParams{
    full_offset:(self.full_x+self.window_x,self.full_y+self.window_y),
    full_size:(self.full_width,self.full_height),
    size:(self.window_width,self.window_height) } } }
pub type Half4=[u16;4];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum GraphicsInteropDevice { #[default] None, OpenGl, Vulkan, Metal, Cuda, Hip }
#[derive(Clone,Debug,Default)]
pub struct GraphicsInteropBuffer { pub device:GraphicsInteropDevice, pub handle:u64,
    pub width:i32, pub height:i32 }
impl GraphicsInteropBuffer { pub fn clear(&mut self){ *self=Self::default(); }
    pub fn is_valid(&self)->bool{ self.handle!=0 } }
/// Host-implemented display texture driver.
pub trait DisplayDriver {
    fn reset(&mut self);
    fn next_tile_begin(&mut self);
    fn update_begin(&mut self,params:&DisplayParams,w:i32,h:i32)->bool;
    fn update_end(&mut self);
    fn map_texture_buffer(&mut self)->Option<&mut [Half4]>;
    fn unmap_texture_buffer(&mut self);
    fn graphics_interop_get_device(&self)->GraphicsInteropDevice;
    fn graphics_interop_get_buffer(&mut self)->&mut GraphicsInteropBuffer;
    fn graphics_interop_update_buffer(&mut self);
    fn graphics_interop_activate(&mut self);
    fn graphics_interop_deactivate(&mut self);
    fn zero(&mut self);
    fn draw(&mut self,params:&DisplayParams);
    fn flush(&mut self);
}
#[derive(Clone,Copy,Debug,Default)]
pub struct UpdateState { pub is_active:bool }
#[derive(Clone,Copy,Debug)]
pub struct TextureState { pub is_outdated:bool, pub size:(i32,i32) }
impl Default for TextureState { fn default()->Self{ Self{is_outdated:true,size:(0,0)} } }
#[derive(Clone,Copy,Debug,Default)]
pub struct TextureBufferState { pub is_mapped:bool }
/// Wrapper adding thread-safety intent, state tracking and error checking
/// around a DisplayDriver (mutex modelled by &mut access here).
pub struct PathTraceDisplay<D:DisplayDriver> { pub driver:D, pub params:DisplayParams,
    pub update_state:UpdateState, pub texture_state:TextureState,
    pub texture_buffer_state:TextureBufferState, pub errors:Vec<String> }
impl<D:DisplayDriver> PathTraceDisplay<D> {
    pub fn new(driver:D)->Self{ Self{driver,params:DisplayParams::default(),
        update_state:UpdateState::default(),texture_state:TextureState::default(),
        texture_buffer_state:TextureBufferState::default(),errors:Vec::new()} }
    pub fn get_texture_size(&self)->(i32,i32){ self.texture_state.size }
    pub fn mark_texture_updated(&mut self){ self.texture_state.is_outdated=false; }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn params_from_buffer(){ let b=BufferParams{full_x:10,window_x:2,
    full_width:100,window_width:50,..Default::default()};
    let p=b.display_params(); assert_eq!(p.full_offset.0,12); assert_eq!(p.size.0,50); } }
