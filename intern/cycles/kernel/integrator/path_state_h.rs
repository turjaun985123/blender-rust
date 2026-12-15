//! Path state initialization, bounce transitions, visibility, Russian
//! roulette probability and RNG dimension handling.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/path_state.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/path_state.h";
pub const ORIGINAL_LINES:u32=457;
pub const STATUS:&str="written";
pub type Vec2=[f32;2];pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const PRNG_BOUNCE_NUM:u16=16;
pub const PRNG_LIGHT_TERMINATE:i32=2;
pub const VOLUME_BOUNDS_MAX:u32=1024;
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const PRIMITIVE_NONE:i32=0;pub const SHADER_NONE:i32=-1;
pub const KERNEL_FEATURE_NODE_PORTAL:u64=1<<10;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_PATH_GUIDING:u64=1<<25;
pub const KERNEL_FEATURE_DENOISING:u64=1<<30;
pub const KERNEL_FEATURE_LIGHT_LINKING:u64=1<<28;
pub const VIS_NONE:u8=0;pub const VIS_CAMERA:u8=1<<0;
pub const VIS_TRANSMIT:u8=1<<1;pub const VIS_DIFFUSE:u8=1<<2;
pub const VIS_GLOSSY:u8=1<<3;pub const VIS_VOLUME_SCATTER:u8=1<<4;
pub const VIS_SHADOW_OPAQUE:u8=1<<5;pub const VIS_SHADOW_TRANSPARENT:u8=1<<6;
pub const VIS_SHADOW:u8=VIS_SHADOW_OPAQUE|VIS_SHADOW_TRANSPARENT;
pub const VIS_ALL:u8=(1<<7)-1;pub const VIS_RAYCAST:u8=1<<7;
pub const FLAG_REFLECT:u32=1<<0;pub const FLAG_SINGULAR:u32=1<<1;
pub const FLAG_TRANSPARENT:u32=1<<2;pub const FLAG_IMPORTANCE_BAKE:u32=1<<3;
pub const FLAG_DIFFUSE_ANCESTOR:u32=1<<4;pub const FLAG_EMISSION:u32=1<<5;
pub const FLAG_MIS_HAD_TRANSMISSION:u32=1<<6;pub const FLAG_MIS_SKIP:u32=1<<7;
pub const FLAG_TRANSPARENT_BACKGROUND:u32=1<<9;
pub const FLAG_TERMINATE_ON_NEXT_SURFACE:u32=1<<10;
pub const FLAG_TERMINATE_AFTER_TRANSPARENT:u32=1<<12;
pub const FLAG_SURFACE_PASS:u32=1<<18;pub const FLAG_VOLUME_PASS:u32=1<<19;
pub const FLAG_ANY_PASS:u32=FLAG_SURFACE_PASS|FLAG_VOLUME_PASS;
pub const FLAG_SHADOW_CATCHER_PASS:u32=1<<22;
pub const FLAG_VOLUME_PRIMARY_TRANSMIT:u32=1<<24;
pub const FLAG_DENOISING_FEATURES:u32=1<<17;
pub const FLAG_SPECTRAL:u32=1<<27;
pub const LABEL_NONE:i32=0;pub const LABEL_TRANSMIT:i32=1;
pub const LABEL_REFLECT:i32=2;pub const LABEL_DIFFUSE:i32=4;
pub const LABEL_GLOSSY:i32=8;pub const LABEL_SINGULAR:i32=16;
pub const LABEL_TRANSPARENT:i32=32;pub const LABEL_VOLUME_SCATTER:i32=64;
pub const LABEL_TRANSMIT_TRANSPARENT:i32=128;
pub const LABEL_SUBSURFACE_SCATTER:i32=256;pub const LABEL_RAY_PORTAL:i32=512;
pub const LABEL_CACHE_MISS:i32=1024;
pub const SR_RAY_PORTAL:u32=1<<12;pub const SR_BSDF_HAS_TRANSMISSION:u32=1<<11;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PathState{
    pub render_pixel_index:u32,pub sample:u32,pub bounce:u16,
    pub transparent_bounce:u16,pub diffuse_bounce:u16,
    pub glossy_bounce:u16,pub transmission_bounce:u16,
    pub volume_bounce:u16,pub volume_bounds_bounce:u16,
    pub portal_bounce:u16,pub queued_kernel:u16,pub rng_pixel:u32,
    pub rng_offset:u16,pub visibility:u8,pub flag:u32,pub mnee:u8,
    pub optical_depth:f32,pub mis_ray_pdf:f32,pub mis_ray_object:i32,
    pub min_ray_pdf:f32,pub continuation_probability:f32,
    pub throughput:Spectrum,pub unguided_throughput:f32,
    pub isect_object:i32,pub isect_prim:i32,pub isect_type:i32,
    pub volume_stack:[(i32,i32);2],pub shadow_queued_kernel:u16,
    pub ao_queued_kernel:u16}
#[derive(Clone,Copy,Debug,Default)]
pub struct IntegratorLimits{pub max_bounce:i32,pub max_diffuse_bounce:i32,
    pub max_glossy_bounce:i32,pub max_transmission_bounce:i32,
    pub max_volume_bounce:i32,pub transparent_max_bounce:i32,
    pub transparent_min_bounce:i32,pub min_bounce:i32,
    pub ao_bounces:i32,pub light_inv_rr_threshold:f32}
/// Terminated queues, for early outputs and shadow-catcher splits.
pub fn path_state_init_queues(state:&mut PathState,gpu:bool){
    state.queued_kernel=0;
    if !gpu{state.shadow_queued_kernel=0;state.ao_queued_kernel=0;}}
/// Minimal init for early buffer access: pixel index from tile layout.
pub fn path_state_init(state:&mut PathState,tile_offset:u32,
    tile_stride:u32,x:i32,y:i32,gpu:bool){
    state.render_pixel_index=
        tile_offset.wrapping_add(x as u32).wrapping_add(
            (y as u32).wrapping_mul(tile_stride));
    path_state_init_queues(state,gpu);}
/// Full integrator init for a fresh camera path.
pub fn path_state_init_integrator(state:&mut PathState,sample:i32,
    rng_pixel:u32,throughput:Spectrum,kernel_features:u64,
    background_object:i32,background_volume_shader:i32){
    state.sample=sample as u32;
    state.bounce=0;state.diffuse_bounce=0;state.glossy_bounce=0;
    state.transmission_bounce=0;state.transparent_bounce=0;
    state.volume_bounce=0;state.volume_bounds_bounce=0;
    if kernel_features&KERNEL_FEATURE_NODE_PORTAL!=0{
        state.portal_bounce=0;}
    state.rng_pixel=rng_pixel;
    state.rng_offset=PRNG_BOUNCE_NUM;
    state.visibility=VIS_CAMERA;
    state.flag=FLAG_MIS_SKIP|FLAG_TRANSPARENT_BACKGROUND;
    state.mis_ray_pdf=0.0;state.min_ray_pdf=f32::MAX;
    state.continuation_probability=1.0;
    state.throughput=throughput;state.optical_depth=0.0;
    if kernel_features&KERNEL_FEATURE_PATH_GUIDING!=0{
        state.unguided_throughput=1.0;}
    state.mnee=0;
    state.isect_object=OBJECT_NONE;state.isect_prim=PRIM_NONE;
    state.isect_type=PRIMITIVE_NONE;
    if kernel_features&KERNEL_FEATURE_VOLUME!=0{
        state.volume_stack=[(background_object,background_volume_shader),
                            (OBJECT_NONE,SHADER_NONE)];}
    if kernel_features&KERNEL_FEATURE_DENOISING!=0{
        state.flag|=FLAG_DENOISING_FEATURES;}
    if kernel_features&KERNEL_FEATURE_LIGHT_LINKING!=0{
        state.mis_ray_object=background_object;}}
/// Advance to the next bounce for a closure label. Transparent/portal
/// rays keep prior flags and count separately; other bounces rebuild
/// visibility and flags from the label and enforce per-type maxima by
/// marking termination after the next transparent surface.
pub fn path_state_next(state:&mut PathState,label:i32,runtime_flag:u32,
    limits:&IntegratorLimits){
    if label&(LABEL_TRANSPARENT|LABEL_RAY_PORTAL)!=0{
        state.transparent_bounce+=1;
        state.flag|=FLAG_TRANSPARENT;
        if state.transparent_bounce as i32
            >=limits.transparent_max_bounce{
            state.flag|=FLAG_TERMINATE_ON_NEXT_SURFACE;}
        if runtime_flag&SR_RAY_PORTAL!=0{
            state.flag|=FLAG_MIS_SKIP;state.portal_bounce+=1;}
        state.rng_offset=state.rng_offset.wrapping_add(PRNG_BOUNCE_NUM);
        return;}
    state.bounce+=1;
    if state.bounce as i32>=limits.max_bounce{
        state.flag|=FLAG_TERMINATE_AFTER_TRANSPARENT;}
    state.visibility=VIS_NONE;
    state.flag&=!(FLAG_REFLECT|FLAG_SINGULAR|FLAG_TRANSPARENT
        |FLAG_IMPORTANCE_BAKE|FLAG_MIS_SKIP|FLAG_MIS_HAD_TRANSMISSION);
    if label&LABEL_VOLUME_SCATTER!=0{
        state.visibility|=VIS_VOLUME_SCATTER;
        state.flag|=FLAG_MIS_HAD_TRANSMISSION;
        state.flag&=!FLAG_TRANSPARENT_BACKGROUND;
        if state.flag&FLAG_ANY_PASS==0{state.flag|=FLAG_VOLUME_PASS;}
        state.volume_bounce+=1;
        if state.volume_bounce as i32>=limits.max_volume_bounce{
            state.flag|=FLAG_TERMINATE_AFTER_TRANSPARENT;}
        if state.bounce==1{state.flag&=!FLAG_VOLUME_PRIMARY_TRANSMIT;}
    }else{
        if label&LABEL_REFLECT!=0{
            state.flag|=FLAG_REFLECT;
            state.flag&=!FLAG_TRANSPARENT_BACKGROUND;
            if label&LABEL_DIFFUSE!=0{
                state.diffuse_bounce+=1;
                if state.diffuse_bounce as i32
                    >=limits.max_diffuse_bounce{
                    state.flag|=FLAG_TERMINATE_AFTER_TRANSPARENT;}
            }else{
                state.glossy_bounce+=1;
                if state.glossy_bounce as i32>=limits.max_glossy_bounce{
                    state.flag|=FLAG_TERMINATE_AFTER_TRANSPARENT;}}
        }else{
            debug_assert!(label&LABEL_TRANSMIT!=0);
            state.visibility|=VIS_TRANSMIT;
            if label&LABEL_TRANSMIT_TRANSPARENT==0{
                state.flag&=!FLAG_TRANSPARENT_BACKGROUND;}
            state.transmission_bounce+=1;
            if state.transmission_bounce as i32
                >=limits.max_transmission_bounce{
                state.flag|=FLAG_TERMINATE_AFTER_TRANSPARENT;}}
        if label&LABEL_DIFFUSE!=0{
            state.visibility|=VIS_DIFFUSE;
            state.flag|=FLAG_DIFFUSE_ANCESTOR;}
        else if label&LABEL_GLOSSY!=0{state.visibility|=VIS_GLOSSY;}
        else{
            debug_assert!(label&LABEL_SINGULAR!=0);
            state.visibility|=VIS_GLOSSY;
            state.flag|=FLAG_SINGULAR|FLAG_MIS_SKIP;}
        if runtime_flag&SR_BSDF_HAS_TRANSMISSION!=0{
            state.flag|=FLAG_MIS_HAD_TRANSMISSION;}
        if state.flag&FLAG_ANY_PASS==0
            &&state.flag&FLAG_TRANSPARENT_BACKGROUND==0{
            state.flag|=FLAG_SURFACE_PASS;}
    }
    state.rng_offset=state.rng_offset.wrapping_add(PRNG_BOUNCE_NUM);}
/// Volume-bounds pass-through: no transparent count, only a stuck-ray
/// sanity limit.
pub fn path_state_volume_next(state:&mut PathState)->bool{
    state.volume_bounds_bounce+=1;
    if state.volume_bounds_bounce as u32>VOLUME_BOUNDS_MAX{
        return false;}
    state.rng_offset=state.rng_offset.wrapping_add(PRNG_BOUNCE_NUM);
    true}
/// Ray visibility: diffuse/glossy are reflection-only, and shadow
/// catcher pass shifts visibility into high bits.
pub fn path_state_ray_visibility(state:&PathState)->u32{
    let mut visibility=state.visibility as u32;
    if visibility&VIS_TRANSMIT as u32!=0{
        visibility&=!((VIS_DIFFUSE|VIS_GLOSSY)as u32);}
    if state.flag&FLAG_SHADOW_CATCHER_PASS!=0{visibility<<16}
    else{visibility}}
/// Russian-roulette continuation: no termination before the minimum
/// bounce counts; afterwards sqrt of max throughput channel, capped.
pub fn path_state_continuation_probability(state:&PathState,
    limits:&IntegratorLimits,guiding:bool)->f32{
    if state.flag&FLAG_TRANSPARENT!=0{
        if state.transparent_bounce as i32
            <=limits.transparent_min_bounce{return 1.0;}
    }else if state.bounce as i32<=limits.min_bounce{return 1.0;}
    let mut t=state.throughput;
    if guiding{for c in &mut t{*c*=state.unguided_throughput;}}
    let m=t.iter().fold(0.0f32,|a,&c|a.max(c.abs()));
    m.sqrt().min(1.0)}
/// AO approximation kicks in past the configured effective bounce,
/// discounting transmission and the first glossy bounce.
pub fn path_state_ao_bounce(state:&PathState,limits:&IntegratorLimits)
    ->bool{
    if limits.ao_bounces==0{return false;}
    let bounce=state.bounce as i32-state.transmission_bounce as i32
        -(state.glossy_bounce>0)as i32+1;
    bounce>limits.ao_bounces}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RngState{pub rng_pixel:u32,pub rng_offset:u32,pub sample:i32}
pub fn path_state_rng_load(state:&PathState)->RngState{RngState{
    rng_pixel:state.rng_pixel,rng_offset:state.rng_offset as u32,
    sample:state.sample as i32}}
pub fn shadow_path_state_rng_load(rng_pixel:u32,rng_offset:u16,
    sample:u32)->RngState{RngState{rng_pixel,
    rng_offset:rng_offset as u32,sample:sample as i32}}
/// Decorrelate a sequence by hashing the dimension offset, kept
/// divisible by 4 for all samplers.
pub fn path_state_rng_scramble(rng:&mut RngState,seed:i32,
    hash:&dyn Fn(u32,i32)->u32){
    rng.rng_offset=hash(rng.rng_offset,seed)&!0x3;}
pub fn path_state_rng_1d(rng:&RngState,dimension:i32,
    path_rng:&dyn Fn(u32,i32,u32)->f32)->f32{
    path_rng(rng.rng_pixel,rng.sample,
             rng.rng_offset.wrapping_add(dimension as u32))}
pub fn path_state_rng_2d(rng:&RngState,dimension:i32,
    path_rng:&dyn Fn(u32,i32,u32)->Vec2)->Vec2{
    path_rng(rng.rng_pixel,rng.sample,
             rng.rng_offset.wrapping_add(dimension as u32))}
pub fn path_state_rng_3d(rng:&RngState,dimension:i32,
    path_rng:&dyn Fn(u32,i32,u32)->Vec3)->Vec3{
    path_rng(rng.rng_pixel,rng.sample,
             rng.rng_offset.wrapping_add(dimension as u32))}
/// Branched paths offset the sample index instead of the dimension.
pub fn branched_sample(rng:&RngState,branch:i32,num_branches:i32)->i32{
    rng.sample*num_branches+branch}
pub fn path_branched_rng_1d(rng:&RngState,branch:i32,num_branches:i32,
    dimension:i32,path_rng:&dyn Fn(u32,i32,u32)->f32)->f32{
    path_rng(rng.rng_pixel,branched_sample(rng,branch,num_branches),
             rng.rng_offset.wrapping_add(dimension as u32))}
pub fn path_branched_rng_2d(rng:&RngState,branch:i32,num_branches:i32,
    dimension:i32,path_rng:&dyn Fn(u32,i32,u32)->Vec2)->Vec2{
    path_rng(rng.rng_pixel,branched_sample(rng,branch,num_branches),
             rng.rng_offset.wrapping_add(dimension as u32))}
pub fn path_branched_rng_3d(rng:&RngState,branch:i32,num_branches:i32,
    dimension:i32,path_rng:&dyn Fn(u32,i32,u32)->Vec3)->Vec3{
    path_rng(rng.rng_pixel,branched_sample(rng,branch,num_branches),
             rng.rng_offset.wrapping_add(dimension as u32))}
/// Light-termination random only drawn when the threshold is enabled.
pub fn path_state_rng_light_termination(rng:&RngState,
    limits:&IntegratorLimits,path_rng:&dyn Fn(u32,i32,u32)->f32)->f32{
    if limits.light_inv_rr_threshold>0.0{
        path_state_rng_1d(rng,PRNG_LIGHT_TERMINATE,path_rng)}
    else{0.0}}
/// Spectral dispersion: weight throughput by sampled wavelength colour
/// over its pdf, once (flagged spectral afterwards).
pub fn dispersion_throughput_weight(rand:f32,
    sample_wavelength:&dyn Fn(f32)->(f32,f32),
    wavelength_to_rgb:&dyn Fn(f32)->Spectrum)->Spectrum{
    let(wavelength,prob)=sample_wavelength(rand);
    let rgb=wavelength_to_rgb(wavelength);
    [rgb[0]/prob,rgb[1]/prob,rgb[2]/prob]}
pub fn update_path_throughput_for_dispersion(state:&mut PathState,
    weight:Spectrum){
    if state.flag&FLAG_SPECTRAL!=0{return;}
    for i in 0..3{state.throughput[i]*=weight[i];}
    state.flag|=FLAG_SPECTRAL;}
#[cfg(test)]mod tests{use super::*;
 fn limits()->IntegratorLimits{IntegratorLimits{max_bounce:12,
   max_diffuse_bounce:4,max_glossy_bounce:4,max_transmission_bounce:12,
   max_volume_bounce:0,transparent_max_bounce:8,
   transparent_min_bounce:0,min_bounce:3,ao_bounces:0,
   light_inv_rr_threshold:0.0}}
 #[test]fn init_and_diffuse_bounce(){
   let mut s=PathState::default();
   path_state_init_integrator(&mut s,2,99,[1.0;3],
       KERNEL_FEATURE_VOLUME,0,-1);
   assert_eq!(s.visibility,VIS_CAMERA);
   assert_eq!(s.rng_offset,PRNG_BOUNCE_NUM);
   path_state_next(&mut s,LABEL_REFLECT|LABEL_DIFFUSE,0,&limits());
   assert_eq!((s.bounce,s.diffuse_bounce),(1,1));
   assert_eq!(s.visibility,VIS_DIFFUSE);
   assert!(s.flag&FLAG_DIFFUSE_ANCESTOR!=0);
   assert!(s.flag&FLAG_TRANSPARENT_BACKGROUND==0);}
 #[test]fn transparent_and_singular(){
   let mut s=PathState::default();
   path_state_init_integrator(&mut s,0,0,[1.0;3],0,0,-1);
   path_state_next(&mut s,LABEL_TRANSPARENT,0,&limits());
   assert_eq!((s.bounce,s.transparent_bounce),(0,1));
   path_state_next(&mut s,LABEL_TRANSMIT|LABEL_SINGULAR,0,&limits());
   assert_eq!(s.visibility,VIS_TRANSMIT|VIS_GLOSSY);
   assert!(s.flag&FLAG_SINGULAR!=0&&s.flag&FLAG_MIS_SKIP!=0);
   // Transmit strips diffuse/glossy from ray visibility.
   assert_eq!(path_state_ray_visibility(&s),VIS_TRANSMIT as u32);}
 #[test]fn continuation_and_ao(){
   let mut s=PathState::default();
   s.bounce=3;s.throughput=[0.25;3];
   assert_eq!(path_state_continuation_probability(
       &s,&limits(),false),1.0);
   s.bounce=4;
   assert_eq!(path_state_continuation_probability(
       &s,&limits(),false),0.5);
   let mut l=limits();l.ao_bounces=2;s.bounce=3;
   s.transmission_bounce=1;s.glossy_bounce=1;
   assert!(!path_state_ao_bounce(&s,&l)); // 3-1-1+1=2, not >2
   s.bounce=4;assert!(path_state_ao_bounce(&s,&l));}}
