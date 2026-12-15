//! Forward light shading and next-event-estimation light evaluation.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_light.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shade_light.h";
pub const ORIGINAL_LINES:u32=288;
pub const STATUS:&str="written";
pub type Spectrum=[f32;3];pub type Vec3=[f32;3];pub type Vec2=[f32;2];
pub const PRIMITIVE_TRIANGLE:i32=1<<0;pub const PRIMITIVE_LAMP:i32=1<<5;
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const VIS_NONE:u32=0;
pub const FLAG_EMISSION:u32=1<<5;
pub const FLAG_SHADOW_FOR_LIGHT_LINKING:u32=1<<25;
pub const KERNEL_FEATURE_LIGHT_TREE:u64=1<<31;
pub const LIGHT_POINT:i32=0;pub const LIGHT_SUN:i32=1;
pub const LIGHT_BACKGROUND:i32=2;pub const LIGHT_AREA:i32=3;
pub const LIGHT_SPOT:i32=4;pub const LIGHT_TRIANGLE:i32=5;
pub const SR_CACHE_MISS:u32=1<<1;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_INTERSECT_SHADOW:u32=3;
pub const K_SHADE_LIGHT_NEE:u32=9;pub const K_SHADE_LIGHT_FORWARD:u32=10;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,k:f32)->Vec3{[a[0]*k,a[1]*k,a[2]*k]}
pub fn mul(a:Spectrum,b:Spectrum)->Spectrum{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalResult{Ok,Empty,CacheMiss}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
/// Forward light hit: advance tmin past the light, evaluate, MIS
/// weight, write emission. Empty on zero factor/eval or invisibility.
pub fn integrate_light_forward(eval_fac:f32,visible:bool,
    shader_eval:Spectrum,eval_result:ShaderEvalResult,mis_weight:f32,
    write:&mut dyn FnMut(Spectrum,f32))->ShaderEvalResult{
    if eval_fac==0.0{return ShaderEvalResult::Empty;}
    if !visible{return ShaderEvalResult::Empty;}
    if eval_result==ShaderEvalResult::CacheMiss{
        return ShaderEvalResult::CacheMiss;}
    let eval=scale3(shader_eval,eval_fac);
    if is_zero(eval){return ShaderEvalResult::Empty;}
    write(eval,mis_weight);
    ShaderEvalResult::Ok}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ForwardOutcome{CacheMiss{current_kernel:u32},
    Terminate{current_kernel:u32},IntersectClosest{next_kernel:u32}}
/// After forward shading the path continues past the light, counted as
/// a transparent bounce so precision re-hits cannot loop forever.
pub fn integrator_shade_light_forward(result:ShaderEvalResult,
    transparent_bounce:&mut i32,transparent_max_bounce:i32)
    ->ForwardOutcome{
    if result==ShaderEvalResult::CacheMiss{
        return ForwardOutcome::CacheMiss{
            current_kernel:K_SHADE_LIGHT_FORWARD};}
    *transparent_bounce+=1;
    if *transparent_bounce>=transparent_max_bounce{
        ForwardOutcome::Terminate{current_kernel:K_SHADE_LIGHT_FORWARD}}
    else{ForwardOutcome::IntersectClosest{
        next_kernel:K_INTERSECT_CLOSEST}}}
/// Recover the NEE intersection: shadow-linked paths stored it;
/// otherwise rebuild from self-light fields, recovering triangle UV
/// from the ray (lamps get zero UV).
pub fn nee_intersection(shadow_linking:bool,stored:Intersection,
    self_light_object:i32,self_light_prim:i32,primitive_type:i32,
    tmax:f32,triangle_uv:&dyn Fn()->Vec2)->Intersection{
    if shadow_linking{return stored;}
    let mut isect=Intersection{t:tmax,u:0.0,v:0.0,
        prim:self_light_prim,object:self_light_object,
        prim_type:primitive_type};
    if primitive_type&PRIMITIVE_TRIANGLE!=0{
        let uv=triangle_uv();isect.u=uv[0];isect.v=uv[1];}
    isect}
/// Point on a lamp for shader setup: distant lights use -D, others
/// ray_P + t*D.
pub fn lamp_sample_point(ray_p:Vec3,ray_d:Vec3,t:f32)->Vec3{
    if t==f32::MAX{scale3(ray_d,-1.0)}
    else{add(ray_p,scale3(ray_d,t))}}
/// NEE light evaluation tail: cache miss, probabilistic termination
/// (only without light tree; with it, zero eval is empty), then
/// throughput *= eval.
pub fn integrate_light_nee(eval:Spectrum,runtime_flag:u32,
    kernel_features:u64,terminate:&dyn Fn()->bool,
    throughput:&mut Spectrum)->ShaderEvalResult{
    if runtime_flag&SR_CACHE_MISS!=0{
        return ShaderEvalResult::CacheMiss;}
    if kernel_features&KERNEL_FEATURE_LIGHT_TREE==0{
        if terminate(){return ShaderEvalResult::Empty;}
    }else if is_zero(eval){return ShaderEvalResult::Empty;}
    *throughput=mul(*throughput,eval);
    ShaderEvalResult::Ok}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NeeOutcome{CacheMiss{current_kernel:u32},
    Terminate{current_kernel:u32},IntersectShadow{next_kernel:u32}}
pub fn integrator_shade_light_nee(result:ShaderEvalResult)->NeeOutcome{
    match result{
        ShaderEvalResult::CacheMiss=>NeeOutcome::CacheMiss{
            current_kernel:K_SHADE_LIGHT_NEE},
        ShaderEvalResult::Empty=>NeeOutcome::Terminate{
            current_kernel:K_SHADE_LIGHT_NEE},
        ShaderEvalResult::Ok=>NeeOutcome::IntersectShadow{
            next_kernel:K_INTERSECT_SHADOW}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn forward_and_bounce_limit(){
   let mut written=None;
   let r=integrate_light_forward(2.0,true,[1.0;3],
       ShaderEvalResult::Ok,0.5,&mut|e,w|written=Some((e,w)));
   assert_eq!(r,ShaderEvalResult::Ok);
   assert_eq!(written,Some(([2.0;3],0.5)));
   let mut bounce=7;
   assert_eq!(integrator_shade_light_forward(
       ShaderEvalResult::Ok,&mut bounce,8),
       ForwardOutcome::Terminate{current_kernel:10});
   assert_eq!(bounce,8);}
 #[test]fn nee_recovery_and_tail(){
   let isect=nee_intersection(false,Intersection::default(),3,4,
       PRIMITIVE_TRIANGLE,5.0,&||[0.25,0.75]);
   assert_eq!((isect.u,isect.v,isect.t),(0.25,0.75,5.0));
   assert_eq!(lamp_sample_point([1.0;3],[0.0,0.0,1.0],f32::MAX),
              [0.0,0.0,-1.0]);
   let mut tp=[2.0;3];
   assert_eq!(integrate_light_nee([0.5;3],0,
       KERNEL_FEATURE_LIGHT_TREE,&||true,&mut tp),
       ShaderEvalResult::Ok);
   assert_eq!(tp,[1.0;3]);
   assert_eq!(integrator_shade_light_nee(ShaderEvalResult::Empty),
       NeeOutcome::Terminate{current_kernel:9});}}
