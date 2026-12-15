//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_work_gpu.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_work_gpu.h";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written-partial: device memory/queue/interop are stand-ins; logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeviceKernel { IntegratorReset, IntegratorShadeSurface,
    IntegratorShadeSurfaceRaytrace, IntegratorIntersectMnee, IntegratorShadeVolume,
    IntegratorShadeVolumeRayMarching, IntegratorShadeDedicatedLight,
    IntegratorIntersectShadow, IntegratorShadeShadow, IntegratorShadeLightNee,
    IntegratorShadowPathMneePending, Num }
#[derive(Clone,Debug,Default)]
pub struct DeviceVector<T> { pub data:Vec<T>, pub device_pointer:u64 }
impl<T:Clone+Default> DeviceVector<T> {
    pub fn alloc(&mut self,n:usize){ self.data=vec![T::default();n];
        self.device_pointer=0x1000; }
    pub fn size(&self)->usize{ self.data.len() } }
#[derive(Clone,Copy,Debug,Default)]
pub struct IntegratorQueueCounter { pub num_queued:[i32;16], pub cache_miss:i32 }
/// GPU work: tiles sized to the device queue's path-state capacity.
pub struct PathTraceWorkGpu { pub max_num_paths:i32,
    pub min_num_active_main_paths:i32, pub max_active_main_path_index:i32,
    pub num_sort_partitions:i32, pub integrator_state_soa_kernel_features:u64,
    pub integrator_state_soa_volume_stack_size:i32, pub soa_allocations:usize,
    pub queue_counter:DeviceVector<IntegratorQueueCounter>,
    pub queued_paths:DeviceVector<i32>, pub num_queued_paths:DeviceVector<i32>,
    pub work_tiles:DeviceVector<KernelWorkTile>,
    pub display_rgba_half:DeviceVector<[u16;4]>,
    pub next_main_path_index:DeviceVector<i32>,
    pub next_shadow_path_index:DeviceVector<i32>,
    pub interop_use_checked:bool, pub interop_use:bool,
    pub accelerated_rt:bool, pub cancel_requested:bool }
impl PathTraceWorkGpu {
    pub fn new()->Self{ Self{max_num_paths:0,min_num_active_main_paths:0,
        max_active_main_path_index:0,num_sort_partitions:0,
        integrator_state_soa_kernel_features:0,
        integrator_state_soa_volume_stack_size:0,soa_allocations:0,
        queue_counter:DeviceVector::default(),queued_paths:DeviceVector::default(),
        num_queued_paths:DeviceVector::default(),work_tiles:DeviceVector::default(),
        display_rgba_half:DeviceVector::default(),
        next_main_path_index:DeviceVector::default(),
        next_shadow_path_index:DeviceVector::default(),
        interop_use_checked:false,interop_use:false,accelerated_rt:false,
        cancel_requested:false} }
    pub fn kernel_uses_sorting(k:DeviceKernel)->bool{
        matches!(k,DeviceKernel::IntegratorShadeSurface
                  |DeviceKernel::IntegratorShadeSurfaceRaytrace) }
    pub fn kernel_creates_shadow_paths(k:DeviceKernel)->bool{ matches!(k,
        DeviceKernel::IntegratorShadeSurface|DeviceKernel::IntegratorShadeSurfaceRaytrace
        |DeviceKernel::IntegratorIntersectMnee|DeviceKernel::IntegratorShadeVolume
        |DeviceKernel::IntegratorShadeVolumeRayMarching
        |DeviceKernel::IntegratorShadeDedicatedLight) }
    pub fn kernel_is_shadow_path(k:DeviceKernel)->bool{ matches!(k,
        DeviceKernel::IntegratorIntersectShadow|DeviceKernel::IntegratorShadeShadow
        |DeviceKernel::IntegratorShadeLightNee) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn kernel_traits(){
    assert!(PathTraceWorkGpu::kernel_uses_sorting(DeviceKernel::IntegratorShadeSurface));
    assert!(PathTraceWorkGpu::kernel_is_shadow_path(
        DeviceKernel::IntegratorShadeShadow)); } }
