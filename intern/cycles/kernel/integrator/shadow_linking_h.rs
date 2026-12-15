//! Shadow-linking scheduling and last-primitive save/restore.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shadow_linking.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shadow_linking.h";
pub const ORIGINAL_LINES:u32=69;
pub const STATUS:&str="written";
pub const KERNEL_FEATURE_SHADOW_LINKING:u64=1<<29;
pub const DEVICE_KERNEL_INTEGRATOR_INTERSECT_DEDICATED_LIGHT:u32=6;
/// Dedicated shadow rays are needed whenever the scene uses shadow
/// linking. Distant lights may use it without enabling light MIS, so
/// no finer-grained early-out is attempted.
pub fn shadow_linking_scene_need_shadow_ray(feature_enabled:bool,
    kernel_features:u64)->bool{
    feature_enabled&&kernel_features&KERNEL_FEATURE_SHADOW_LINKING!=0}
/// The main intersection is reused to carry the dedicated light between
/// kernels, so primitives needed for self-intersection checks after the
/// surface bounce are parked here and restored afterwards.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShadowLinkState{pub last_isect_prim:i32,
    pub last_isect_object:i32,pub dedicated_light_weight:u16}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IsectPrimitives{pub prim:i32,pub object:i32}
pub fn shadow_linking_store_last_primitives(link:&mut ShadowLinkState,
    isect:IsectPrimitives){
    link.last_isect_prim=isect.prim;
    link.last_isect_object=isect.object;}
pub fn shadow_linking_restore_last_primitives(link:&ShadowLinkState,
    isect:&mut IsectPrimitives){
    isect.prim=link.last_isect_prim;
    isect.object=link.last_isect_object;}
/// Next kernel to queue for the dedicated-light intersection, if needed.
pub fn shadow_linking_schedule_intersection_kernel(feature_enabled:bool,
    kernel_features:u64)->Option<u32>{
    if shadow_linking_scene_need_shadow_ray(feature_enabled,kernel_features){
        Some(DEVICE_KERNEL_INTEGRATOR_INTERSECT_DEDICATED_LIGHT)
    }else{None}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn need_and_schedule(){
   assert!(shadow_linking_scene_need_shadow_ray(
       true,KERNEL_FEATURE_SHADOW_LINKING));
   assert!(!shadow_linking_scene_need_shadow_ray(true,0));
   assert!(!shadow_linking_scene_need_shadow_ray(
       false,KERNEL_FEATURE_SHADOW_LINKING));
   assert_eq!(shadow_linking_schedule_intersection_kernel(
       true,KERNEL_FEATURE_SHADOW_LINKING),Some(6));
   assert_eq!(shadow_linking_schedule_intersection_kernel(true,0),None);}
 #[test]fn store_restore_round_trip(){
   let mut link=ShadowLinkState::default();
   shadow_linking_store_last_primitives(&mut link,
       IsectPrimitives{prim:7,object:3});
   let mut isect=IsectPrimitives{prim:-1,object:-1};
   shadow_linking_restore_last_primitives(&link,&mut isect);
   assert_eq!(isect,IsectPrimitives{prim:7,object:3});}}
