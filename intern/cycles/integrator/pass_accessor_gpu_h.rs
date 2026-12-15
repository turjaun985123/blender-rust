//! Rust port of upstream Blender file `intern/cycles/integrator/pass_accessor_gpu.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor_gpu.h";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: DeviceQueue is a recording stand-in; kernel ids are local enums";

// GPU-side pass accessor declarations: each family maps to a film-convert
// device kernel, with the half-float variant immediately following it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassFamily { Depth, Mist, VolumeMajorant, SampleCount, Float, LightPath,
    Rgbe, Float3, Motion, Cryptomatte, ShadowCatcher, ShadowCatcherMatteWithShadow,
    Combined, Float4 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceKernel { FilmConvertDepth, FilmConvertDepthHalf, FilmConvertMist,
    FilmConvertMistHalf, FilmConvertVolumeMajorant, FilmConvertVolumeMajorantHalf,
    FilmConvertSampleCount, FilmConvertSampleCountHalf, FilmConvertFloat,
    FilmConvertFloatHalf, FilmConvertLightPath, FilmConvertLightPathHalf,
    FilmConvertRgbe, FilmConvertRgbeHalf, FilmConvertFloat3, FilmConvertFloat3Half,
    FilmConvertMotion, FilmConvertMotionHalf, FilmConvertCryptomatte,
    FilmConvertCryptomatteHalf, FilmConvertShadowCatcher, FilmConvertShadowCatcherHalf,
    FilmConvertShadowCatcherMatteWithShadow, FilmConvertShadowCatcherMatteWithShadowHalf,
    FilmConvertCombined, FilmConvertCombinedHalf, FilmConvertFloat4, FilmConvertFloat4Half }
impl DeviceKernel {
    pub fn index(&self)->i32{ *self as i32 }
    /// Half variant is the next kernel id, as in the original enqueue code.
    pub fn half_variant(&self)->DeviceKernel{
        // SAFETY-free table lookup by index parity: even ids are float kernels.
        const ALL:[DeviceKernel;28]=[Self::FilmConvertDepth,Self::FilmConvertDepthHalf,
        Self::FilmConvertMist,Self::FilmConvertMistHalf,Self::FilmConvertVolumeMajorant,
        Self::FilmConvertVolumeMajorantHalf,Self::FilmConvertSampleCount,
        Self::FilmConvertSampleCountHalf,Self::FilmConvertFloat,Self::FilmConvertFloatHalf,
        Self::FilmConvertLightPath,Self::FilmConvertLightPathHalf,Self::FilmConvertRgbe,
        Self::FilmConvertRgbeHalf,Self::FilmConvertFloat3,Self::FilmConvertFloat3Half,
        Self::FilmConvertMotion,Self::FilmConvertMotionHalf,Self::FilmConvertCryptomatte,
        Self::FilmConvertCryptomatteHalf,Self::FilmConvertShadowCatcher,
        Self::FilmConvertShadowCatcherHalf,Self::FilmConvertShadowCatcherMatteWithShadow,
        Self::FilmConvertShadowCatcherMatteWithShadowHalf,Self::FilmConvertCombined,
        Self::FilmConvertCombinedHalf,Self::FilmConvertFloat4,Self::FilmConvertFloat4Half];
        ALL[(self.index()+1) as usize] }
}
pub fn kernel_for(family:PassFamily)->DeviceKernel{ match family{
    PassFamily::Depth=>DeviceKernel::FilmConvertDepth,
    PassFamily::Mist=>DeviceKernel::FilmConvertMist,
    PassFamily::VolumeMajorant=>DeviceKernel::FilmConvertVolumeMajorant,
    PassFamily::SampleCount=>DeviceKernel::FilmConvertSampleCount,
    PassFamily::Float=>DeviceKernel::FilmConvertFloat,
    PassFamily::LightPath=>DeviceKernel::FilmConvertLightPath,
    PassFamily::Rgbe=>DeviceKernel::FilmConvertRgbe,
    PassFamily::Float3=>DeviceKernel::FilmConvertFloat3,
    PassFamily::Motion=>DeviceKernel::FilmConvertMotion,
    PassFamily::Cryptomatte=>DeviceKernel::FilmConvertCryptomatte,
    PassFamily::ShadowCatcher=>DeviceKernel::FilmConvertShadowCatcher,
    PassFamily::ShadowCatcherMatteWithShadow=>
        DeviceKernel::FilmConvertShadowCatcherMatteWithShadow,
    PassFamily::Combined=>DeviceKernel::FilmConvertCombined,
    PassFamily::Float4=>DeviceKernel::FilmConvertFloat4 } }
#[derive(Clone,Copy,Debug,Default)]
pub struct PassAccessInfo { pub offset:i32, pub use_sample_count:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct Destination { pub d_pixels:u64, pub d_pixels_half_rgba:u64,
    pub num_components:i32, pub offset:i32, pub pixel_offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub window_x:i32, pub window_y:i32, pub window_width:i32,
    pub window_height:i32, pub stride:i32, pub pass_stride:i32 }
/// Recording stand-in for a device queue.
#[derive(Default,Debug)]
pub struct DeviceQueue { pub enqueued:Vec<(DeviceKernel,i32)>, pub synchronized:bool,
    pub execution_initialized:bool }
impl DeviceQueue {
    pub fn init_execution(&mut self){ self.execution_initialized=true; }
    pub fn enqueue(&mut self,k:DeviceKernel,work_size:i32){ self.enqueued.push((k,work_size)); }
    pub fn synchronize(&mut self)->bool{ self.synchronized=true; true } }
pub struct PassAccessorGpu { pub queue: DeviceQueue, pub info: PassAccessInfo,
    pub exposure:f32, pub num_samples:i32 }
impl PassAccessorGpu {
    pub fn new(info:PassAccessInfo,exposure:f32,num_samples:i32)->Self{
        Self{queue:DeviceQueue::default(),info,exposure,num_samples} }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn half_follows_float(){ assert_eq!(
    kernel_for(PassFamily::Combined).half_variant(),DeviceKernel::FilmConvertCombinedHalf); } }
