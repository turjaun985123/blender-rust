//! MNEE entry kernel: sample a caustic light, run the manifold walk,
//! park the result in a shadow slot for surface shading.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_mnee.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/intersect_mnee.h";
pub const ORIGINAL_LINES:u32=119;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const SD_OBJECT_CAUSTICS_RECEIVER:u32=1<<10;
pub const SHADER_EXCLUDE_ANY:i32=0x0fc0_0000; // bits 22..=27
pub const SHADER_MASK:i32=!((1<<31)|(1<<30)|(1<<28)|SHADER_EXCLUDE_ANY);
pub const PRNG_LIGHT:i32=1;
pub const LIGHT_POINT:i32=0;pub const LIGHT_SUN:i32=1;
pub const LIGHT_BACKGROUND:i32=2;pub const LIGHT_AREA:i32=3;
pub const LIGHT_SPOT:i32=4;pub const LIGHT_TRIANGLE:i32=5;
pub const K_INTERSECT_MNEE:u32=7;pub const K_SHADE_SURFACE:u32=11;
pub const K_SHADOW_PATH_MNEE_PENDING:u32=17;
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalResult{Ok,Empty,CacheMiss}
#[derive(Clone,Copy,Debug)]
pub struct LightSampleInfo{pub light_type:i32,pub d:Vec3,pub pdf:f32,
    pub use_caustics:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MneeWalkResult{pub eval:ShaderEvalResult,
    pub vertex_count:i32,pub throughput:Spectrum,pub wo:Vec3}
/// Gate checks before the manifold walk, in kernel order: direct light
/// enabled, light sampled, not a triangle light, not transmission
/// (reflection caustics only), light flagged for caustics.
pub fn integrate_surface_mnee(use_direct_light:bool,
    sample:Option<LightSampleInfo>,sd_n:Vec3,
    walk:&dyn Fn()->MneeWalkResult,
    store:&mut dyn FnMut(&MneeWalkResult))->ShaderEvalResult{
    if !use_direct_light{return ShaderEvalResult::Ok;}
    let ls=match sample{Some(ls)=>ls,None=>return ShaderEvalResult::Ok};
    debug_assert!(ls.pdf!=0.0);
    if ls.light_type==LIGHT_TRIANGLE||dot(ls.d,sd_n)<0.0{
        return ShaderEvalResult::Ok;}
    if !ls.use_caustics{return ShaderEvalResult::Ok;}
    let result=walk();
    if result.eval==ShaderEvalResult::CacheMiss{
        return ShaderEvalResult::CacheMiss;}
    // Successful walk: park MNEE state in a pending shadow slot;
    // shade_surface turns it into a real shadow ray or discards it.
    if result.vertex_count>0{store(&result);}
    ShaderEvalResult::Ok}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MneeKernelOutcome{CacheMiss{current_kernel:u32},
    ShadeSurfaceSorted{shader:i32}}
/// Kernel entry: set up surface shader data, optionally run MNEE, then
/// continue to sorted surface shading (cache miss requeues this kernel).
pub fn integrator_intersect_mnee(mnee_enabled:bool,shader_with_flags:i32,
    run_mnee:&dyn Fn()->ShaderEvalResult)->MneeKernelOutcome{
    if mnee_enabled&&run_mnee()==ShaderEvalResult::CacheMiss{
        return MneeKernelOutcome::CacheMiss{
            current_kernel:K_INTERSECT_MNEE};}
    MneeKernelOutcome::ShadeSurfaceSorted{
        shader:shader_with_flags&SHADER_MASK}}
#[cfg(test)]mod tests{use super::*;
 fn ls()->LightSampleInfo{LightSampleInfo{light_type:LIGHT_POINT,
   d:[0.0,0.0,1.0],pdf:0.5,use_caustics:true}}
 fn walk_ok()->MneeWalkResult{MneeWalkResult{eval:ShaderEvalResult::Ok,
   vertex_count:2,throughput:[1.0;3],wo:[0.0,0.0,1.0]}}
 #[test]fn gates(){
   let mut stored=0;
   let r=integrate_surface_mnee(true,Some(ls()),[0.0,0.0,1.0],
       &walk_ok,&mut|_|stored+=1);
   assert_eq!(r,ShaderEvalResult::Ok);assert_eq!(stored,1);
   let mut tri=ls();tri.light_type=LIGHT_TRIANGLE;
   integrate_surface_mnee(true,Some(tri),[0.0,0.0,1.0],
       &walk_ok,&mut|_|stored+=1);
   assert_eq!(stored,1);
   // Transmission direction rejected.
   integrate_surface_mnee(true,Some(ls()),[0.0,0.0,-1.0],
       &walk_ok,&mut|_|stored+=1);
   assert_eq!(stored,1);}
 #[test]fn kernel_outcome(){
   assert_eq!(integrator_intersect_mnee(true,5,&||ShaderEvalResult::Ok),
       MneeKernelOutcome::ShadeSurfaceSorted{shader:5});
   assert_eq!(integrator_intersect_mnee(true,5,
       &||ShaderEvalResult::CacheMiss),
       MneeKernelOutcome::CacheMiss{current_kernel:7});
   assert_eq!(integrator_intersect_mnee(false,5,
       &||ShaderEvalResult::CacheMiss),
       MneeKernelOutcome::ShadeSurfaceSorted{shader:5});}}
