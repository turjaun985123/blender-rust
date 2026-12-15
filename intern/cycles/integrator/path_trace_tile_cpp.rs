//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_tile.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_tile.cpp";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written-partial: PathTrace/PassAccessorCPU are callback stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PassMode { Noisy, Denoised }
#[derive(Clone,Debug)]
pub struct BufferPass { pub name:String, pub ty:i32, pub mode:PassMode, pub offset:i32,
    pub is_volume_guiding:bool }
pub const PASS_UNUSED:i32=-1;
#[derive(Clone,Debug,Default)]
pub struct BufferParams { pub exposure:f32, pub use_approximate_shadow_catcher:bool,
    pub use_transparent_background:bool, pub passes:Vec<BufferPass>,
    pub display_pass_name:Option<String> }
impl BufferParams {
    pub fn find_pass(&self,name:&str)->Option<&BufferPass>{
        self.passes.iter().find(|p|p.name==name) }
    pub fn find_pass_by_type(&self,ty:i32)->Option<&BufferPass>{
        self.passes.iter().find(|p|p.ty==ty && p.mode==PassMode::Noisy) }
    /// Actual display pass may differ during interactive display-pass switches.
    pub fn actual_display_pass<'a>(&'a self,pass:&'a BufferPass)->Option<&'a BufferPass>{
        match &self.display_pass_name{ None=>Some(pass),
            Some(n)=>self.find_pass(n).or(Some(pass)) } }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct PassAccessInfo { pub ty:i32, pub mode:PassMode, pub offset:i32,
    pub use_approximate_shadow_catcher:bool,
    pub use_approximate_shadow_catcher_background:bool }
impl Default for PassMode { fn default()->Self{ PassMode::Noisy } }
/// Stand-in for the path tracer operations the tile needs.
pub trait PathTraceOps {
    fn copy_render_tile_from_device(&mut self)->bool;
    fn buffer_params(&self)->&BufferParams;
    fn has_denoised_result(&self)->bool;
    fn num_render_tile_samples(&self)->i32;
    fn get_render_tile_pixels(&mut self,info:&PassAccessInfo,exposure:f32,
        num_samples:i32,num_channels:i32,pixels:&mut [f32])->bool;
    fn set_render_tile_pixels(&mut self,info:&PassAccessInfo,exposure:f32,
        num_channels:i32,pixels:&[f32])->bool;
}
pub struct PathTraceTile { pub offset:(i32,i32), pub size:(i32,i32),
    pub full_size:(i32,i32), pub layer:String, pub view:String,
    pub copied_from_device:bool }
impl PathTraceTile {
    pub fn get_pass_pixels<T:PathTraceOps>(&mut self,pt:&mut T,pass_name:&str,
            num_channels:i32,pixels:&mut [f32])->bool{
        if !self.copied_from_device {
            pt.copy_render_tile_from_device(); self.copied_from_device=true; }
        let params=pt.buffer_params().clone();
        let mut pass=match params.find_pass(pass_name){ Some(p)=>p.clone(),
            None=>return false };
        let has_denoised=pt.has_denoised_result()||pass.is_volume_guiding;
        if pass.mode==PassMode::Denoised && !has_denoised {
            // Fall back to the noisy pass; absent means never written.
            pass=match params.find_pass_by_type(pass.ty){ Some(p)=>p.clone(),
                None=>return false }; }
        let pass=match params.actual_display_pass(&pass){ Some(p)=>p.clone(),
            None=>return false };
        let mut info=PassAccessInfo{ty:pass.ty,mode:pass.mode,offset:pass.offset,
            ..Default::default()};
        info.use_approximate_shadow_catcher=params.use_approximate_shadow_catcher;
        info.use_approximate_shadow_catcher_background=
            info.use_approximate_shadow_catcher && !params.use_transparent_background;
        let samples=pt.num_render_tile_samples();
        pt.get_render_tile_pixels(&info,params.exposure,samples,num_channels,pixels) }
    pub fn set_pass_pixels<T:PathTraceOps>(&mut self,pt:&mut T,pass_name:&str,
            num_channels:i32,pixels:&[f32])->bool{
        let params=pt.buffer_params().clone();
        let pass=match params.find_pass(pass_name){ Some(p)=>p.clone(),
            None=>return false };
        if pass.offset==PASS_UNUSED { return false; } // compositing/baking guard
        let info=PassAccessInfo{ty:pass.ty,mode:pass.mode,offset:pass.offset,
            ..Default::default()};
        // Baking reads use a single sample.
        pt.set_render_tile_pixels(&info,params.exposure,num_channels,pixels) }
}
#[cfg(test)] mod tests { use super::*;
  struct Fake{ params:BufferParams, copies:usize }
  impl PathTraceOps for Fake{
    fn copy_render_tile_from_device(&mut self)->bool{ self.copies+=1; true }
    fn buffer_params(&self)->&BufferParams{ &self.params }
    fn has_denoised_result(&self)->bool{ false }
    fn num_render_tile_samples(&self)->i32{ 4 }
    fn get_render_tile_pixels(&mut self,_:&PassAccessInfo,_:f32,_:i32,_:i32,
        p:&mut [f32])->bool{ p[0]=1.0; true }
    fn set_render_tile_pixels(&mut self,_:&PassAccessInfo,_:f32,_:i32,_:&[f32])->bool{ true } }
  #[test] fn denoised_falls_back_and_copies_once(){
    let mut f=Fake{copies:0,params:BufferParams{exposure:1.0,passes:vec![
      BufferPass{name:"Combined".into(),ty:1,mode:PassMode::Denoised,offset:0,
        is_volume_guiding:false},
      BufferPass{name:"CombinedNoisy".into(),ty:1,mode:PassMode::Noisy,offset:4,
        is_volume_guiding:false}],..Default::default()}};
    let mut t=PathTraceTile{offset:(0,0),size:(1,1),full_size:(1,1),
      layer:String::new(),view:String::new(),copied_from_device:false};
    let mut px=[0.0;4]; assert!(t.get_pass_pixels(&mut f,"Combined",4,&mut px));
    assert!(t.get_pass_pixels(&mut f,"Combined",4,&mut px)); assert_eq!(f.copies,1);
    assert!(!t.get_pass_pixels(&mut f,"Missing",4,&mut px)); } }
