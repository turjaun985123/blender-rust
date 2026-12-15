//! Volume-stack initialization by tracing a probe ray, and stack
//! update along a subsurface segment.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_volume_stack.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str=
    "intern/cycles/kernel/integrator/intersect_volume_stack.h";
pub const ORIGINAL_LINES:u32=252;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const SHADER_NONE:i32=-1;
pub const MAX_VOLUME_STACK_SIZE:usize=32;
pub const PATH_RAY_VISIBILITY_CAMERA:u32=1<<0;
pub const PATH_RAY_VISIBILITY_ALL:u32=(1<<7)-1;
pub const PATH_RAY_SHADOW_CATCHER_PASS:u32=1<<22;
pub const SR_BACKFACING:u32=1<<0;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_INTERSECT_VOLUME_STACK:u32=5;
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn length(a:Vec3)->f32{(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt()}
/// Safe normalize returning length; zero vector stays zero.
pub fn safe_normalize_len(a:Vec3)->(Vec3,f32){let l=length(a);
    if l>0.0{([a[0]/l,a[1]/l,a[2]/l],l)}else{(a,0.0)}}
pub fn shadow_catcher_visibility(path_flag:u32,visibility:u32)->u32{
    if path_flag&PATH_RAY_SHADOW_CATCHER_PASS!=0{visibility<<16}
    else{visibility}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct VolumeStackEntry{pub object:i32,pub shader:i32}
pub const EMPTY_ENTRY:VolumeStackEntry=
    VolumeStackEntry{object:OBJECT_NONE,shader:SHADER_NONE};
#[derive(Clone,Copy,Debug)]
pub struct VolumeHit{pub t:f32,pub object:i32,pub prim:i32,
    pub shader:i32,pub backfacing:bool}
/// Update the stack along a subsurface entry-to-exit segment. Self hits
/// are ignored (SSS enters/exits its own object); at most
/// 2*stack_size steps are taken. Returns entries toggled, in order.
pub fn integrator_volume_stack_update_for_subsurface(from_p:Vec3,
    to_p:Vec3,self_object:i32,volume_stack_size:usize,
    hits:&[VolumeHit],enter_exit:&mut dyn FnMut(&VolumeHit)){
    let(_d,_tmax)=safe_normalize_len(sub(to_p,from_p));
    let mut step=0usize;
    for hit in hits{
        if step>=2*volume_stack_size{break;}
        if hit.object!=self_object{enter_exit(hit);}
        step+=1;}}
/// Initialize the stack for a camera ray: background volume first
/// (skipped for the shadow-catcher pass, where background is assumed
/// CG), then every volume the +Z probe ray exits without entering —
/// those enclose the camera. Front-facing hits are remembered as
/// entered so their later exit does not add them. Duplicates and
/// overflow past stack_size-1 are dropped; a sentinel terminates.
pub fn integrator_volume_stack_init(background_object:i32,
    background_volume_shader:i32,path_flag:u32,volume_stack_size:usize,
    probe_hits:&[VolumeHit])->Vec<VolumeStackEntry>{
    let cap=volume_stack_size.min(MAX_VOLUME_STACK_SIZE).max(1);
    let mut stack:Vec<VolumeStackEntry>=Vec::new();
    if background_volume_shader!=SHADER_NONE
        &&path_flag&PATH_RAY_SHADOW_CATCHER_PASS==0{
        stack.push(VolumeStackEntry{object:background_object,
            shader:background_volume_shader});}
    let mut enclosed:Vec<i32>=Vec::new();
    let mut step=0usize;
    for hit in probe_hits{
        if stack.len()>=cap-1||enclosed.len()>=MAX_VOLUME_STACK_SIZE-1
            ||step>=2*volume_stack_size{break;}
        if hit.backfacing{
            let need_add=!enclosed.contains(&hit.object)
                &&!stack.iter().any(|e|e.object==hit.object);
            if need_add{stack.push(VolumeStackEntry{
                object:hit.object,shader:hit.shader});}
        }else{enclosed.push(hit.object);}
        step+=1;}
    stack.push(EMPTY_ENTRY);
    stack}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeStackOutcome{NextKernel(u32),
    /// Shadow-catcher re-init: continue shading the stored hit.
    ShadowCatcherSurface,NoVolumeFeature}
/// Kernel entry: init the stack, then either shade the shadow-catcher
/// hit or intersect the camera ray.
pub fn integrator_intersect_volume_stack(volume_enabled:bool,
    path_flag:u32)->VolumeStackOutcome{
    if !volume_enabled{return VolumeStackOutcome::NoVolumeFeature;}
    if path_flag&PATH_RAY_SHADOW_CATCHER_PASS!=0{
        VolumeStackOutcome::ShadowCatcherSurface}
    else{VolumeStackOutcome::NextKernel(K_INTERSECT_CLOSEST)}}
/// Probe ray used for init: +Z from the camera position, unbounded,
/// no self primitive. Any direction works; Z-up guesses fewest hits.
pub fn volume_probe_ray(p:Vec3)->(Vec3,Vec3,f32,f32){
    (p,[0.0,0.0,1.0],0.0,f32::MAX)}
#[cfg(test)]mod tests{use super::*;
 fn hit(object:i32,backfacing:bool)->VolumeHit{VolumeHit{t:1.0,
   object,prim:0,shader:object+100,backfacing}}
 #[test]fn init_enclosed_only(){
   // Exit-only volume 1 encloses camera; enter+exit volume 2 does not.
   let hits=[hit(1,true),hit(2,false),hit(2,true),hit(1,true)];
   let s=integrator_volume_stack_init(0,50,0,32,&hits);
   assert_eq!(s,vec![VolumeStackEntry{object:0,shader:50},
                     VolumeStackEntry{object:1,shader:101},
                     EMPTY_ENTRY]);
   // Shadow-catcher pass skips background volume.
   let s=integrator_volume_stack_init(0,50,
       PATH_RAY_SHADOW_CATCHER_PASS,32,&[]);
   assert_eq!(s,vec![EMPTY_ENTRY]);}
 #[test]fn subsurface_update_skips_self_and_caps(){
   let hits=[hit(1,false),hit(2,false),hit(3,false)];
   let mut seen=Vec::new();
   integrator_volume_stack_update_for_subsurface(
       [0.0;3],[0.0,0.0,2.0],1,1,&hits,
       &mut|h|seen.push(h.object));
   assert_eq!(seen,vec![2]); // self skipped, 2*1 steps max
   assert_eq!(integrator_intersect_volume_stack(true,0),
       VolumeStackOutcome::NextKernel(K_INTERSECT_CLOSEST));
   assert_eq!(integrator_intersect_volume_stack(false,0),
       VolumeStackOutcome::NoVolumeFeature);}}
