//! Rust port of upstream Blender file `intern/cycles/integrator/shader_eval.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/shader_eval.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: Device/Progress/device_vector are stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalType { Displace, Background, CurveShadowTransparency, VolumeDensity }
impl ShaderEvalType {
    pub fn channels(&self)->i32{ match self{ Self::Displace|Self::Background=>3,
        Self::CurveShadowTransparency=>1, Self::VolumeDensity=>2 } }
    pub fn kernel_name(&self)->&'static str{ match self{
        Self::Displace=>"shader_eval_displace",
        Self::Background=>"shader_eval_background",
        Self::CurveShadowTransparency=>"shader_eval_curve_shadow_transparency",
        Self::VolumeDensity=>"shader_eval_volume_density" } }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelShaderEvalInput { pub object:i32, pub prim:i32, pub u:f32, pub v:f32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceType { Cpu, Gpu, Dummy }
#[derive(Clone,Debug)]
pub struct Device { pub ty:DeviceType, pub cpu_threads:i32, pub has_error:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct Progress { pub cancel:bool }
impl Progress { pub fn get_cancel(&self)->bool{ self.cancel } }
/// Evaluates background/displacement/etc. shaders at supplied points.
pub struct ShaderEval { pub device:Device, pub progress:Progress }
impl ShaderEval {
    pub fn new(device:Device,progress:Progress)->Self{
        debug_assert_ne!(device.cpu_threads,0); Self{device,progress} }
    pub fn is_cpu(&self)->bool{ self.device.ty==DeviceType::Cpu }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn channels(){ assert_eq!(ShaderEvalType::VolumeDensity.channels(),2);
    assert_eq!(ShaderEvalType::Background.kernel_name(),"shader_eval_background"); } }
