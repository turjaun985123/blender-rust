//! Rust port of upstream Blender file `intern/cycles/integrator/pass_accessor.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor.h";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial: BufferPass/BufferParams are stand-ins; per-pass film conversion is a trait implemented by CPU/GPU files";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassType { None, Combined, Depth, Mist, Normal, Uv, Vector, ObjectId, MaterialId,
  DiffuseColor, DiffuseDirect, DiffuseIndirect, GlossyColor, GlossyDirect, GlossyIndirect,
  TransmissionColor, TransmissionDirect, TransmissionIndirect, Emission, Background, Ao,
  ShadowCatcher, SampleCount, CryptomatteObject, CryptomatteMaterial, CryptomatteAsset,
  LightGroup, VolumeMajorant, GuidingColor, GuidingProbability, GuidingAvgRoughness, Custom }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PassMode { Noisy, Denoised }
pub const PASS_UNUSED: i32 = -1;
/// Native component count implied by a pass family (scalar / float3 / float4).
pub fn native_components(t: PassType, mode: PassMode) -> i32 {
    match t {
        PassType::Depth|PassType::Mist|PassType::VolumeMajorant|PassType::SampleCount
        |PassType::ObjectId|PassType::MaterialId => 1,
        PassType::Combined|PassType::Vector|PassType::CryptomatteObject
        |PassType::CryptomatteMaterial|PassType::CryptomatteAsset => 4,
        PassType::ShadowCatcher if mode==PassMode::Denoised => 4,
        _ => 3,
    }
}
#[derive(Clone,Copy,Debug)]
pub struct BufferPass { pub ty: PassType, pub mode: PassMode, pub offset: i32,
    pub include_albedo: bool, pub is_lightgroup: bool }
impl Default for BufferPass { fn default()->Self{ Self{ty:PassType::None,mode:PassMode::Noisy,
    offset:PASS_UNUSED,include_albedo:false,is_lightgroup:false} } }

/// Everything needed to pull one pass out of a render buffer.
#[derive(Clone,Copy,Debug)]
pub struct PassAccessInfo { pub ty: PassType, pub mode: PassMode, pub include_albedo: bool,
    pub is_lightgroup: bool, pub offset: i32, pub use_sample_count: bool,
    pub use_approximate_shadow_catcher: bool,
    pub use_approximate_shadow_catcher_background: bool, pub show_active_pixels: bool }
impl Default for PassAccessInfo { fn default()->Self{ Self{ty:PassType::None,mode:PassMode::Noisy,
    include_albedo:false,is_lightgroup:false,offset:-1,use_sample_count:true,
    use_approximate_shadow_catcher:false,use_approximate_shadow_catcher_background:false,
    show_active_pixels:false} } }
impl PassAccessInfo {
    pub fn from_pass(p:&BufferPass)->Self{ Self{ty:p.ty,mode:p.mode,
        include_albedo:p.include_albedo,is_lightgroup:p.is_lightgroup,offset:p.offset,
        ..Self::default()} }
    /// Which film-convert family serves this pass.
    pub fn family(&self)->PassFamily{
        match self.ty {
            PassType::Depth=>PassFamily::Depth, PassType::Mist=>PassFamily::Mist,
            PassType::VolumeMajorant=>PassFamily::VolumeMajorant,
            PassType::SampleCount=>PassFamily::SampleCount,
            PassType::ShadowCatcher=>PassFamily::ShadowCatcher,
            PassType::Combined=>PassFamily::Combined,
            PassType::Vector=>PassFamily::Motion,
            PassType::CryptomatteObject|PassType::CryptomatteMaterial
            |PassType::CryptomatteAsset=>PassFamily::Cryptomatte,
            t if native_components(t,self.mode)==1=>PassFamily::Float,
            t if native_components(t,self.mode)==4=>PassFamily::Float4,
            _ if self.is_lightgroup=>PassFamily::LightPath,
            _=>PassFamily::Float3,
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassFamily { Depth, Mist, VolumeMajorant, SampleCount, Float, LightPath,
    ShadowCatcher, Rgbe, Float3, Motion, Cryptomatte, ShadowCatcherMatteWithShadow,
    Combined, Float4 }
impl PassFamily {
    pub const ALL:[PassFamily;14]=[Self::Depth,Self::Mist,Self::VolumeMajorant,
        Self::SampleCount,Self::Float,Self::LightPath,Self::ShadowCatcher,Self::Rgbe,
        Self::Float3,Self::Motion,Self::Cryptomatte,Self::ShadowCatcherMatteWithShadow,
        Self::Combined,Self::Float4];
    pub fn components(&self)->i32{ match self{ Self::Depth|Self::Mist|Self::VolumeMajorant
        |Self::SampleCount|Self::Float=>1, Self::LightPath|Self::ShadowCatcher|Self::Rgbe
        |Self::Float3=>3, _=>4 } }
}

/// Where converted pixels land. `pixels`/`half_rgba` are host storage (CPU path);
/// `d_pixels`/`d_pixels_half_rgba` are opaque device handles (GPU path, 0 = absent).
#[derive(Clone,Debug,Default)]
pub struct Destination { pub pixels: Vec<f32>, pub half_rgba: Vec<[u16;4]>,
    pub d_pixels: u64, pub d_pixels_half_rgba: u64, pub num_components: i32,
    pub offset: i32, pub pixel_offset: i32, pub pixel_stride: i32, pub stride: i32 }
impl Destination {
    pub fn new(num_components:i32)->Self{ Self{num_components,..Self::default()} }
    pub fn for_pass(t:PassType,m:PassMode)->Self{ Self::new(native_components(t,m)) }
    pub fn effective_pixel_stride(&self)->i32{
        if self.pixel_stride!=0 {self.pixel_stride} else {self.num_components} }
}
#[derive(Clone,Debug,Default)]
pub struct Source { pub pixels: Vec<f32>, pub num_components: i32, pub offset: i32 }
impl Source { pub fn new(pixels:Vec<f32>,n:i32)->Self{Self{pixels,num_components:n,offset:0}} }

#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub width:i32, pub height:i32, pub full_x:i32, pub full_y:i32,
    pub full_width:i32, pub full_height:i32, pub window_x:i32, pub window_y:i32,
    pub window_width:i32, pub window_height:i32, pub offset:i32, pub stride:i32,
    pub pass_stride:i32, pub exposure:f32 }
impl BufferParams { pub fn window_pixels(&self)->i32{ self.window_width*self.window_height } }

/// Parameters handed to a film-convert kernel (mirrors KernelFilmConvert role).
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelFilmConvert { pub pass_offset:i32, pub exposure:f32, pub num_samples:i32,
    pub use_sample_count:bool, pub include_albedo:bool, pub is_lightgroup:bool,
    pub approximate_shadow_catcher:bool, pub approximate_shadow_catcher_background:bool,
    pub show_active_pixels:bool, pub window_width:i32, pub window_height:i32 }

pub struct PassAccessor { pub info: PassAccessInfo, pub exposure: f32, pub num_samples: i32 }
impl PassAccessor {
    pub fn new(info:PassAccessInfo,exposure:f32,num_samples:i32)->Self{
        Self{info,exposure,num_samples} }
    pub fn init_kernel_film_convert(&self,params:&BufferParams)->KernelFilmConvert{
        KernelFilmConvert{ pass_offset:self.info.offset, exposure:self.exposure,
            num_samples:self.num_samples, use_sample_count:self.info.use_sample_count,
            include_albedo:self.info.include_albedo, is_lightgroup:self.info.is_lightgroup,
            approximate_shadow_catcher:self.info.use_approximate_shadow_catcher,
            approximate_shadow_catcher_background:
                self.info.use_approximate_shadow_catcher_background,
            show_active_pixels:self.info.show_active_pixels,
            window_width:params.window_width, window_height:params.window_height } }
    /// Dispatch to the family implementation; false when the pass is absent.
    pub fn get_render_tile_pixels<I:PassImpl>(&self,imp:&I,buffer:&[f32],
            params:&BufferParams,dst:&mut Destination)->bool{
        if self.info.ty==PassType::None || self.info.offset==PASS_UNUSED { return false; }
        imp.get_pass(self.info.family(),self,buffer,params,dst); true }
    /// Baking direction: scatter source pixels back into the buffer at pass offset.
    pub fn set_render_tile_pixels(&self,buffer:&mut [f32],params:&BufferParams,
            src:&Source)->bool{
        if self.info.offset==PASS_UNUSED { return false; }
        let n=src.num_components.max(0) as usize;
        let pixels=(params.window_width*params.window_height).max(0) as usize;
        for i in 0..pixels {
            let s=(src.offset as usize+i)*n;
            let d=params.offset as usize + i*params.pass_stride.max(0) as usize
                  + self.info.offset as usize;
            for c in 0..n { if s+c<src.pixels.len() && d+c<buffer.len() {
                buffer[d+c]=src.pixels[s+c]; } }
        } true }
}
/// One method per family in the original; here a single entry keyed by family,
/// with named wrappers kept for parity.
pub trait PassImpl {
    fn get_pass(&self,family:PassFamily,acc:&PassAccessor,buffer:&[f32],
                params:&BufferParams,dst:&mut Destination);
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn family_and_components(){ let mut i=PassAccessInfo::default();
    i.ty=PassType::Depth; assert_eq!(i.family(),PassFamily::Depth);
    assert_eq!(PassFamily::Combined.components(),4);
    assert_eq!(native_components(PassType::Mist,PassMode::Noisy),1); }
  #[test] fn absent_pass_rejected(){ let a=PassAccessor::new(PassAccessInfo::default(),1.0,4);
    struct N; impl PassImpl for N{ fn get_pass(&self,_:PassFamily,_:&PassAccessor,_:&[f32],
        _:&BufferParams,_:&mut Destination){} }
    let mut d=Destination::new(4);
    assert!(!a.get_render_tile_pixels(&N,&[],&BufferParams::default(),&mut d)); } }
