//! Shadow-linking dedicated-light shading: build the special shadow
//! ray to the picked emitter.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_dedicated_light.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str=
    "intern/cycles/kernel/integrator/shade_dedicated_light.h";
pub const ORIGINAL_LINES:u32=247;
pub const STATUS:&str="written";
pub type Spectrum=[f32;3];pub type Vec3=[f32;3];
pub const PRIMITIVE_LAMP:i32=1<<5;
pub const SD_HAS_ONLY_VOLUME:i32=1<<19;
pub const LIGHT_SUN:i32=1;
pub const LIGHTGROUP_NONE:i32=!0;pub const SHADER_NONE:i32=-1;
pub const KERNEL_FEATURE_LIGHT_PASSES:u64=1<<21;
pub const FLAG_SHADOW_FOR_LIGHT_LINKING:u32=1<<25;
pub const K_SHADE_DEDICATED_LIGHT:u32=16;
pub fn scale(s:Spectrum,k:f32)->Spectrum{[s[0]*k,s[1]*k,s[2]*k]}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,
    pub self_object:i32,pub self_prim:i32,
    pub self_light_object:i32,pub self_light_prim:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LightEval{pub eval_fac:f32,pub pdf:f32}
/// Suns evaluate from direction alone; other lamps from intersection.
pub fn shadow_linking_light_eval_from_intersection(light_type:i32,
    sun_eval:&dyn Fn()->LightEval,lamp_eval:&dyn Fn()->LightEval)
    ->LightEval{
    if light_type==LIGHT_SUN{sun_eval()}else{lamp_eval()}}
/// MIS weight: distant (sun) vs lamp forward weighting.
pub fn shadow_linking_light_sample_mis_weight(light_type:i32,
    distant:&dyn Fn()->f32,lamp:&dyn Fn()->f32)->f32{
    if light_type==LIGHT_SUN{distant()}else{lamp()}}
/// Shadow ray setup: tmin stays as the surface bounce configured it,
/// tmax stops at the emitter, self primitives come from the parked
/// last intersection, light self from the picked intersection.
pub fn shadow_linking_setup_ray_from_intersection(ray:&mut Ray,
    isect:&Intersection,last_isect_object:i32,last_isect_prim:i32){
    ray.tmax=isect.t;
    ray.self_object=last_isect_object;
    ray.self_prim=last_isect_prim;
    ray.self_light_object=isect.object;
    ray.self_light_prim=isect.prim;}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ShadeWeights{pub light_weight:f32,pub mis_weight:f32,
    pub light_group:i32,pub shader_id:i32}
/// Lamp branch: zero eval factor or invisible shader means no direct
/// light; otherwise weight = eval * MIS * dedicated hit count.
pub fn shadow_linking_shade_light(light_eval:LightEval,visible:bool,
    mis_weight:f32,dedicated_light_weight:f32,light_group:i32,
    shader_id:i32)->Option<ShadeWeights>{
    if light_eval.eval_fac==0.0{return None;}
    if !visible{return None;}
    Some(ShadeWeights{
        light_weight:light_eval.eval_fac*mis_weight
            *dedicated_light_weight,
        mis_weight,light_group,shader_id})}
/// Emissive-surface branch: volume-only shaders contribute nothing;
/// weight = surface MIS * dedicated hit count.
pub fn shadow_linking_shade_surface_emission(shader_flags:i32,
    mis_weight:f32,dedicated_light_weight:f32,light_group:i32,
    shader_id:i32)->Option<ShadeWeights>{
    if shader_flags&SD_HAS_ONLY_VOLUME!=0{return None;}
    Some(ShadeWeights{light_weight:mis_weight*dedicated_light_weight,
        mis_weight,light_group,shader_id})}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DedicatedShadowSetup{pub ray:Ray,pub light_eval:Spectrum,
    pub light_group:i32,pub bounce_adjust:i32,
    pub store_light_isect:bool,pub shadow_flag:u32,
    pub pass_weights:Option<(Spectrum,Spectrum)>}
/// Full shade step: pick lamp/surface weights, evaluate the constant
/// part of the light shader, branch the shadow path. Bounce is
/// decremented so clamping follows main-path rules; non-constant
/// shaders store the light intersection for the NEE kernel.
#[allow(clippy::too_many_arguments)]
pub fn shadow_linking_shade(isect:&Intersection,mut ray:Ray,
    weights:Option<ShadeWeights>,constant_eval:Spectrum,
    is_constant:bool,last_isect_object:i32,last_isect_prim:i32,
    path_flag:u32,kernel_features:u64,
    pass_diffuse:Spectrum,pass_glossy:Spectrum)
    ->Option<DedicatedShadowSetup>{
    let weights=weights?;
    let light_eval=scale(constant_eval,weights.light_weight);
    if is_zero(light_eval){return None;}
    shadow_linking_setup_ray_from_intersection(&mut ray,isect,
        last_isect_object,last_isect_prim);
    Some(DedicatedShadowSetup{ray,light_eval,
        light_group:weights.light_group,bounce_adjust:-1,
        store_light_isect:!is_constant,
        shadow_flag:path_flag|FLAG_SHADOW_FOR_LIGHT_LINKING,
        pass_weights:if kernel_features&KERNEL_FEATURE_LIGHT_PASSES!=0{
            Some((pass_diffuse,pass_glossy))}else{None}})}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DedicatedShadeOutcome{SurfaceNextKernel{current_kernel:u32}}
/// Kernel entry: shade, restore parked primitives, continue main path.
/// Without shadow linking this kernel must never be scheduled.
pub fn integrator_shade_dedicated_light(feature_enabled:bool,
    shade:&mut dyn FnMut(),restore:&mut dyn FnMut())
    ->DedicatedShadeOutcome{
    if feature_enabled{shade();restore();}
    DedicatedShadeOutcome::SurfaceNextKernel{
        current_kernel:K_SHADE_DEDICATED_LIGHT}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn weights_and_ray_setup(){
   let w=shadow_linking_shade_light(
       LightEval{eval_fac:2.0,pdf:0.5},true,0.25,4.0,3,9).unwrap();
   assert_eq!(w.light_weight,2.0);
   assert!(shadow_linking_shade_light(
       LightEval{eval_fac:0.0,pdf:0.5},true,0.25,4.0,3,9).is_none());
   assert!(shadow_linking_shade_surface_emission(
       SD_HAS_ONLY_VOLUME,0.5,2.0,0,1).is_none());
   let mut ray=Ray{tmin:0.01,..Default::default()};
   let isect=Intersection{t:5.0,prim:7,object:8,..Default::default()};
   shadow_linking_setup_ray_from_intersection(&mut ray,&isect,1,2);
   assert_eq!((ray.tmin,ray.tmax),(0.01,5.0));
   assert_eq!((ray.self_object,ray.self_prim,
               ray.self_light_object,ray.self_light_prim),(1,2,8,7));}
 #[test]fn shade_setup_flags(){
   let isect=Intersection{t:5.0,prim:7,object:8,
       prim_type:PRIMITIVE_LAMP,..Default::default()};
   let w=ShadeWeights{light_weight:2.0,mis_weight:0.5,
       light_group:1,shader_id:3};
   let s=shadow_linking_shade(&isect,Ray::default(),Some(w),
       [1.0;3],false,1,2,0,KERNEL_FEATURE_LIGHT_PASSES,
       [0.5;3],[0.25;3]).unwrap();
   assert_eq!(s.light_eval,[2.0;3]);
   assert_eq!(s.bounce_adjust,-1);
   assert!(s.store_light_isect);
   assert!(s.shadow_flag&FLAG_SHADOW_FOR_LIGHT_LINKING!=0);
   assert!(s.pass_weights.is_some());}}
