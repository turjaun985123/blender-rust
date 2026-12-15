//! Transparent shadow shading over recorded intersections, with GPU
//! packed hit-count/resume encoding.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_shadow.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shade_shadow.h";
pub const ORIGINAL_LINES:u32=298;
pub const STATUS:&str="written";
pub type Spectrum=[f32;3];
pub const INTEGRATOR_SHADOW_ISECT_SIZE_CPU:u32=1024;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_GPU:u32=4;
pub const SHADOW_HIT_COUNT_BITS_GPU:u32=12;
pub const SHADOW_HIT_COUNT_MASK_GPU:u32=(1<<SHADOW_HIT_COUNT_BITS_GPU)-1;
pub const SHADOW_RESUME_BITS_GPU:u32=3;
pub const SHADOW_RESUME_MASK_GPU:u32=(1<<SHADOW_RESUME_BITS_GPU)-1;
pub const VOLUME_BOUNDS_MAX:i32=1024;
pub const SD_HAS_ONLY_VOLUME:i32=1<<19;
pub const SR_CACHE_MISS:u32=1<<1;pub const SR_RAY_PORTAL:u32=1<<12;
pub const PRNG_BOUNCE_NUM:u16=16;
pub const K_INTERSECT_SHADOW:u32=3;pub const K_SHADE_SHADOW:u32=15;
pub fn mul(a:Spectrum,b:Spectrum)->Spectrum{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransparentShadowEvalResult{Continue=0,Opaque=1,CacheMiss=2}
/// GPU packs num_hits in 12 bits, resume hit in 3, surface flag in 1;
/// CPU stores the plain count (no cache-miss resume).
pub fn shadow_num_hits_get(packed:u32,gpu:bool)->u32{
    if gpu{packed&SHADOW_HIT_COUNT_MASK_GPU}else{packed}}
pub fn shadow_resume_hit_get(packed:u32,gpu:bool)->u32{
    if gpu{(packed>>SHADOW_HIT_COUNT_BITS_GPU)&SHADOW_RESUME_MASK_GPU}
    else{0}}
pub fn shadow_surface_cache_miss_get(packed:u32,gpu:bool)->bool{
    gpu&&(packed>>(SHADOW_HIT_COUNT_BITS_GPU+SHADOW_RESUME_BITS_GPU))&1!=0}
pub fn shadow_num_hits_pack(num_hits:u32,resume_hit:u32,
    surface_hit:bool,gpu:bool)->u32{
    if gpu{(num_hits&SHADOW_HIT_COUNT_MASK_GPU)
        |((resume_hit&SHADOW_RESUME_MASK_GPU)
          <<SHADOW_HIT_COUNT_BITS_GPU)
        |((surface_hit as u32)
          <<(SHADOW_HIT_COUNT_BITS_GPU+SHADOW_RESUME_BITS_GPU))}
    else{debug_assert!(resume_hit==0&&!surface_hit);num_hits}}
/// More hits exist than were recorded: shadow ray must continue.
pub fn shadow_intersections_has_remaining(packed:u32,gpu:bool,
    isect_size:u32)->bool{
    shadow_num_hits_get(packed,gpu)>=isect_size}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SurfaceShadowState{pub throughput:Spectrum,
    pub transparent_bounce:i32,pub volume_bounds_bounce:i32,
    pub rng_offset:u16,pub packed_num_hits:u32}
/// One transparent surface hit: volume-only shaders count bounds
/// bounces instead of evaluating; portals are opaque; transparency
/// multiplies throughput, zero means opaque.
#[allow(clippy::too_many_arguments)]
pub fn integrate_transparent_surface_shadow(state:&mut SurfaceShadowState,
    num_hits:u32,hit:u32,gpu:bool,shader_flags:i32,runtime_flag:u32,
    transparency:Spectrum)->TransparentShadowEvalResult{
    if shader_flags&SD_HAS_ONLY_VOLUME==0{
        if runtime_flag&SR_CACHE_MISS!=0{
            state.packed_num_hits=
                shadow_num_hits_pack(num_hits,hit,true,gpu);
            return TransparentShadowEvalResult::CacheMiss;}
    }else{
        state.volume_bounds_bounce+=1;
        if state.volume_bounds_bounce>VOLUME_BOUNDS_MAX{
            return TransparentShadowEvalResult::Opaque;}}
    if runtime_flag&SR_RAY_PORTAL!=0{
        return TransparentShadowEvalResult::Opaque;}
    let throughput=mul(state.throughput,transparency);
    if is_zero(throughput){return TransparentShadowEvalResult::Opaque;}
    state.throughput=throughput;
    state.transparent_bounce+=1;
    state.rng_offset=state.rng_offset.wrapping_add(PRNG_BOUNCE_NUM);
    TransparentShadowEvalResult::Continue}
/// Volume segment for hit `hit`: from previous hit (or ray tmin) to
/// this hit (or ray tmax for the final world-volume segment).
pub fn volume_segment_t(hit:u32,num_recorded:u32,ray_tmin:f32,
    ray_tmax:f32,hit_t:&dyn Fn(u32)->f32)->(f32,f32){
    let tmin=if hit==0{ray_tmin}else{hit_t(hit-1)};
    let tmax=if hit<num_recorded{hit_t(hit)}else{ray_tmax};
    (tmin,tmax)}
/// Walk recorded hits plus one final volume segment, resuming after a
/// cache miss (skipping the volume part if the surface missed).
/// Callbacks return per-segment results; first non-Continue wins.
pub fn integrate_transparent_shadow(packed:u32,gpu:bool,isect_size:u32,
    volume:&mut dyn FnMut(u32)->TransparentShadowEvalResult,
    surface:&mut dyn FnMut(u32)->TransparentShadowEvalResult)
    ->TransparentShadowEvalResult{
    let num_hits=shadow_num_hits_get(packed,gpu);
    let num_recorded=num_hits.min(isect_size);
    let resume_hit=shadow_resume_hit_get(packed,gpu);
    let cache_miss_surface=shadow_surface_cache_miss_get(packed,gpu);
    let has_remaining=
        shadow_intersections_has_remaining(packed,gpu,isect_size);
    for hit in resume_hit..num_recorded+1{
        let skip_volume=hit==resume_hit&&cache_miss_surface;
        if !skip_volume&&(hit<num_recorded||!has_remaining){
            let r=volume(hit);
            if r!=TransparentShadowEvalResult::Continue{return r;}}
        if hit<num_recorded{
            let r=surface(hit);
            if r!=TransparentShadowEvalResult::Continue{return r;}}}
    TransparentShadowEvalResult::Continue}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShadeShadowOutcome{CacheMiss{current_kernel:u32},
    Terminate{current_kernel:u32},
    IntersectShadowAgain{next_kernel:u32},
    WriteDirectLightAndTerminate{current_kernel:u32}}
/// Kernel entry: transparent evaluation, then either continue the ray
/// for unrecorded hits or write direct light and terminate.
pub fn integrator_shade_shadow(result:TransparentShadowEvalResult,
    packed:u32,gpu:bool,isect_size:u32)->ShadeShadowOutcome{
    match result{
        TransparentShadowEvalResult::CacheMiss=>
            ShadeShadowOutcome::CacheMiss{current_kernel:K_SHADE_SHADOW},
        TransparentShadowEvalResult::Opaque=>
            ShadeShadowOutcome::Terminate{current_kernel:K_SHADE_SHADOW},
        TransparentShadowEvalResult::Continue=>{
            if shadow_intersections_has_remaining(packed,gpu,isect_size){
                ShadeShadowOutcome::IntersectShadowAgain{
                    next_kernel:K_INTERSECT_SHADOW}}
            else{ShadeShadowOutcome::WriteDirectLightAndTerminate{
                current_kernel:K_SHADE_SHADOW}}}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn packing_round_trip(){
   let p=shadow_num_hits_pack(3000,5,true,true);
   assert_eq!(shadow_num_hits_get(p,true),3000&SHADOW_HIT_COUNT_MASK_GPU);
   assert_eq!(shadow_resume_hit_get(p,true),5);
   assert!(shadow_surface_cache_miss_get(p,true));
   assert_eq!(shadow_num_hits_pack(7,0,false,false),7);
   assert!(shadow_intersections_has_remaining(4,false,4));
   assert!(!shadow_intersections_has_remaining(3,false,4));}
 #[test]fn surface_hit_rules(){
   let mut s=SurfaceShadowState{throughput:[1.0;3],
     transparent_bounce:0,volume_bounds_bounce:0,rng_offset:0,
     packed_num_hits:0};
   assert_eq!(integrate_transparent_surface_shadow(
       &mut s,2,0,true,0,SR_CACHE_MISS,[0.5;3]),
       TransparentShadowEvalResult::CacheMiss);
   assert_eq!(shadow_resume_hit_get(s.packed_num_hits,true),0);
   assert!(shadow_surface_cache_miss_get(s.packed_num_hits,true));
   assert_eq!(integrate_transparent_surface_shadow(
       &mut s,2,0,true,0,SR_RAY_PORTAL,[0.5;3]),
       TransparentShadowEvalResult::Opaque);
   assert_eq!(integrate_transparent_surface_shadow(
       &mut s,2,0,true,0,0,[0.5;3]),
       TransparentShadowEvalResult::Continue);
   assert_eq!(s.throughput,[0.5;3]);
   assert_eq!(s.rng_offset,PRNG_BOUNCE_NUM);}
 #[test]fn walk_resume_skips_volume(){
   let packed=shadow_num_hits_pack(2,1,true,true);
   let mut vols=Vec::new();let mut surfs=Vec::new();
   let r=integrate_transparent_shadow(packed,true,4,
       &mut|h|{vols.push(h);TransparentShadowEvalResult::Continue},
       &mut|h|{surfs.push(h);TransparentShadowEvalResult::Continue});
   assert_eq!(r,TransparentShadowEvalResult::Continue);
   assert_eq!(vols,vec![2]); // final segment only
   assert_eq!(surfs,vec![1]);}}
