//! Background and sun-light forward shading.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_background.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shade_background.h";
pub const ORIGINAL_LINES:u32=288;
pub const STATUS:&str="written";
pub type Spectrum=[f32;3];pub type Vec3=[f32;3];
pub const PRIM_NONE:i32=-1;
pub const VIS_CAMERA:u32=1<<0;
pub const FLAG_EMISSION:u32=1<<5;
pub const FLAG_TRANSPARENT_BACKGROUND:u32=1<<9;
pub const FLAG_SHADOW_CATCHER_BACKGROUND:u32=1<<23;
pub const PATH_MNEE_CULL_LIGHT_CONNECTION:u8=1<<2;
pub const LIGHT_POINT:i32=0;pub const LIGHT_SUN:i32=1;
pub const LIGHT_BACKGROUND:i32=2;pub const LIGHT_AREA:i32=3;
pub const LIGHT_SPOT:i32=4;pub const LIGHT_TRIANGLE:i32=5;
pub const SHADER_USE_MIS:i32=1<<28;
pub const LIGHT_LINK_MASK_ALL:u64=!0;
pub const K_SHADE_BACKGROUND:u32=8;
pub fn average(s:Spectrum)->f32{(s[0]+s[1]+s[2])/3.0}
pub fn scale(s:Spectrum,k:f32)->Spectrum{[s[0]*k,s[1]*k,s[2]*k]}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalResult{Ok,Empty,CacheMiss}
/// Cache-miss resume offset is parked in the unused isect prim field;
/// PRIM_NONE reads back as zero.
pub fn integrator_shade_background_cache_miss_set_resume_offset(
    prim:&mut i32,resume_offset:i32){*prim=resume_offset;}
pub fn integrator_shade_background_cache_miss_get_resume_offset(
    prim:i32)->i32{if prim==PRIM_NONE{0}else{prim}}
/// Background shader evaluation: visibility gate, constant-emission
/// fast path, importance-map dD clamp for non-camera rays.
pub fn integrator_eval_background_shader(visible:bool,
    constant_emission:Option<Spectrum>,path_visibility:u32,ray_dd:f32,
    clamp_dd:&dyn Fn(f32)->f32,
    eval:&dyn Fn(f32)->(Spectrum,bool))->(Spectrum,ShaderEvalResult){
    if !visible{return([0.0;3],ShaderEvalResult::Empty);}
    if let Some(l)=constant_emission{return(l,ShaderEvalResult::Ok);}
    let dd=if path_visibility&VIS_CAMERA==0{clamp_dd(ray_dd)}
           else{ray_dd};
    let(l,cache_miss)=eval(dd);
    (l,if cache_miss{ShaderEvalResult::CacheMiss}
       else{ShaderEvalResult::Ok})}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BackgroundWrite{pub l:Spectrum,pub transparent:f32,
    pub is_transparent_ray:bool}
/// Decide whether the background shader needs evaluating at all:
/// transparent-background rays only need it for the background pass,
/// and MNEE-culled paths skip caustic background lights.
pub fn background_eval_needed(transparent_background:bool,
    path_flag:u32,passes_enabled:bool,background_pass:bool,
    mnee_cull:bool,background_use_mis:bool,
    has_caustic_background_light:bool)->(bool,bool){
    let is_transparent_ray=transparent_background
        &&path_flag&FLAG_TRANSPARENT_BACKGROUND!=0;
    let mut eval=true;
    if is_transparent_ray{
        eval=passes_enabled&&background_pass;}
    if mnee_cull&&background_use_mis&&has_caustic_background_light{
        eval=false;}
    (eval,is_transparent_ray)}
/// Integrate background: evaluate, apply AO factor and MIS weight,
/// write colour plus transparency. Cache miss parks num_lights as the
/// resume offset (sun loop already done).
#[allow(clippy::too_many_arguments)]
pub fn integrate_background(eval_background:bool,is_transparent_ray:bool,
    throughput:Spectrum,ao_bounce:bool,ao_factor:f32,mis_weight:f32,
    num_lights:i32,prim:&mut i32,
    eval:&dyn Fn()->(Spectrum,ShaderEvalResult),
    write:&mut dyn FnMut(BackgroundWrite))->ShaderEvalResult{
    let transparent=if is_transparent_ray{average(throughput)}else{0.0};
    let mut l=[0.0;3];
    if eval_background{
        let(result_l,result)=eval();
        if result==ShaderEvalResult::CacheMiss{
            integrator_shade_background_cache_miss_set_resume_offset(
                prim,num_lights);
            return ShaderEvalResult::CacheMiss;}
        l=result_l;
        if ao_bounce{l=scale(l,ao_factor);}
        l=scale(l,mis_weight);}
    write(BackgroundWrite{l,transparent,
        is_transparent_ray});
    ShaderEvalResult::Ok}
#[derive(Clone,Copy,Debug)]
pub struct SunLight{pub light_type:i32,pub shader_id:i32,
    pub eval_fac:f32,pub pdf:f32,pub object_id:i32,
    pub shadow_set_membership:u64,pub use_caustics:bool,
    pub visible:bool,pub light_link_match:bool}
/// Sun lights are forward-evaluated here (they have no geometry to
/// hit). Resume offset skips lamps already done before a cache miss;
/// each surviving sun is MIS-weighted and written as emission.
#[allow(clippy::too_many_arguments)]
pub fn integrate_sun_lights(lights:&[SunLight],prim:&mut i32,
    path_visibility:u32,mnee_cull:bool,
    eval_shader:&dyn Fn(usize)->(Spectrum,ShaderEvalResult),
    mis_weight:&dyn Fn(usize,f32)->f32,
    write:&mut dyn FnMut(usize,Spectrum,f32))->ShaderEvalResult{
    let mut lamp_offset=-1i32;
    for(lamp,klight)in lights.iter().enumerate(){
        if klight.light_type!=LIGHT_SUN
            ||klight.shader_id&SHADER_USE_MIS==0{continue;}
        if klight.eval_fac==0.0{continue;}
        if lamp_offset<0{
            lamp_offset=
                integrator_shade_background_cache_miss_get_resume_offset(
                    *prim);}
        if (lamp as i32)<lamp_offset{continue;}
        if !klight.visible{continue;}
        if path_visibility&VIS_CAMERA==0&&!klight.light_link_match{
            continue;}
        if klight.shadow_set_membership!=LIGHT_LINK_MASK_ALL{continue;}
        if mnee_cull&&klight.use_caustics{continue;}
        let(shader_eval,result)=eval_shader(lamp);
        if result==ShaderEvalResult::CacheMiss{
            integrator_shade_background_cache_miss_set_resume_offset(
                prim,lamp as i32);
            return ShaderEvalResult::CacheMiss;}
        let eval=scale(shader_eval,klight.eval_fac);
        if is_zero(eval){continue;}
        let w=mis_weight(lamp,klight.pdf);
        write(lamp,eval,w);}
    ShaderEvalResult::Ok}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BackgroundOutcome{CacheMiss{current_kernel:u32},
    /// Shadow-catcher background fill: clear flag, keep tracing.
    ContinueShadowCatcher,Terminate{current_kernel:u32}}
/// Kernel entry: suns first, then background; shadow-catcher fill
/// continues the path instead of terminating it.
pub fn integrator_shade_background(
    sun_result:ShaderEvalResult,background_result:ShaderEvalResult,
    path_flag:&mut u32)->BackgroundOutcome{
    if sun_result==ShaderEvalResult::CacheMiss
        ||background_result==ShaderEvalResult::CacheMiss{
        return BackgroundOutcome::CacheMiss{
            current_kernel:K_SHADE_BACKGROUND};}
    if *path_flag&FLAG_SHADOW_CATCHER_BACKGROUND!=0{
        *path_flag&=!FLAG_SHADOW_CATCHER_BACKGROUND;
        return BackgroundOutcome::ContinueShadowCatcher;}
    BackgroundOutcome::Terminate{current_kernel:K_SHADE_BACKGROUND}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn resume_offset_and_eval_gates(){
   let mut prim=PRIM_NONE;
   assert_eq!(integrator_shade_background_cache_miss_get_resume_offset(
       prim),0);
   integrator_shade_background_cache_miss_set_resume_offset(&mut prim,7);
   assert_eq!(integrator_shade_background_cache_miss_get_resume_offset(
       prim),7);
   let(eval,transp)=background_eval_needed(true,
       FLAG_TRANSPARENT_BACKGROUND,false,false,false,false,false);
   assert!(!eval&&transp);
   let(eval,_)=background_eval_needed(false,0,true,true,
       true,true,true);
   assert!(!eval);}
 #[test]fn sun_loop_skips_and_resumes(){
   let sun=|fac:f32|SunLight{light_type:LIGHT_SUN,
     shader_id:SHADER_USE_MIS,eval_fac:fac,pdf:0.5,object_id:1,
     shadow_set_membership:LIGHT_LINK_MASK_ALL,use_caustics:false,
     visible:true,light_link_match:true};
   let lights=[sun(1.0),sun(0.0),sun(2.0)];
   let mut prim=2; // resume at lamp 2
   let mut written=Vec::new();
   let r=integrate_sun_lights(&lights,&mut prim,VIS_CAMERA,false,
       &|_|([1.0;3],ShaderEvalResult::Ok),&|_,_|0.5,
       &mut|lamp,eval,w|written.push((lamp,eval,w)));
   assert_eq!(r,ShaderEvalResult::Ok);
   assert_eq!(written,vec![(2,[2.0;3],0.5)]);}
 #[test]fn outcome_shadow_catcher_continues(){
   let mut flag=FLAG_SHADOW_CATCHER_BACKGROUND;
   assert_eq!(integrator_shade_background(ShaderEvalResult::Ok,
       ShaderEvalResult::Ok,&mut flag),
       BackgroundOutcome::ContinueShadowCatcher);
   assert_eq!(flag,0);}}
