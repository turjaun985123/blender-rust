//! State read/write helpers: ray, intersection, volume stacks, shadow
//! intersections, MNEE packing into shadow state, copy/move/split.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/state_util.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/state_util.h";
pub const ORIGINAL_LINES:u32=757;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const SHADER_NONE:i32=-1;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_NODE_PORTAL:u64=1<<10;
pub const SHADER_CAST_SHADOW:i32=1<<30;
pub const PATH_MNEE_SAMPLED:u8=1<<3;
pub const EMITTER_NONE:i32=!0;
pub const K_SHADOW_PATH_MNEE_PENDING:u32=17;
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn length(a:Vec3)->f32{(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt()}
pub fn safe_normalize_len(a:Vec3)->(Vec3,f32){let l=length(a);
    if l>0.0{([a[0]/l,a[1]/l,a[2]/l],l)}else{(a,0.0)}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RaySelf{pub object:i32,pub prim:i32,
    pub light_object:i32,pub light_prim:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,
    pub time:f32,pub dp:f32,pub dd:f32,pub self_:RaySelf}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct VolumeStackEntry{pub object:i32,pub shader:i32}
pub const EMPTY_ENTRY:VolumeStackEntry=
    VolumeStackEntry{object:OBJECT_NONE,shader:SHADER_NONE};
/// Stored ray fields (packed struct on GPU, same values).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct StoredRay{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,
    pub time:f32,pub dp:f32,pub dd:f32}
pub fn integrator_state_write_ray(stored:&mut StoredRay,ray:&Ray){
    *stored=StoredRay{p:ray.p,d:ray.d,tmin:ray.tmin,tmax:ray.tmax,
        time:ray.time,dp:ray.dp,dd:ray.dd};}
pub fn integrator_state_read_ray(stored:&StoredRay,ray:&mut Ray){
    ray.p=stored.p;ray.d=stored.d;ray.tmin=stored.tmin;
    ray.tmax=stored.tmax;ray.time=stored.time;ray.dp=stored.dp;
    ray.dd=stored.dd;}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct StoredShadowRay{pub p:Vec3,pub d:Vec3,pub tmin:f32,
    pub tmax:f32,pub time:f32,pub dp:f32,pub dd:f32,
    pub self_light_object:i32,pub self_light_prim:i32}
pub fn integrator_state_write_shadow_ray(
    stored:&mut StoredShadowRay,ray:&Ray){
    stored.p=ray.p;stored.d=ray.d;stored.tmin=ray.tmin;
    stored.tmax=ray.tmax;stored.time=ray.time;stored.dp=ray.dp;
    stored.dd=ray.dd;}
pub fn integrator_state_read_shadow_ray(stored:&StoredShadowRay,
    ray:&mut Ray){
    ray.p=stored.p;ray.d=stored.d;ray.tmin=stored.tmin;
    ray.tmax=stored.tmax;ray.time=stored.time;ray.dp=stored.dp;
    ray.dd=stored.dd;}
/// Self primitives park in the last shadow_isect slot: intersect_shadow
/// may run repeatedly, overwriting earlier slots, while light self
/// fields live in dedicated shadow_ray fields.
pub fn integrator_state_write_shadow_ray_self(
    shadow_isect:&mut [Intersection],stored:&mut StoredShadowRay,
    ray:&Ray){
    let last=shadow_isect.len()-1;
    shadow_isect[last].object=ray.self_.object;
    shadow_isect[last].prim=ray.self_.prim;
    stored.self_light_object=ray.self_.light_object;
    stored.self_light_prim=ray.self_.light_prim;}
pub fn integrator_state_read_shadow_ray_self(
    shadow_isect:&[Intersection],stored:&StoredShadowRay,ray:&mut Ray){
    let last=&shadow_isect[shadow_isect.len()-1];
    ray.self_.object=last.object;ray.self_.prim=last.prim;
    ray.self_.light_object=stored.self_light_object;
    ray.self_.light_prim=stored.self_light_prim;}
pub fn integrator_state_write_isect(stored:&mut Intersection,
    isect:&Intersection){*stored=*isect;}
pub fn integrator_state_read_isect(stored:&Intersection)->Intersection{
    *stored}
pub fn integrator_state_read_volume_stack(stack:&[VolumeStackEntry],
    i:usize)->VolumeStackEntry{
    stack.get(i).copied().unwrap_or(EMPTY_ENTRY)}
pub fn integrator_state_write_volume_stack(
    stack:&mut [VolumeStackEntry],i:usize,entry:VolumeStackEntry){
    if i<stack.len(){stack[i]=entry;}}
pub fn integrator_state_volume_stack_is_empty(kernel_features:u64,
    stack:&[VolumeStackEntry])->bool{
    if kernel_features&KERNEL_FEATURE_VOLUME!=0{
        stack.first().map(|e|e.shader).unwrap_or(SHADER_NONE)
            ==SHADER_NONE}else{true}}
/// Copy entries up to and including the sentinel terminator.
fn copy_stack(dst:&mut [VolumeStackEntry],src:&[VolumeStackEntry]){
    let mut index=0;
    loop{
        let entry=integrator_state_read_volume_stack(src,index);
        integrator_state_write_volume_stack(dst,index,entry);
        index+=1;
        if entry.shader==SHADER_NONE||index>=dst.len(){break;}}}
pub fn integrator_state_copy_volume_stack_to_shadow(
    kernel_features:u64,shadow_stack:&mut [VolumeStackEntry],
    stack:&[VolumeStackEntry]){
    if kernel_features&KERNEL_FEATURE_VOLUME!=0{
        copy_stack(shadow_stack,stack);}}
pub fn integrator_state_copy_volume_stack(kernel_features:u64,
    to_stack:&mut [VolumeStackEntry],stack:&[VolumeStackEntry]){
    if kernel_features&KERNEL_FEATURE_VOLUME!=0{
        copy_stack(to_stack,stack);}}
pub fn integrator_state_read_shadow_volume_stack(
    stack:&[VolumeStackEntry],i:usize)->VolumeStackEntry{
    integrator_state_read_volume_stack(stack,i)}
pub fn integrator_state_shadow_volume_stack_is_empty(
    kernel_features:u64,stack:&[VolumeStackEntry])->bool{
    integrator_state_volume_stack_is_empty(kernel_features,stack)}
pub fn integrator_state_write_shadow_volume_stack(
    stack:&mut [VolumeStackEntry],i:usize,entry:VolumeStackEntry){
    integrator_state_write_volume_stack(stack,i,entry);}
pub fn integrator_state_write_shadow_isect(
    shadow_isect:&mut [Intersection],isect:&Intersection,index:usize){
    if index<shadow_isect.len(){shadow_isect[index]=*isect;}}
pub fn integrator_state_read_shadow_isect(
    shadow_isect:&[Intersection],index:usize)->Intersection{
    shadow_isect.get(index).copied().unwrap_or_default()}
/// Shadow-linking light intersection reuses slot 0 (self uses last).
pub fn integrator_state_write_shadow_light_isect(
    shadow_isect:&mut [Intersection],isect:&Intersection){
    debug_assert!(shadow_isect.len()>1);
    integrator_state_write_shadow_isect(shadow_isect,isect,0);}
pub fn integrator_state_read_shadow_light_isect(
    shadow_isect:&[Intersection])->Intersection{
    integrator_state_read_shadow_isect(shadow_isect,0)}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightSample{pub p:Vec3,pub d:Vec3,pub t:f32,pub pdf:f32,
    pub eval_fac:f32,pub object:i32,pub prim:i32,pub shader:i32,
    pub group:i32,pub light_type:i32,pub pdf_selection:f32,
    pub emitter_id:i32}
/// MNEE state packed into shadow slots: slot0 = light position/shader/
/// group+1/type, slot1 = wo/vertex count/self, slot2.t = eval_fac,
/// shadow_ray tmin/tmax = ls t/pdf, throughput in shadow_path.
#[derive(Clone,Debug,PartialEq)]
pub struct MneeShadowSlot{
    pub shadow_isect:[Intersection;3],
    pub shadow_ray:StoredShadowRay,
    pub throughput:Spectrum,pub owner:i32}
impl Default for MneeShadowSlot{fn default()->Self{Self{
    shadow_isect:[Intersection::default();3],
    shadow_ray:StoredShadowRay::default(),throughput:[0.0;3],
    owner:-1}}}
pub fn integrator_state_write_mnee_shadow_owner(
    slot:&mut MneeShadowSlot,owner:i32){
    slot.shadow_isect[2].prim=owner;slot.owner=owner;}
pub fn integrator_state_read_mnee_shadow_owner(
    slot:&MneeShadowSlot)->i32{slot.shadow_isect[2].prim}
#[allow(clippy::too_many_arguments)]
pub fn integrator_state_write_mnee(slot:&mut MneeShadowSlot,
    mnee_flag:&mut u8,ls:&LightSample,ray:&Ray,vertex_count:i32,
    throughput:Spectrum,wo:Vec3){
    slot.shadow_isect[0].t=ls.p[0];slot.shadow_isect[0].u=ls.p[1];
    slot.shadow_isect[0].v=ls.p[2];
    slot.shadow_isect[1].t=wo[0];slot.shadow_isect[1].u=wo[1];
    slot.shadow_isect[1].v=wo[2];
    slot.shadow_ray.tmin=ls.t;slot.shadow_ray.tmax=ls.pdf;
    slot.shadow_isect[2].t=ls.eval_fac;
    slot.shadow_ray.self_light_object=ls.object;
    slot.shadow_ray.self_light_prim=ls.prim;
    slot.shadow_isect[0].object=ls.shader;
    slot.shadow_isect[0].prim=ls.group+1;
    slot.shadow_isect[0].prim_type=ls.light_type;
    slot.shadow_isect[1].prim=vertex_count;
    slot.throughput=throughput;
    slot.shadow_ray.d=ls.d;slot.shadow_ray.p=ray.p;
    slot.shadow_ray.dp=ray.dp;slot.shadow_ray.dd=ray.dd;
    slot.shadow_isect[1].object=ray.self_.object;
    slot.shadow_isect[1].prim_type=ray.self_.prim;
    *mnee_flag|=PATH_MNEE_SAMPLED;}
pub fn integrator_state_read_mnee(slot:&MneeShadowSlot)
    ->(LightSample,i32){
    let ls=LightSample{
        p:[slot.shadow_isect[0].t,slot.shadow_isect[0].u,
           slot.shadow_isect[0].v],
        d:[slot.shadow_isect[1].t,slot.shadow_isect[1].u,
           slot.shadow_isect[1].v],
        t:slot.shadow_ray.tmin,pdf:slot.shadow_ray.tmax,
        eval_fac:slot.shadow_isect[2].t,
        object:slot.shadow_ray.self_light_object,
        prim:slot.shadow_ray.self_light_prim,
        shader:slot.shadow_isect[0].object,
        group:slot.shadow_isect[0].prim-1,
        light_type:slot.shadow_isect[0].prim_type,
        pdf_selection:0.0,emitter_id:EMITTER_NONE};
    (ls,slot.shadow_isect[1].prim)}
/// Rebuild the MNEE shadow ray: distant lights keep stored direction,
/// others aim at the light position; non-shadow-casting shaders set
/// tmin=tmax so nothing blocks.
pub fn integrator_state_read_mnee_ray(slot:&MneeShadowSlot,
    ls:&LightSample,path_ray_time:f32)->Ray{
    let mut ray=Ray::default();
    ray.p=slot.shadow_ray.p;
    if ls.t==f32::MAX{ray.d=slot.shadow_ray.d;ray.tmax=ls.t;}
    else{let(d,tmax)=safe_normalize_len(sub(ls.p,ray.p));
         ray.d=d;ray.tmax=tmax;}
    ray.tmin=if ls.shader&SHADER_CAST_SHADOW==0{ray.tmax}else{0.0};
    ray.time=path_ray_time;
    ray.dp=slot.shadow_ray.dp;ray.dd=slot.shadow_ray.dd;
    ray.self_.object=slot.shadow_isect[1].object;
    ray.self_.prim=slot.shadow_isect[1].prim_type;
    ray.self_.light_object=ls.object;
    ray.self_.light_prim=ls.prim;
    ray}
pub fn integrator_state_read_mnee_throughput(
    slot:&MneeShadowSlot)->Spectrum{slot.throughput}
/// Generic column copy over SoA stand-ins: absent columns skipped,
/// arrays copied elementwise up to their GPU length.
pub fn integrator_state_copy_only<T:Clone>(
    columns:&mut [(Option<Vec<T>>,Option<Vec<T>>)],
    to_state:usize,state:usize){
    for(dst,src)in columns.iter_mut(){
        if let(Some(dst),Some(src))=(dst,src){
            if to_state<dst.len()&&state<src.len(){
                dst[to_state]=src[state].clone();}}}}
/// Move = copy + terminate source; MNEE owner link follows the move.
pub fn integrator_state_move<T:Clone>(
    columns:&mut [(Option<Vec<T>>,Option<Vec<T>>)],
    to_state:usize,state:usize,source_queued:&mut u16,
    mnee_sampled:bool,slot:Option<&mut MneeShadowSlot>){
    integrator_state_copy_only(columns,to_state,state);
    *source_queued=0;
    if mnee_sampled{
        if let Some(slot)=slot{
            integrator_state_write_mnee_shadow_owner(
                slot,to_state as i32);}}}
pub fn integrator_shadow_state_copy_only<T:Clone>(
    columns:&mut [(Option<Vec<T>>,Option<Vec<T>>)],
    to_state:usize,state:usize){
    integrator_state_copy_only(columns,to_state,state);}
/// Shadow move: if the moved slot is MNEE-pending, the owning main
/// path's mnee_shadow_state must point at the new slot.
pub fn integrator_shadow_state_move<T:Clone>(
    columns:&mut [(Option<Vec<T>>,Option<Vec<T>>)],
    to_state:usize,state:usize,source_queued:&mut u16,
    moved_queued:u16,owner_mnee_shadow_state:Option<&mut i32>){
    integrator_shadow_state_copy_only(columns,to_state,state);
    *source_queued=0;
    if moved_queued as u32==K_SHADOW_PATH_MNEE_PENDING{
        if let Some(owner)=owner_mnee_shadow_state{
            *owner=to_state as i32;}}}
/// Shadow-catcher split copy (CPU subset): path, ray, isect and volume
/// stack; scheduling counters left untouched (INIT semantics after).
#[derive(Clone,Debug,PartialEq)]
pub struct SplitState{pub queued_kernel:u16,pub flag:u32,
    pub ray:StoredRay,pub isect:Intersection,
    pub volume_stack:Vec<VolumeStackEntry>}
pub fn integrator_state_shadow_catcher_split(source:&SplitState,
    kernel_features:u64)->SplitState{
    let mut to=source.clone();
    if kernel_features&KERNEL_FEATURE_VOLUME==0{
        // Stack not copied without the volume feature.
        for e in &mut to.volume_stack{*e=EMPTY_ENTRY;}}
    to}
/// Bounce accessors (main and shadow share the shape).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct BounceCounts{pub bounce:u16,pub diffuse:u16,pub glossy:u16,
    pub transmission:u16,pub transparent:u16,pub portal:u16}
pub fn integrator_state_bounce(c:&BounceCounts)->i32{c.bounce as i32}
pub fn integrator_state_diffuse_bounce(c:&BounceCounts)->i32{
    c.diffuse as i32}
pub fn integrator_state_glossy_bounce(c:&BounceCounts)->i32{
    c.glossy as i32}
pub fn integrator_state_transmission_bounce(c:&BounceCounts)->i32{
    c.transmission as i32}
pub fn integrator_state_transparent_bounce(c:&BounceCounts)->i32{
    c.transparent as i32}
pub fn integrator_state_portal_bounce(kernel_features:u64,
    c:&BounceCounts)->i32{
    if kernel_features&KERNEL_FEATURE_NODE_PORTAL!=0{
        c.portal as i32}else{0}}
/// LCG seed from path/shadow RNG fields; bake state seeds zero.
pub fn integrator_state_lcg_init(rng_pixel:u32,rng_offset:u16,
    sample:u32,hash:u32,lcg:&dyn Fn(u32,u32,u32,u32)->u32)->u32{
    lcg(rng_pixel,rng_offset as u32,sample,hash)}
pub fn integrator_state_lcg_init_bake(_hash:u32)->u32{0}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ray_and_self_round_trip(){
   let ray=Ray{p:[1.0;3],d:[0.0,0.0,1.0],tmin:0.1,tmax:9.0,
     time:0.5,dp:0.2,dd:0.3,self_:RaySelf{object:1,prim:2,
     light_object:3,light_prim:4}};
   let mut stored=StoredRay::default();
   integrator_state_write_ray(&mut stored,&ray);
   let mut back=Ray::default();
   integrator_state_read_ray(&stored,&mut back);
   assert_eq!(back.p,ray.p);assert_eq!(back.tmax,9.0);
   let mut isects=vec![Intersection::default();4];
   let mut sray=StoredShadowRay::default();
   integrator_state_write_shadow_ray_self(&mut isects,&mut sray,&ray);
   let mut back2=Ray::default();
   integrator_state_read_shadow_ray_self(&isects,&sray,&mut back2);
   assert_eq!(back2.self_,ray.self_);}
 #[test]fn volume_stack_copy_sentinel(){
   let src=[VolumeStackEntry{object:0,shader:5},EMPTY_ENTRY,
            VolumeStackEntry{object:9,shader:9}];
   let mut dst=[EMPTY_ENTRY;3];
   integrator_state_copy_volume_stack(KERNEL_FEATURE_VOLUME,
       &mut dst,&src);
   assert_eq!(dst[0].shader,5);
   assert_eq!(dst[2],EMPTY_ENTRY); // past sentinel untouched
   assert!(!integrator_state_volume_stack_is_empty(
       KERNEL_FEATURE_VOLUME,&src));
   assert!(integrator_state_volume_stack_is_empty(0,&src));}
 #[test]fn mnee_pack_round_trip(){
   let ls=LightSample{p:[1.0,2.0,3.0],d:[0.0,0.0,1.0],t:4.0,
     pdf:0.25,eval_fac:0.5,object:6,prim:7,shader:SHADER_CAST_SHADOW|9,
     group:2,light_type:0,pdf_selection:0.0,emitter_id:0};
   let ray=Ray{p:[0.0;3],self_:RaySelf{object:1,prim:2,
     light_object:6,light_prim:7},..Default::default()};
   let mut slot=MneeShadowSlot::default();let mut flag=0u8;
   integrator_state_write_mnee(&mut slot,&mut flag,&ls,&ray,3,
       [0.5;3],[0.0,1.0,0.0]);
   assert_eq!(flag,PATH_MNEE_SAMPLED);
   let(back,count)=integrator_state_read_mnee(&slot);
   assert_eq!(count,3);assert_eq!(back.p,ls.p);
   assert_eq!(back.d,[0.0,1.0,0.0]);assert_eq!(back.group,2);
   assert_eq!(back.emitter_id,EMITTER_NONE);
   let shadow=integrator_state_read_mnee_ray(&slot,&back,0.5);
   assert_eq!(shadow.tmin,0.0);
   assert!((shadow.tmax-14.0f32.sqrt()).abs()<1e-5);}}
