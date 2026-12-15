//! Integrator state layouts: CPU AoS, GPU SoA (optionally packed),
//! queue counters and the uniform access abstraction.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/state.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/state.h";
pub const ORIGINAL_LINES:u32=288;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const MAX_VOLUME_STACK_SIZE:usize=32;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_CPU:usize=1024;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_GPU:usize=4;
pub const DEVICE_GPU_KERNEL_INTEGRATOR_NUM:usize=18; // == MEGAKERNEL
pub const K_MEGAKERNEL:u32=18;
/// CPU shadow state (AoS): one struct per shadow path, arrays at CPU
/// sizes. Field-for-field the shadow template groups.
#[derive(Clone,Debug,PartialEq)]
pub struct ShadowPathCpu{
    pub render_pixel_index:u32,pub sample:u32,pub rng_pixel:u32,
    pub rng_offset:u16,pub bounce:u16,pub transparent_bounce:u16,
    pub diffuse_bounce:u16,pub glossy_bounce:u16,
    pub transmission_bounce:u16,pub volume_bounds_bounce:u16,
    pub portal_bounce:u16,pub queued_kernel:u16,pub visibility:u8,
    pub flag:u32,pub throughput:Spectrum,
    pub unshadowed_throughput:Spectrum,
    pub pass_diffuse_weight:Spectrum,pub pass_glossy_weight:Spectrum,
    pub packed_num_hits:u16,pub lightgroup:u8,
    pub unlit_throughput:Spectrum,pub path_segment:u64,
    pub guiding_light_linking_mis_weight:f32,
    pub bsdf_eval_average:f32}
impl Default for ShadowPathCpu{fn default()->Self{Self{
    render_pixel_index:0,sample:0,rng_pixel:0,rng_offset:0,bounce:0,
    transparent_bounce:0,diffuse_bounce:0,glossy_bounce:0,
    transmission_bounce:0,volume_bounds_bounce:0,portal_bounce:0,
    queued_kernel:0,visibility:0,flag:0,throughput:[0.0;3],
    unshadowed_throughput:[0.0;3],pass_diffuse_weight:[0.0;3],
    pass_glossy_weight:[0.0;3],packed_num_hits:0,lightgroup:0,
    unlit_throughput:[0.0;3],path_segment:0,
    guiding_light_linking_mis_weight:0.0,bsdf_eval_average:0.0}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RayState{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,
    pub dp:f32,pub dd:f32,pub time:f32,pub previous_dt:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ShadowRayState{pub p:Vec3,pub d:Vec3,pub tmin:f32,
    pub tmax:f32,pub dp:f32,pub self_light_object:i32,
    pub self_light_prim:i32,pub time:f32,pub dd:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct IsectState{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
#[derive(Clone,Debug,PartialEq)]
pub struct IntegratorShadowStateCpu{
    pub shadow_path:ShadowPathCpu,pub shadow_ray:ShadowRayState,
    pub shadow_isect:Vec<IsectState>,
    pub shadow_volume_stack:Vec<(i32,i32)>}
impl IntegratorShadowStateCpu{
    pub fn new()->Self{Self{shadow_path:ShadowPathCpu::default(),
        shadow_ray:ShadowRayState::default(),
        shadow_isect:vec![IsectState::default();
                           INTEGRATOR_SHADOW_ISECT_SIZE_CPU],
        shadow_volume_stack:vec![(-1,-1);MAX_VOLUME_STACK_SIZE]}}}
impl Default for IntegratorShadowStateCpu{
    fn default()->Self{Self::new()}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PathCpu{
    pub render_pixel_index:u32,pub sample:u32,pub bounce:u16,
    pub transparent_bounce:u16,pub diffuse_bounce:u16,
    pub glossy_bounce:u16,pub transmission_bounce:u16,
    pub volume_bounce:u16,pub volume_bounds_bounce:u16,
    pub portal_bounce:u16,pub queued_kernel:u16,pub rng_pixel:u32,
    pub rng_offset:u16,pub visibility:u8,pub flag:u32,pub mnee:u8,
    pub mnee_shadow_state:i32,pub optical_depth:f32,
    pub mis_ray_pdf:f32,pub mis_ray_object:i32,
    pub mis_origin_n:Vec3,pub min_ray_pdf:f32,
    pub continuation_probability:f32,pub throughput:Spectrum,
    pub unguided_throughput:f32,pub pass_diffuse_weight:Spectrum,
    pub pass_glossy_weight:Spectrum,
    pub denoising_feature_throughput:Spectrum,
    pub shader_sort_key:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SubsurfaceState{pub radius:Spectrum,pub n:Vec3,
    pub albedo:Spectrum,pub anisotropy:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct GuidingState{pub path_segment:u64,
    pub use_surface_guiding:bool,pub sample_surface_guiding_rand:f32,
    pub surface_guiding_sampling_prob:f32,
    pub bssrdf_sampling_prob:f32,pub use_volume_guiding:bool,
    pub sample_volume_guiding_rand:f32,
    pub volume_guiding_sampling_prob:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShadowLinkState{pub dedicated_light_weight:u16,
    pub last_isect_prim:i32,pub last_isect_object:i32}
/// CPU main state: template groups plus embedded shadow and AO states.
#[derive(Clone,Debug,PartialEq)]
pub struct IntegratorStateCpu{
    pub path:PathCpu,pub ray:RayState,pub isect:IsectState,
    pub subsurface:SubsurfaceState,
    pub volume_stack:Vec<(i32,i32)>,pub guiding:GuidingState,
    pub shadow_link:ShadowLinkState,
    pub shadow:IntegratorShadowStateCpu,
    pub ao:IntegratorShadowStateCpu}
impl IntegratorStateCpu{pub fn new()->Self{Self{
    path:PathCpu::default(),ray:RayState::default(),
    isect:IsectState::default(),
    subsurface:SubsurfaceState::default(),
    volume_stack:vec![(-1,-1);MAX_VOLUME_STACK_SIZE],
    guiding:GuidingState::default(),
    shadow_link:ShadowLinkState::default(),
    shadow:IntegratorShadowStateCpu::new(),
    ao:IntegratorShadowStateCpu::new()}}}
impl Default for IntegratorStateCpu{fn default()->Self{Self::new()}}
/// GPU queue bookkeeping: one counter per GPU integrator kernel plus
/// the texture-cache-miss flag.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IntegratorQueueCounter{
    pub num_queued:[i32;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],
    pub cache_miss:i32}
impl Default for IntegratorQueueCounter{fn default()->Self{Self{
    num_queued:[0;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],cache_miss:0}}}
/// GPU SoA layout stand-in: each template field becomes a column
/// indexed by state index; packed groups become one column of the
/// packed struct. Columns may be absent (null) when the feature that
/// needs them is off, and copy routines skip absent columns.
#[derive(Clone,Debug,Default)]
pub struct SoaColumn<T>{pub data:Option<Vec<T>>}
impl<T:Clone> SoaColumn<T>{
    pub fn allocated(n:usize,value:T)->Self{
        Self{data:Some(vec![value;n])}}
    pub fn absent()->Self{Self{data:None}}
    pub fn is_present(&self)->bool{self.data.is_some()}
    pub fn get(&self,index:usize)->Option<&T>{
        self.data.as_ref().and_then(|d|d.get(index))}
    pub fn set(&mut self,index:usize,value:T){
        if let Some(d)=&mut self.data{
            if index<d.len(){d[index]=value;}}}}
/// Wrapper type generated per field in the packed GPU layout so member
/// access is uniform whether packed or separate.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Wrapped<T>{pub value:T}
#[derive(Clone,Debug,Default)]
pub struct IntegratorStateGpu{
    pub num_states:usize,
    pub path_queued_kernel:SoaColumn<u16>,
    pub path_flag:SoaColumn<u32>,
    pub ray_packed:SoaColumn<RayState>,
    pub isect_packed:SoaColumn<IsectState>,
    pub shadow_path_queued_kernel:SoaColumn<u16>,
    pub queue_counter:IntegratorQueueCounter,
    pub sort_key_counter_present:[bool;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],
    pub next_shadow_path_index:i32,
    pub next_main_path_index:i32,
    pub sort_partition_divisor:u32}
impl IntegratorStateGpu{
    pub fn new(num_states:usize)->Self{Self{num_states,
        path_queued_kernel:SoaColumn::allocated(num_states,0),
        path_flag:SoaColumn::allocated(num_states,0),
        ray_packed:SoaColumn::allocated(num_states,RayState::default()),
        isect_packed:SoaColumn::allocated(num_states,
                                          IsectState::default()),
        shadow_path_queued_kernel:SoaColumn::allocated(num_states,0),
        queue_counter:IntegratorQueueCounter::default(),
        sort_key_counter_present:[false;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],
        next_shadow_path_index:0,next_main_path_index:0,
        sort_partition_divisor:1}}}
/// GPU shadow state handle: a plain index wrapped for overloading.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IntegratorShadowState{pub state:i32}
impl From<i32> for IntegratorShadowState{
    fn from(state:i32)->Self{Self{state}}}
impl From<IntegratorShadowState> for i32{
    fn from(s:IntegratorShadowState)->i32{s.state}}
/// Bake state carries no integrator fields.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IntegratorBakeState;
/// Sort key: shader key plus locality partition of the state index.
pub fn integrator_sort_key(key:u32,state:i32,max_shaders:i32,
    sort_partition_divisor:u32)->i32{
    key as i32+max_shaders*(state/sort_partition_divisor.max(1)as i32)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn cpu_layout_sizes(){
   let s=IntegratorStateCpu::new();
   assert_eq!(s.volume_stack.len(),MAX_VOLUME_STACK_SIZE);
   assert_eq!(s.shadow.shadow_isect.len(),
              INTEGRATOR_SHADOW_ISECT_SIZE_CPU);
   assert_eq!(s.ao.shadow_volume_stack.len(),MAX_VOLUME_STACK_SIZE);
   assert_eq!(DEVICE_GPU_KERNEL_INTEGRATOR_NUM,18);}
 #[test]fn soa_columns_and_sort_key(){
   let mut g=IntegratorStateGpu::new(4);
   g.path_queued_kernel.set(2,11);
   assert_eq!(g.path_queued_kernel.get(2),Some(&11));
   let absent:SoaColumn<u32>=SoaColumn::absent();
   assert!(!absent.is_present());
   assert_eq!(integrator_sort_key(3,100,50,10),3+50*10);
   assert_eq!(i32::from(IntegratorShadowState::from(7)),7);}}
