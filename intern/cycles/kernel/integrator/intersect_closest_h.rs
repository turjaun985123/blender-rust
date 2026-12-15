//! Closest-hit intersection, termination test, shadow-catcher split and
//! next-kernel scheduling.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_closest.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/intersect_closest.h";
pub const ORIGINAL_LINES:u32=452;
pub const STATUS:&str="written";
pub const FILTER_CLOSURE_DIRECT_LIGHT:i32=1<<5;
pub const SD_HAS_TRANSPARENT_SHADOW:i32=1<<17;
pub const SD_HAS_EMISSION:i32=1<<29;
pub const SD_HAS_RAYTRACE:i32=1<<30;
pub const SD_OBJECT_CAUSTICS_RECEIVER:u32=1<<10;
pub const SD_OBJECT_CAUSTICS_CASTER:u32=1<<9;
pub const PRIMITIVE_NONE:i32=0;pub const PRIMITIVE_LAMP:i32=1<<5;
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;pub const SHADER_NONE:i32=-1;
pub const PATH_RAY_VISIBILITY_CAMERA:u32=1<<0;
pub const PATH_RAY_TERMINATE_ON_NEXT_SURFACE:u32=1<<10;
pub const PATH_RAY_TERMINATE_IN_NEXT_VOLUME:u32=1<<11;
pub const PATH_RAY_TERMINATE_AFTER_TRANSPARENT:u32=1<<12;
pub const PATH_RAY_TERMINATE_AFTER_VOLUME:u32=1<<13;
pub const PATH_RAY_SHADOW_CATCHER_HIT:u32=1<<21;
pub const PATH_RAY_SHADOW_CATCHER_PASS:u32=1<<22;
pub const PATH_RAY_SHADOW_CATCHER_BACKGROUND:u32=1<<23;
pub const PATH_MNEE_RECEIVER_ANCESTOR:u8=1<<1;
pub const PATH_MNEE_CULL_LIGHT_CONNECTION:u8=1<<2;
pub const PRNG_TERMINATE:i32=0;
pub const PASS_UNUSED:i32=!0;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_INTERSECT_VOLUME_STACK:u32=5;
pub const K_INTERSECT_MNEE:u32=7;pub const K_SHADE_BACKGROUND:u32=8;
pub const K_SHADE_LIGHT_FORWARD:u32=10;pub const K_SHADE_SURFACE:u32=11;
pub const K_SHADE_SURFACE_RAYTRACE:u32=12;pub const K_SHADE_VOLUME:u32=13;
pub const K_SHADE_VOLUME_RAY_MARCHING:u32=14;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
impl Intersection{pub fn miss(tmax:f32)->Self{Self{t:tmax,u:0.0,v:0.0,
    prim:PRIM_NONE,object:OBJECT_NONE,prim_type:PRIMITIVE_NONE}}}
/// Baking with direct light filtered out skips light evaluation on the
/// first bounce so MIS stays consistent with skipped direct sampling.
pub fn integrator_intersect_skip_lights(filter_closures:i32,bounce:i32)->bool{
    filter_closures&FILTER_CLOSURE_DIRECT_LIGHT!=0&&bounce==1}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TerminateDecision{pub terminate_now:bool,
    pub added_path_flag:u32,pub continuation_probability:f32}
/// AO-bounce and Russian-roulette termination, done here to avoid
/// launching surface shading when unneeded. Emissive/transparent
/// surfaces and volumes still get evaluated, marked via path flags.
pub fn integrator_intersect_terminate(ao_bounce:bool,shader_flags:i32,
    volume_stack_empty:bool,continuation_probability:f32,
    terminate_rand:&dyn Fn()->f32)->TerminateDecision{
    let mut added=0;
    if ao_bounce{
        if shader_flags&(SD_HAS_TRANSPARENT_SHADOW|SD_HAS_EMISSION)!=0{
            added|=PATH_RAY_TERMINATE_AFTER_TRANSPARENT;}
        else if !volume_stack_empty{
            added|=PATH_RAY_TERMINATE_AFTER_VOLUME;}
        else{return TerminateDecision{terminate_now:true,
            added_path_flag:added,continuation_probability};}
    }
    if continuation_probability!=1.0{
        let terminate=terminate_rand();
        if continuation_probability==0.0||terminate>=continuation_probability{
            if shader_flags&SD_HAS_EMISSION!=0{
                added|=PATH_RAY_TERMINATE_ON_NEXT_SURFACE;}
            else if !volume_stack_empty{
                added|=PATH_RAY_TERMINATE_IN_NEXT_VOLUME;}
            else{return TerminateDecision{terminate_now:true,
                added_path_flag:added,continuation_probability};}
        }
    }
    TerminateDecision{terminate_now:false,added_path_flag:added,
        continuation_probability}}
/// Which surface kernel a hit continues with: MNEE for caustic
/// receivers, raytrace variant for raytrace shaders, else sorted shade.
pub fn surface_next_kernel(use_caustics:bool,object_flags:u32,
    shader_flags:i32)->u32{
    if use_caustics&&object_flags&SD_OBJECT_CAUSTICS_RECEIVER!=0{
        K_INTERSECT_MNEE}
    else if shader_flags&SD_HAS_RAYTRACE!=0{K_SHADE_SURFACE_RAYTRACE}
    else{K_SHADE_SURFACE}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NextKernel{Queue(u32),QueueSorted{/*kernel*/u32,/*shader*/i32},
    Terminate,SplitShadowCatcher{matte_next:u32}}
/// Scheduling after a shadow-catcher volume-stack re-init or background:
/// same surface choice as the split, with NEXT instead of INIT semantics.
pub fn integrator_intersect_next_kernel_after_shadow_catcher_volume(
    use_caustics:bool,object_flags:u32,shader_flags:i32,shader:i32)->NextKernel{
    let k=surface_next_kernel(use_caustics,object_flags,shader_flags);
    if k==K_INTERSECT_MNEE{NextKernel::Queue(k)}
    else{NextKernel::QueueSorted(k,shader)}}
pub fn integrator_intersect_next_kernel_after_shadow_catcher_background(
    volume_stack_empty:bool,use_caustics:bool,object_flags:u32,
    shader_flags:i32,shader:i32)->NextKernel{
    if !volume_stack_empty{
        return NextKernel::Queue(K_INTERSECT_VOLUME_STACK);}
    integrator_intersect_next_kernel_after_shadow_catcher_volume(
        use_caustics,object_flags,shader_flags,shader)}
/// Split decision for a shadow-catcher hit: matte path goes to
/// background (when a background pass needs filling), volume-stack
/// re-init, or straight to surface shading.
pub fn integrator_split_shadow_catcher(is_split_bounce:bool,
    pass_background:i32,background_transparent:bool,
    volume_stack_empty:bool,use_caustics:bool,object_flags:u32,
    shader_flags:i32,shader:i32)->Option<(u32,NextKernel)>{
    if !is_split_bounce{return None;}
    // Original path gains HIT; split copy gains PASS (+BACKGROUND).
    let mut matte_flag=PATH_RAY_SHADOW_CATCHER_PASS;
    let next=if pass_background!=PASS_UNUSED&&!background_transparent{
        matte_flag|=PATH_RAY_SHADOW_CATCHER_BACKGROUND;
        NextKernel::Queue(K_SHADE_BACKGROUND)}
    else if !volume_stack_empty{NextKernel::Queue(K_INTERSECT_VOLUME_STACK)}
    else{integrator_intersect_next_kernel_after_shadow_catcher_volume(
        use_caustics,object_flags,shader_flags,shader)};
    Some((matte_flag,next))}
#[derive(Clone,Copy,Debug)]
pub struct IntersectContext{pub volume_stack_empty:bool,
    pub volume_ray_marching:bool,pub skip_lights:bool,
    pub use_caustics:bool,pub object_flags:u32,pub shader_flags:i32,
    pub shader:i32,pub terminate_now:bool}
/// Next kernel after closest intersection. Inside a volume the volume
/// kernel runs regardless of hit; lamps go to forward light shading;
/// misses go to background unless lights are skipped.
pub fn integrator_intersect_next_kernel(ctx:&IntersectContext,
    hit:bool,isect:&Intersection)->NextKernel{
    if !ctx.volume_stack_empty{
        if ctx.terminate_now{return NextKernel::Terminate;}
        return NextKernel::Queue(if ctx.volume_ray_marching{
            K_SHADE_VOLUME_RAY_MARCHING}else{K_SHADE_VOLUME});}
    if hit{
        if isect.prim_type&PRIMITIVE_LAMP!=0{
            return NextKernel::Queue(K_SHADE_LIGHT_FORWARD);}
        if ctx.terminate_now{return NextKernel::Terminate;}
        let k=surface_next_kernel(ctx.use_caustics,ctx.object_flags,
                                  ctx.shader_flags);
        if k==K_INTERSECT_MNEE{NextKernel::Queue(k)}
        else{NextKernel::QueueSorted(k,ctx.shader)}
    }else if ctx.skip_lights{NextKernel::Terminate}
    else{NextKernel::Queue(K_SHADE_BACKGROUND)}}
/// Same scheduling after volume shading, where termination was already
/// tested: prim presence (not a hit flag) decides surface vs background.
pub fn integrator_intersect_next_kernel_after_volume(
    ctx:&IntersectContext,isect:&Intersection)->NextKernel{
    if isect.prim!=PRIM_NONE{
        if isect.prim_type&PRIMITIVE_LAMP!=0{
            return NextKernel::Queue(K_SHADE_LIGHT_FORWARD);}
        let k=surface_next_kernel(ctx.use_caustics,ctx.object_flags,
                                  ctx.shader_flags);
        if k==K_INTERSECT_MNEE{NextKernel::Queue(k)}
        else{NextKernel::QueueSorted(k,ctx.shader)}
    }else if ctx.skip_lights{NextKernel::Terminate}
    else{NextKernel::Queue(K_SHADE_BACKGROUND)}}
/// MNEE firefly culling: a ray leaving a caustic caster whose ancestor
/// was a receiver gets its light connection culled; receivers mark
/// themselves as ancestors for later bounces.
pub fn mnee_cull_update(use_caustics:bool,path_visibility:u32,
    last_object:i32,last_object_flags:u32,mut mnee:u8)->u8{
    if !use_caustics{return mnee;}
    let (mut from_caster,mut from_receiver)=(false,false);
    if path_visibility&PATH_RAY_VISIBILITY_CAMERA==0
        &&last_object!=OBJECT_NONE{
        from_receiver=last_object_flags&SD_OBJECT_CAUSTICS_RECEIVER!=0;
        from_caster=last_object_flags&SD_OBJECT_CAUSTICS_CASTER!=0;}
    let has_ancestor=mnee&PATH_MNEE_RECEIVER_ANCESTOR!=0;
    mnee&=!PATH_MNEE_CULL_LIGHT_CONNECTION;
    if from_caster&&has_ancestor{mnee|=PATH_MNEE_CULL_LIGHT_CONNECTION;}
    if from_receiver{mnee|=PATH_MNEE_RECEIVER_ANCESTOR;}
    mnee}
/// AO trick: shorten the ray to the AO distance, with per-object
/// override when set.
pub fn ao_ray_tmax(ao_bounce:bool,tmax:f32,ao_distance:f32,
    last_object:i32,object_ao_distance:f32)->f32{
    if !ao_bounce{return tmax;}
    if last_object!=OBJECT_NONE&&object_ao_distance!=0.0{
        object_ao_distance}else{ao_distance}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ClosestResult{pub isect:Intersection,pub hit:bool,
    pub next:NextKernel}
/// Scene intersection plus optional light intersection for MIS; a miss
/// forces prim to PRIM_NONE before the result is stored.
pub fn integrator_intersect_closest(tmax:f32,
    scene_intersect:&dyn Fn()->(bool,Intersection),
    use_light_mis:bool,skip_lights:bool,
    lights_intersect:&dyn Fn(&mut Intersection)->bool,
    ctx:&IntersectContext)->ClosestResult{
    let (mut hit,mut isect)=scene_intersect();
    if !hit{isect.prim=PRIM_NONE;}
    if use_light_mis&&!skip_lights{
        hit=lights_intersect(&mut isect)||hit;}
    let next=integrator_intersect_next_kernel(ctx,hit,&isect);
    let _=tmax;
    ClosestResult{isect,hit,next}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn skip_and_terminate(){
   assert!(integrator_intersect_skip_lights(
       FILTER_CLOSURE_DIRECT_LIGHT,1));
   assert!(!integrator_intersect_skip_lights(
       FILTER_CLOSURE_DIRECT_LIGHT,2));
   let d=integrator_intersect_terminate(true,0,true,1.0,&||0.0);
   assert!(d.terminate_now);
   let d=integrator_intersect_terminate(true,SD_HAS_EMISSION,true,1.0,&||0.0);
   assert_eq!(d.added_path_flag,PATH_RAY_TERMINATE_AFTER_TRANSPARENT);
   let d=integrator_intersect_terminate(false,0,false,0.5,&||0.9);
   assert_eq!(d.added_path_flag,PATH_RAY_TERMINATE_IN_NEXT_VOLUME);
   assert!(!d.terminate_now);
   let d=integrator_intersect_terminate(false,0,true,0.5,&||0.1);
   assert!(!d.terminate_now&&d.added_path_flag==0);}
 #[test]fn next_kernel_matrix(){
   let mut ctx=IntersectContext{volume_stack_empty:true,
     volume_ray_marching:false,skip_lights:false,use_caustics:false,
     object_flags:0,shader_flags:0,shader:3,terminate_now:false};
   let miss=Intersection::miss(10.0);
   assert_eq!(integrator_intersect_next_kernel(&ctx,false,&miss),
              NextKernel::Queue(K_SHADE_BACKGROUND));
   ctx.skip_lights=true;
   assert_eq!(integrator_intersect_next_kernel(&ctx,false,&miss),
              NextKernel::Terminate);
   ctx.skip_lights=false;ctx.volume_stack_empty=false;
   assert_eq!(integrator_intersect_next_kernel(&ctx,false,&miss),
              NextKernel::Queue(K_SHADE_VOLUME));
   ctx.volume_stack_empty=true;
   let lamp=Intersection{prim_type:PRIMITIVE_LAMP,..miss};
   assert_eq!(integrator_intersect_next_kernel(&ctx,true,&lamp),
              NextKernel::Queue(K_SHADE_LIGHT_FORWARD));
   ctx.use_caustics=true;ctx.object_flags=SD_OBJECT_CAUSTICS_RECEIVER;
   let surf=Intersection{prim:1,..miss};
   assert_eq!(integrator_intersect_next_kernel(&ctx,true,&surf),
              NextKernel::Queue(K_INTERSECT_MNEE));}
 #[test]fn mnee_cull_and_ao(){
   let m=mnee_cull_update(true,0,5,SD_OBJECT_CAUSTICS_RECEIVER,0);
   assert_eq!(m,PATH_MNEE_RECEIVER_ANCESTOR);
   let m=mnee_cull_update(true,0,6,SD_OBJECT_CAUSTICS_CASTER,m);
   assert_eq!(m,PATH_MNEE_RECEIVER_ANCESTOR
              |PATH_MNEE_CULL_LIGHT_CONNECTION);
   assert_eq!(ao_ray_tmax(true,100.0,2.0,5,0.0),2.0);
   assert_eq!(ao_ray_tmax(true,100.0,2.0,5,0.5),0.5);
   assert_eq!(ao_ray_tmax(false,100.0,2.0,5,0.5),100.0);}}
