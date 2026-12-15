//! Shadow-linking dedicated-light intersection: reservoir-pick one
//! emissive hit along the ray for a special shadow ray.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_dedicated_light.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str=
    "intern/cycles/kernel/integrator/intersect_dedicated_light.h";
pub const ORIGINAL_LINES:u32=234;
pub const STATUS:&str="written";
pub const SHADOW_LINK_MAX_INTERSECTION_COUNT:i32=1024;
pub const VOLUME_BOUNDS_MAX:i32=1024;
pub const SD_HAS_ONLY_VOLUME:i32=1<<19;
pub const SD_HAS_TRANSPARENT_SHADOW:i32=1<<17;
pub const SD_HAS_EMISSION:i32=1<<29;
pub const OBJECT_NONE:i32=-1;pub const PRIM_NONE:i32=-1;
pub const LIGHT_LINK_MASK_ALL:u64=!0;
pub const K_INTERSECT_DEDICATED_LIGHT:u32=6;
pub const K_SHADE_DEDICATED_LIGHT:u32=16;
pub const LCG_SEED_HASH:u32=0x68bc21eb;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
/// One mesh hit as seen by the picking loop, with the shader/object
/// facts the loop branches on.
#[derive(Clone,Copy,Debug)]
pub struct MeshHit{pub isect:Intersection,pub shader_flags:i32,
    pub light_link_match:bool,pub shadow_set_membership:u64,
    pub blocker_shadow_set:u32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PickResult{pub num_hits:i32,pub linked:Intersection,
    pub ray_tmax:f32}
/// Walk mesh hits in ray order. Emissive, light-linked hits whose shadow
/// set is not "all" enter a uniform reservoir (replace with probability
/// 1/num_hits). The walk stops at the first opaque blocker outside any
/// shadow set, or when transparent/volume-bounds bounce limits are hit;
/// ray tmax is clamped to that stop distance.
pub fn shadow_linking_pick_mesh_intersection(hits:&[MeshHit],
    mut num_hits:i32,mut linked:Intersection,ray_tmax:f32,
    mut transparent_bounce:i32,mut volume_bounds_bounce:i32,
    transparent_max_bounce:i32,lcg:&mut dyn FnMut()->f32)->PickResult{
    let mut tmax=ray_tmax;
    for hit in hits.iter().take(SHADOW_LINK_MAX_INTERSECTION_COUNT as usize){
        if hit.light_link_match&&hit.shader_flags&SD_HAS_EMISSION!=0
            &&hit.shadow_set_membership!=LIGHT_LINK_MASK_ALL{
            num_hits+=1;
            if linked.prim==PRIM_NONE||lcg()<1.0/num_hits as f32{
                linked=hit.isect;}
        }
        if hit.shader_flags&(SD_HAS_ONLY_VOLUME|SD_HAS_TRANSPARENT_SHADOW)==0{
            if hit.blocker_shadow_set==0{tmax=hit.isect.t;break;}
        }else if hit.shader_flags&SD_HAS_ONLY_VOLUME!=0{
            volume_bounds_bounce+=1;
            if volume_bounds_bounce>=VOLUME_BOUNDS_MAX{
                tmax=hit.isect.t;break;}
        }else{
            transparent_bounce+=1;
            if transparent_bounce>=transparent_max_bounce{
                tmax=hit.isect.t;break;}
        }
    }
    PickResult{num_hits,linked,ray_tmax:tmax}}
/// Mesh picks then lamp picks share one reservoir; zero total hits means
/// no dedicated shadow ray is needed. The hit count becomes the
/// dedicated-light weight (uniform-pick compensation).
pub fn shadow_linking_pick_light_intersection(mesh:PickResult,
    lamp_pick:&dyn Fn(Intersection,i32)->(Intersection,i32))
    ->Option<(Intersection,i32,f32)>{
    let(linked,num_hits)=lamp_pick(mesh.linked,mesh.num_hits);
    if num_hits==0{None}else{Some((linked,num_hits,mesh.ray_tmax))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DedicatedOutcome{
    /// Light picked: store last primitives, write isect, shade it.
    ShadeDedicatedLight{next_kernel:u32,dedicated_light_weight:i32},
    /// No light hit: fall through to the surface next kernel.
    SurfaceNextKernel}
pub fn shadow_linking_intersect(picked:Option<(Intersection,i32,f32)>)
    ->DedicatedOutcome{
    match picked{
        Some((_,num_hits,_))=>DedicatedOutcome::ShadeDedicatedLight{
            next_kernel:K_SHADE_DEDICATED_LIGHT,
            dedicated_light_weight:num_hits},
        None=>DedicatedOutcome::SurfaceNextKernel}}
/// Kernel entry: without shadow linking this kernel must never be
/// scheduled; with it, a failed pick continues the main path.
pub fn integrator_intersect_dedicated_light(feature_enabled:bool,
    picked:Option<(Intersection,i32,f32)>)->DedicatedOutcome{
    if !feature_enabled{return DedicatedOutcome::SurfaceNextKernel;}
    shadow_linking_intersect(picked)}
#[cfg(test)]mod tests{use super::*;
 fn hit(t:f32,flags:i32)->MeshHit{MeshHit{
   isect:Intersection{t,u:0.0,v:0.0,prim:t as i32,object:1,prim_type:1},
   shader_flags:flags,light_link_match:true,
   shadow_set_membership:0b10,blocker_shadow_set:1}}
 #[test]fn reservoir_and_blocker_stop(){
   let hits=[hit(1.0,SD_HAS_EMISSION),hit(2.0,SD_HAS_EMISSION),
             hit(3.0,0)];
   let mut hits2=hits;hits2[2].blocker_shadow_set=0;
   let mut draws=[0.9f32,0.1].into_iter();
   let r=shadow_linking_pick_mesh_intersection(&hits2,0,
       Intersection{prim:PRIM_NONE,..Default::default()},
       100.0,0,0,8,&mut||draws.next().unwrap_or(0.9));
   assert_eq!(r.num_hits,2);
   assert_eq!(r.linked.t,2.0); // 0.1 < 1/2 replaces
   assert_eq!(r.ray_tmax,3.0);}
 #[test]fn transparent_limit_and_mask_all(){
   let mut h=hit(1.0,SD_HAS_EMISSION|SD_HAS_TRANSPARENT_SHADOW);
   h.shadow_set_membership=LIGHT_LINK_MASK_ALL;
   let r=shadow_linking_pick_mesh_intersection(&[h],0,
       Intersection{prim:PRIM_NONE,..Default::default()},
       100.0,7,0,8,&mut||0.0);
   assert_eq!(r.num_hits,0); // mask-all hits are not dedicated
   assert_eq!(r.ray_tmax,1.0); // transparent bounce reaches max
   assert_eq!(integrator_intersect_dedicated_light(true,None),
              DedicatedOutcome::SurfaceNextKernel);}}
