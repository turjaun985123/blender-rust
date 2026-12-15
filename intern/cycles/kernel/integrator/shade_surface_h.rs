//! Surface shading: setup, holdout, emission, direct light, BSDF/
//! BSSRDF bounce, AO, termination and kernel scheduling.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_surface.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shade_surface.h";
pub const ORIGINAL_LINES:u32=969;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const PRIMITIVE_TRIANGLE:i32=1<<0;
pub const PRIMITIVE_MOTION_TRIANGLE:i32=(1<<0)|(1<<7);
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const SD_OBJECT_HOLDOUT_MASK:u32=1<<0;
pub const SD_OBJECT_TRANSFORM_APPLIED:u32=1<<2;
pub const SD_OBJECT_CAUSTICS_CASTER:u32=1<<9;
pub const SD_HAS_ONLY_VOLUME:i32=1<<19;
pub const SD_HAS_BSSRDF_BUMP:i32=1<<21;
pub const SR_CACHE_MISS:u32=1<<1;pub const SR_EMISSION:u32=1<<2;
pub const SR_BSDF:u32=1<<3;pub const SR_BSDF_HAS_EVAL:u32=1<<4;
pub const SR_BSSRDF:u32=1<<5;pub const SR_HOLDOUT:u32=1<<6;
pub const SR_BSDF_HAS_DISPERSION:u32=1<<13;
pub const VIS_CAMERA:u32=1<<0;
pub const FLAG_TRANSPARENT_BACKGROUND:u32=1<<9;
pub const FLAG_TERMINATE_ON_NEXT_SURFACE:u32=1<<10;
pub const FLAG_SUBSURFACE:u32=(1<<14)|(1<<15)|(1<<16);
pub const FLAG_SHADOW_CATCHER_PASS:u32=1<<22;
pub const FLAG_SHADOW_FOR_AO:u32=1<<20;
pub const FLAG_SURFACE_PASS:u32=1<<18;pub const FLAG_VOLUME_PASS:u32=1<<19;
pub const FLAG_ANY_PASS:u32=FLAG_SURFACE_PASS|FLAG_VOLUME_PASS;
pub const LABEL_NONE:i32=0;pub const LABEL_TRANSMIT:i32=1;
pub const LABEL_TRANSPARENT:i32=32;pub const LABEL_RAY_PORTAL:i32=512;
pub const LABEL_SUBSURFACE_SCATTER:i32=256;pub const LABEL_CACHE_MISS:i32=1024;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_AO_ADDITIVE:u64=1<<23;
pub const KERNEL_FEATURE_MNEE:u64=1<<24;
pub const KERNEL_FEATURE_LIGHT_PASSES:u64=1<<21;
pub const KERNEL_FEATURE_LIGHT_TREE:u64=1<<31;
pub const KERNEL_FEATURE_SHADOW_LINKING:u64=1<<29;
pub const PATH_MNEE_SAMPLED:u8=1<<3;
pub const LIGHT_TRIANGLE:i32=5;
pub const LIGHT_LINK_MASK_ALL:u64=!0;
pub const PRNG_LIGHT:i32=1;pub const PRNG_SURFACE_BSDF:i32=3;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_INTERSECT_SUBSURFACE:u32=4;
pub const K_INTERSECT_SHADOW:u32=3;pub const K_SHADE_SURFACE:u32=11;
pub const K_SHADE_SURFACE_RAYTRACE:u32=12;
pub const K_SHADOW_PATH_MNEE_PENDING:u32=17;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,k:f32)->Vec3{[a[0]*k,a[1]*k,a[2]*k]}
pub fn mul(a:Spectrum,b:Spectrum)->Spectrum{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Vec3)->f32{dot(a,a)}
pub fn length(a:Vec3)->f32{len2(a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);
    if l>0.0{scale3(a,1.0/l)}else{a}}
pub fn average(s:Spectrum)->f32{(s[0]+s[1]+s[2])/3.0}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalResult{Ok,Empty,CacheMiss}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ShaderData{pub p:Vec3,pub n:Vec3,pub ng:Vec3,
    pub prim_type:i32,pub object:i32,pub prim:i32,pub shader:i32,
    pub object_flag:u32,pub shader_flag:i32,pub runtime_flag:u32,
    pub ray_length:f32,pub time:f32}
/// Ray offset against neighbour-triangle self hits: only triangles
/// need it, and only when the watertight self test would miss.
pub fn integrate_surface_ray_offset(sd:&ShaderData,ray_p:Vec3,
    self_intersects:bool,offset:&dyn Fn(Vec3,Vec3)->Vec3)->Vec3{
    if sd.prim_type&PRIMITIVE_TRIANGLE==0{return ray_p;}
    if self_intersects{ray_p}else{offset(ray_p,sd.ng)}}
/// Holdout: write transparency, stop when fully holdout. Only on
/// transparent-background (primary) rays.
pub fn integrate_surface_holdout(sd:&ShaderData,path_flag:u32,
    holdout_weight:Spectrum,throughput:Spectrum,
    write:&mut dyn FnMut(f32))->bool{
    if (sd.runtime_flag&SR_HOLDOUT!=0
        ||sd.object_flag&SD_OBJECT_HOLDOUT_MASK!=0)
        &&path_flag&FLAG_TRANSPARENT_BACKGROUND!=0{
        let transparent=average(mul(holdout_weight,throughput));
        write(transparent);
        if holdout_weight==[1.0;3]{return false;}}
    true}
/// Emission write, suppressed for light-linked-away objects and for
/// shadow-linked emitters on indirect rays (dedicated rays do those).
#[allow(clippy::too_many_arguments)]
pub fn integrate_surface_emission(path_visibility:u32,
    light_link_match:bool,shadow_linking:bool,
    shadow_set_membership:u64,emission:Spectrum,mis_weight:f32,
    write:&mut dyn FnMut(Spectrum,f32)){
    if path_visibility&VIS_CAMERA==0&&!light_link_match{return;}
    if shadow_linking&&path_visibility&VIS_CAMERA==0
        &&shadow_set_membership!=LIGHT_LINK_MASK_ALL{return;}
    write(emission,mis_weight);}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PortalResult{pub label:i32,pub ray_p:Vec3,pub ray_d:Vec3,
    pub unset_object:bool,pub throughput_scale:Spectrum}
/// Ray portal: pick probability from closure sample weights; moving
/// the origin unsets the current object so it can be hit again.
pub fn integrate_surface_ray_portal(sd_p:Vec3,portal_p:Vec3,
    portal_d:Vec3,portal_weight:Spectrum,portal_sample_weight:f32,
    closure_sample_weights:&[f32],is_bsdf_or_bssrdf:&[bool],
    offset_p:Vec3)->Option<PortalResult>{
    let sum:f32=closure_sample_weights.iter()
        .zip(is_bsdf_or_bssrdf)
        .filter(|(_,b)|**b).map(|(w,_)|*w).sum();
    if sum<=0.0{return None;}
    let moved=len2(sub(sd_p,portal_p))>1e-9;
    let pick_pdf=portal_sample_weight/sum;
    Some(PortalResult{label:LABEL_TRANSMIT|LABEL_RAY_PORTAL,
        ray_p:if moved{portal_p}else{offset_p},ray_d:portal_d,
        unset_object:moved,
        throughput_scale:scale3(portal_weight,1.0/pick_pdf)})}
/// Shadow-path bounce adjustments when MNEE vertices are reused:
/// transmission += count-1, diffuse += 1, bounce += count.
pub fn mnee_shadow_bounce_adjust(vertex_count:i32)
    ->(i32,i32,i32){
    if vertex_count>0{(vertex_count-1,1,vertex_count)}else{(0,0,0)}}
/// Next shadow kernel: constant light shaders skip NEE evaluation.
pub fn direct_light_shadow_next_kernel(constant_light:bool)->u32{
    if constant_light{K_INTERSECT_SHADOW}else{9}}
#[derive(Clone,Copy,Debug)]
pub struct DirectLightInput{pub use_direct_light:bool,
    pub runtime_flag:u32,pub mnee_sampled:bool,
    pub light_sampled:bool,pub light_pdf:f32,pub light_d:Vec3,
    pub sd_n:Vec3,pub sd_ng:Vec3,pub light_prim:i32,
    pub light_object:i32,pub sd_prim:i32,pub sd_object:i32,
    pub object_flag:u32,pub light_type:i32,pub light_use_caustics:bool,
    pub mnee_vertex_count:i32,pub bsdf_eval:Spectrum,
    pub bsdf_pdf:f32,pub light_eval:Spectrum,pub light_eval_fac:f32,
    pub constant_light:bool}
/// Direct-light decision core: gates, self-light skip, caustic-caster
/// skip, MIS-weighted BSDF evaluation, termination. Returns the
/// shadow throughput spectrum to branch, or Empty/CacheMiss.
pub fn integrate_surface_direct_light(input:&DirectLightInput,
    kernel_features:u64,mis_weight:&dyn Fn(f32,f32)->f32,
    terminate:&dyn Fn(Spectrum)->bool)
    ->Result<Spectrum,ShaderEvalResult>{
    if !(input.use_direct_light
        &&input.runtime_flag&SR_BSDF_HAS_EVAL!=0){
        return Err(ShaderEvalResult::Empty);}
    if !input.mnee_sampled&&!input.light_sampled{
        return Err(ShaderEvalResult::Empty);}
    debug_assert!(input.light_pdf!=0.0);
    let is_transmission=dot(input.light_d,input.sd_n)<0.0;
    if input.light_prim!=PRIM_NONE
        &&input.light_prim==input.sd_prim
        &&input.light_object==input.sd_object{
        let ng=if is_transmission{scale3(input.sd_ng,-1.0)}
               else{input.sd_ng};
        if dot(input.light_d,ng)>0.0{
            return Err(ShaderEvalResult::Empty);}}
    if kernel_features&KERNEL_FEATURE_MNEE!=0
        &&input.mnee_vertex_count==0&&is_transmission
        &&input.object_flag&SD_OBJECT_CAUSTICS_CASTER!=0
        &&input.light_type!=LIGHT_TRIANGLE
        &&input.light_use_caustics{
        return Err(ShaderEvalResult::Empty);}
    let spectrum=if input.mnee_vertex_count>0{
        // light_eval already carries MNEE throughput here.
        let s=mul(input.bsdf_eval,input.light_eval);
        if is_zero(s){return Err(ShaderEvalResult::Empty);}
        s
    }else{
        let w=mis_weight(input.light_pdf,input.bsdf_pdf);
        let s=scale3(mul(input.bsdf_eval,input.light_eval),
            input.light_eval_fac/input.light_pdf*w);
        if input.constant_light
            &&kernel_features&KERNEL_FEATURE_LIGHT_TREE==0{
            if terminate(s){return Err(ShaderEvalResult::Empty);}}
        else if is_zero(s){return Err(ShaderEvalResult::Empty);}
        s};
    Ok(spectrum)}
/// Pass weights for the shadow path: indirect bounces reuse earlier
/// weights; direct light uses this bounce's BSDF split and marks the
/// surface pass.
pub fn direct_light_pass_weights(shadow_flag:u32,
    path_diffuse:Spectrum,path_glossy:Spectrum,
    bsdf_diffuse:Spectrum,bsdf_glossy:Spectrum)
    ->(u32,Spectrum,Spectrum){
    if shadow_flag&FLAG_ANY_PASS!=0{
        (shadow_flag,path_diffuse,path_glossy)}
    else{(shadow_flag|FLAG_SURFACE_PASS,bsdf_diffuse,bsdf_glossy)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BounceResult{pub label:i32,pub ray_p:Vec3,pub ray_d:Vec3,
    pub tmin:f32,pub throughput_scale:Spectrum,pub mis_pdf:f32,
    pub unguided_pdf:f32}
/// BSDF bounce core given a sampled closure: transparent only moves
/// tmin; otherwise new origin/direction, throughput /= pdf. Guided
/// sampling tracks unguided pdf for Russian roulette.
#[allow(clippy::too_many_arguments)]
pub fn integrate_surface_bsdf_bounce(sd:&ShaderData,label:i32,
    bsdf_eval:Spectrum,bsdf_wo:Vec3,bsdf_pdf:f32,mis_pdf:f32,
    unguided_pdf:f32,offset_p:Vec3,
    t_offset:&dyn Fn(f32)->f32)->Option<BounceResult>{
    if sd.runtime_flag&(SR_BSDF|SR_BSSRDF)==0{return None;}
    if bsdf_pdf==0.0||is_zero(bsdf_eval){return None;}
    if label&LABEL_TRANSPARENT!=0{
        Some(BounceResult{label,ray_p:sd.p,ray_d:bsdf_wo,
            tmin:t_offset(sd.ray_length),
            throughput_scale:scale3(bsdf_eval,1.0/bsdf_pdf),
            mis_pdf,unguided_pdf})
    }else{
        Some(BounceResult{label,ray_p:offset_p,
            ray_d:normalize(bsdf_wo),tmin:0.0,
            throughput_scale:scale3(bsdf_eval,1.0/bsdf_pdf),
            mis_pdf,unguided_pdf})}}
/// Volume-only surface: pass through, counting volume-bounds bounces.
pub fn integrate_surface_volume_only_bounce(volume_next_ok:bool,
    ray_length:f32,t_offset:&dyn Fn(f32)->f32)->Option<(i32,f32)>{
    if !volume_next_ok{return None;}
    Some((LABEL_TRANSMIT|LABEL_TRANSPARENT,t_offset(ray_length)))}
/// Termination at the surface: divide throughput by continuation
/// probability exactly once, here.
pub fn integrate_surface_terminate(path_flag:u32,
    continuation_probability:f32,throughput:&mut Spectrum)->bool{
    let prob=if path_flag&FLAG_TERMINATE_ON_NEXT_SURFACE!=0{0.0}
             else{continuation_probability};
    if prob==0.0{return true;}
    if prob!=1.0{
        for c in throughput.iter_mut(){*c/=prob;}}
    false}
/// AO branch decision: additive AO or camera rays only, never for
/// shadow-catcher split paths.
pub fn integrate_surface_ao_needed(kernel_features:u64,
    path_visibility:u32,path_flag:u32)->bool{
    if kernel_features&KERNEL_FEATURE_AO_ADDITIVE==0
        &&path_visibility&VIS_CAMERA==0{return false;}
    if path_flag&FLAG_SHADOW_CATCHER_PASS!=0{return false;}
    true}
/// Whether shader evaluation can be skipped at a BSSRDF exit point
/// without bump mapping.
pub fn surface_eval_needed(path_flag:u32,shader_flag:i32)->bool{
    path_flag&FLAG_SUBSURFACE==0
        ||shader_flag&SD_HAS_BSSRDF_BUMP!=0}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SurfaceOutcome{CacheMiss{current_kernel:u32},
    Terminate{current_kernel:u32},
    NextKernel{next_kernel:u32},
    ShadowLinkingIntersect{current_kernel:u32}}
/// Next kernel after surface shading (subsurface vs closest).
pub fn integrator_shade_surface_next_kernel(path_flag:u32)->u32{
    if path_flag&FLAG_SUBSURFACE!=0{K_INTERSECT_SUBSURFACE}
    else{K_INTERSECT_CLOSEST}}
/// Kernel entry tail: cache miss, MNEE slot cleanup, termination,
/// shadow-linking detour (not on transparent/BSSRDF bounces), next.
pub fn integrator_shade_surface(continue_label:i32,path_flag:u32,
    current_kernel:u32,shadow_linking_scheduled:bool)
    ->SurfaceOutcome{
    if continue_label==LABEL_CACHE_MISS{
        return SurfaceOutcome::CacheMiss{current_kernel};}
    if continue_label==LABEL_NONE{
        return SurfaceOutcome::Terminate{current_kernel};}
    if continue_label&(LABEL_TRANSPARENT|LABEL_SUBSURFACE_SCATTER)==0
        &&shadow_linking_scheduled{
        return SurfaceOutcome::ShadowLinkingIntersect{current_kernel};}
    SurfaceOutcome::NextKernel{
        next_kernel:integrator_shade_surface_next_kernel(path_flag)}}
/// Raytrace variant uses the full node mask and its own kernel id.
pub fn integrator_shade_surface_raytrace(continue_label:i32,
    path_flag:u32,shadow_linking_scheduled:bool)->SurfaceOutcome{
    integrator_shade_surface(continue_label,path_flag,
        K_SHADE_SURFACE_RAYTRACE,shadow_linking_scheduled)}
/// MNEE cleanup: clear sampled flag; terminate the pending slot if it
/// was not reused for the shadow trace.
pub fn mnee_cleanup(mnee_flag:&mut u8,shadow_queued_kernel:u32)->bool{
    if *mnee_flag&PATH_MNEE_SAMPLED==0{return false;}
    *mnee_flag&=!PATH_MNEE_SAMPLED;
    shadow_queued_kernel==K_SHADOW_PATH_MNEE_PENDING}
#[cfg(test)]mod tests{use super::*;
 fn sd()->ShaderData{ShaderData{p:[0.0;3],n:[0.0,0.0,1.0],
   ng:[0.0,0.0,1.0],prim_type:PRIMITIVE_TRIANGLE,object:1,prim:2,
   shader:3,object_flag:0,shader_flag:0,runtime_flag:SR_BSDF,
   ray_length:5.0,time:0.0}}
 #[test]fn holdout_and_terminate(){
   let mut s=sd();s.runtime_flag|=SR_HOLDOUT;
   let mut written=None;
   assert!(!integrate_surface_holdout(&s,
       FLAG_TRANSPARENT_BACKGROUND,[1.0;3],[0.6;3],
       &mut|t|written=Some(t)));
   assert_eq!(written,Some(0.6));
   let mut tp=[1.0;3];
   assert!(!integrate_surface_terminate(0,0.5,&mut tp));
   assert_eq!(tp,[2.0;3]);
   assert!(integrate_surface_terminate(
       FLAG_TERMINATE_ON_NEXT_SURFACE,0.5,&mut tp));}
 #[test]fn portal_and_bounce(){
   let r=integrate_surface_ray_portal([0.0;3],[1.0,0.0,0.0],
       [0.0,0.0,1.0],[2.0;3],1.0,&[1.0,3.0],&[true,true],
       [0.0;3]).unwrap();
   assert_eq!(r.label,LABEL_TRANSMIT|LABEL_RAY_PORTAL);
   assert!(r.unset_object);
   assert_eq!(r.throughput_scale,[8.0;3]); // 2 / (1/4)
   let b=integrate_surface_bsdf_bounce(&sd(),2,[0.5;3],
       [0.0,0.0,2.0],0.25,0.25,0.25,[0.0;3],&|t|t+0.001).unwrap();
   assert_eq!(b.throughput_scale,[2.0;3]);
   assert_eq!(b.ray_d,[0.0,0.0,1.0]);}
 #[test]fn direct_light_and_outcome(){
   let input=DirectLightInput{use_direct_light:true,
     runtime_flag:SR_BSDF_HAS_EVAL,mnee_sampled:false,
     light_sampled:true,light_pdf:0.5,light_d:[0.0,0.0,1.0],
     sd_n:[0.0,0.0,1.0],sd_ng:[0.0,0.0,1.0],light_prim:9,
     light_object:8,sd_prim:2,sd_object:1,object_flag:0,
     light_type:0,light_use_caustics:false,mnee_vertex_count:0,
     bsdf_eval:[1.0;3],bsdf_pdf:0.5,light_eval:[1.0;3],
     light_eval_fac:1.0,constant_light:true};
   let s=integrate_surface_direct_light(&input,0,
       &|_,_|0.5,&|_|false).unwrap();
   assert_eq!(s,[1.0;3]); // 1 * 1/0.5 * 0.5
   assert_eq!(integrator_shade_surface(LABEL_NONE,0,
       K_SHADE_SURFACE,false),
       SurfaceOutcome::Terminate{current_kernel:11});
   assert_eq!(integrator_shade_surface(2,FLAG_SUBSURFACE,
       K_SHADE_SURFACE,false),
       SurfaceOutcome::NextKernel{next_kernel:K_INTERSECT_SUBSURFACE});
   assert_eq!(mnee_shadow_bounce_adjust(3),(2,1,3));}}
