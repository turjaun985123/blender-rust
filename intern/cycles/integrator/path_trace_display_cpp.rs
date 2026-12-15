//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_display.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_display.cpp";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: DisplayDriver is a trait stand-in; mutex modelled by &mut";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DisplayParams { pub full_offset:(i32,i32), pub full_size:(i32,i32),
    pub size:(i32,i32) }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub full_x:i32, pub full_y:i32, pub full_width:i32,
    pub full_height:i32, pub window_x:i32, pub window_y:i32,
    pub window_width:i32, pub window_height:i32 }
pub type Half4=[u16;4];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum GraphicsInteropDevice { #[default] None, OpenGl, Vulkan, Metal }
#[derive(Clone,Debug,Default)]
pub struct GraphicsInteropBuffer { pub handle:u64, pub width:i32, pub height:i32 }
impl GraphicsInteropBuffer { pub fn clear(&mut self){ *self=Self::default(); } }
pub trait DisplayDriver {
    fn reset(&mut self); fn next_tile_begin(&mut self);
    fn update_begin(&mut self,p:&DisplayParams,w:i32,h:i32)->bool;
    fn update_end(&mut self);
    fn map_texture_buffer(&mut self)->Option<&mut [Half4]>;
    fn unmap_texture_buffer(&mut self);
    fn graphics_interop_get_device(&self)->GraphicsInteropDevice;
    fn graphics_interop_get_buffer(&mut self)->&mut GraphicsInteropBuffer;
    fn graphics_interop_update_buffer(&mut self);
    fn graphics_interop_activate(&mut self); fn graphics_interop_deactivate(&mut self);
    fn zero(&mut self); fn draw(&mut self,p:&DisplayParams); fn flush(&mut self);
}
pub struct PathTraceDisplay<D:DisplayDriver> { pub driver:D, pub params:DisplayParams,
    pub update_active:bool, pub texture_outdated:bool, pub texture_size:(i32,i32),
    pub buffer_mapped:bool, pub errors:Vec<&'static str> }
impl<D:DisplayDriver> PathTraceDisplay<D> {
    pub fn new(driver:D)->Self{ Self{driver,params:DisplayParams::default(),
        update_active:false,texture_outdated:true,texture_size:(0,0),
        buffer_mapped:false,errors:Vec::new()} }
    pub fn reset(&mut self){ self.driver.reset(); }
    pub fn reset_with_params(&mut self,b:&BufferParams,reset_rendering:bool){
        self.params=DisplayParams{full_offset:(b.full_x+b.window_x,b.full_y+b.window_y),
            full_size:(b.full_width,b.full_height),
            size:(b.window_width,b.window_height)};
        self.texture_outdated=true;
        if !reset_rendering { self.driver.next_tile_begin(); } }
    fn mark_texture_updated(&mut self){ self.texture_outdated=false; }
    pub fn update_begin(&mut self,w:i32,h:i32)->bool{
        if self.update_active { self.errors.push("re-activate update"); return false; }
        let params=self.params; self.texture_size=(w,h);
        if !self.driver.update_begin(&params,w,h) {
            self.errors.push("driver could not begin update"); return false; }
        self.update_active=true; true }
    pub fn update_end(&mut self){
        if !self.update_active { self.errors.push("deactivate inactive update"); return; }
        self.driver.update_end(); self.update_active=false; }
    pub fn get_texture_size(&self)->(i32,i32){ self.texture_size }
    pub fn copy_pixels_to_texture(&mut self,pixels:&[Half4],tx:i32,ty:i32,pw:i32,ph:i32){
        if !self.update_active { self.errors.push("copy outside update"); return; }
        self.mark_texture_updated();
        let (tw,th)=self.texture_size;
        // Map, copy (full-frame fast path or row-wise), unmap.
        let mapped=match self.map_texture_buffer(){ Some(m)=>m, None=>return };
        if tx==0 && ty==0 && pw==tw && ph==th {
            let n=(tw*th).max(0) as usize;
            for i in 0..n.min(pixels.len()).min(mapped.len()){ mapped[i]=pixels[i]; }
        } else {
            for y in 0..ph.max(0) {
                let src=(y*pw) as usize;
                let dst=((ty+y)*tw+tx) as usize;
                for x in 0..pw.max(0) as usize {
                    if src+x<pixels.len() && dst+x<mapped.len() {
                        mapped[dst+x]=pixels[src+x]; } } }
        }
        self.unmap_texture_buffer(); }
    pub fn map_texture_buffer(&mut self)->Option<&mut [Half4]>{
        if self.buffer_mapped { self.errors.push("re-map mapped buffer"); return None; }
        if !self.update_active { self.errors.push("map outside update"); return None; }
        let m=self.driver.map_texture_buffer();
        if m.is_some() { self.buffer_mapped=true; } m }
    pub fn unmap_texture_buffer(&mut self){
        if !self.buffer_mapped { self.errors.push("unmap non-mapped"); return; }
        self.buffer_mapped=false; self.mark_texture_updated();
        self.driver.unmap_texture_buffer(); }
    pub fn graphics_interop_get_device(&self)->GraphicsInteropDevice{
        self.driver.graphics_interop_get_device() }
    pub fn graphics_interop_get_buffer(&mut self)->&mut GraphicsInteropBuffer{
        if self.buffer_mapped || !self.update_active {
            self.errors.push("interop while mapped or outside update");
            let b=self.driver.graphics_interop_get_buffer(); b.clear(); return b; }
        self.mark_texture_updated(); self.driver.graphics_interop_update_buffer();
        self.driver.graphics_interop_get_buffer() }
    pub fn graphics_interop_activate(&mut self){ self.driver.graphics_interop_activate(); }
    pub fn graphics_interop_deactivate(&mut self){
        self.driver.graphics_interop_deactivate(); }
    pub fn zero(&mut self){ self.driver.zero(); }
    /// Draw; true when the drawn texture was up to date.
    pub fn draw(&mut self)->bool{ let p=self.params; let outdated=self.texture_outdated;
        self.driver.draw(&p); !outdated }
    pub fn flush(&mut self){ self.driver.flush(); }
}
#[cfg(test)] mod tests { use super::*;
  #[derive(Default)] struct Fake{ buf:Vec<Half4>, interop:GraphicsInteropBuffer,
      draws:usize, zeroed:bool }
  impl DisplayDriver for Fake{
    fn reset(&mut self){} fn next_tile_begin(&mut self){}
    fn update_begin(&mut self,_:&DisplayParams,w:i32,h:i32)->bool{
        self.buf=vec![[0;4];(w*h) as usize]; true }
    fn update_end(&mut self){}
    fn map_texture_buffer(&mut self)->Option<&mut [Half4]>{ Some(&mut self.buf) }
    fn unmap_texture_buffer(&mut self){}
    fn graphics_interop_get_device(&self)->GraphicsInteropDevice{
        GraphicsInteropDevice::None }
    fn graphics_interop_get_buffer(&mut self)->&mut GraphicsInteropBuffer{
        &mut self.interop }
    fn graphics_interop_update_buffer(&mut self){}
    fn graphics_interop_activate(&mut self){} fn graphics_interop_deactivate(&mut self){}
    fn zero(&mut self){ self.zeroed=true; }
    fn draw(&mut self,_:&DisplayParams){ self.draws+=1; } fn flush(&mut self){} }
  #[test] fn update_copy_draw(){ let mut d=PathTraceDisplay::new(Fake::default());
    assert!(d.update_begin(2,2));
    assert!(!d.update_begin(2,2)); // re-activate rejected
    d.copy_pixels_to_texture(&[[1,2,3,4];4],0,0,2,2); d.update_end();
    assert!(d.draw()); assert_eq!(d.driver.buf[0],[1,2,3,4]); }
  #[test] fn copy_outside_update_rejected(){
    let mut d=PathTraceDisplay::new(Fake::default());
    d.copy_pixels_to_texture(&[[0;4]],0,0,1,1); assert!(!d.errors.is_empty()); } }
