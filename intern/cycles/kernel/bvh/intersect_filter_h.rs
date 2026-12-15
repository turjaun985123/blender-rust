//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/intersect_filter.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/intersect_filter.h";
pub const ORIGINAL_LINES: u32 = 311;
pub const STATUS: &str = "written-partial: hardware payload/state storage are stand-ins; shader-flag lookups are inputs";

pub type Vec3=[f32;3];
pub const ISECT_TEST_NONE:u32=0;
pub const ISECT_TEST_VISIBILITY_FLAG:u32=1<<0;
pub const ISECT_TEST_SHADOW_LINKING:u32=1<<1;
pub const ISECT_TEST_SELF_SHADOW:u32=1<<2;
pub const ISECT_TEST_ALL:u32=ISECT_TEST_VISIBILITY_FLAG|ISECT_TEST_SHADOW_LINKING
    |ISECT_TEST_SELF_SHADOW;
pub const PRIMITIVE_TRIANGLE:u32=1; pub const PRIMITIVE_CURVE:u32=2;
pub const PRIMITIVE_POINT:u32=4; pub const PRIMITIVE_ALL:u32=0xffff;
pub const SD_HAS_TRANSPARENT_SHADOW:i32=1<<0;
pub const SD_HAS_ONLY_VOLUME:i32=1<<1;
pub const SD_HAS_VOLUME:i32=1<<2;
pub const SD_OBJECT_HAS_VOLUME:u32=1<<0;
pub const CURVE_SHADOW_TRANSPARENCY_CUTOFF:f32=1e-4;
pub const INTEGRATOR_SHADOW_ISECT_SIZE:usize=8;
#[derive(Clone,Copy,Debug,Default)]
pub struct RaySelfPrimitives { pub object:i32, pub prim:i32, pub shadow_object:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Intersection { pub t:f32, pub u:f32, pub v:f32, pub prim:i32,
    pub object:i32, pub ty:u32 }
#[derive(Clone,Debug)]
pub struct BvhPayload { pub ray_self:RaySelfPrimitives, pub ray_visibility:u32,
    pub ray_time:f32 }
impl Default for BvhPayload { fn default()->Self{ Self{
    ray_self:RaySelfPrimitives::default(),ray_visibility:0,ray_time:0.0} } }
#[derive(Clone,Debug)]
pub struct BvhShadowAllPayload { pub base:BvhPayload,
    pub max_transparent_hits:u32, pub num_transparent_hits:u32,
    pub max_record_isect_t:f32, pub record_isect_index:u32,
    pub num_recorded_hits:u32, pub throughput:Vec3,
    pub recorded:Vec<Intersection> }
impl BvhShadowAllPayload {
    pub fn new(max_transparent_hits:u32,max_record_isect_t:f32)->Self{ Self{
        base:BvhPayload::default(),max_transparent_hits,num_transparent_hits:0,
        max_record_isect_t,record_isect_index:0,num_recorded_hits:0,
        throughput:[1.0;3],recorded:Vec::new()} } }
/// Scene lookups the filter needs, supplied by the caller.
#[derive(Clone,Copy,Debug,Default)]
pub struct FilterScene { pub object_visibility:u32, pub shader_flags:i32,
    pub skip_shadow_link:bool, pub skip_self_shadow:bool,
    pub already_recorded:bool, pub curve_transparency:Vec3 }
/// Any-hit shadow filter. Returns true = filtered/continue traversal,
/// false = stop (light blocked). Records the closest transparent hits.
pub fn bvh_shadow_all_anyhit_filter(payload:&mut BvhShadowAllPayload,
        isect:&Intersection,scene:&FilterScene,perform_tests:u32,
        enabled_types:u32,transparent_shadows:bool,ray_visibility:u32)->bool{
    if perform_tests&ISECT_TEST_VISIBILITY_FLAG!=0
        && scene.object_visibility&ray_visibility==0 { return true; }
    if perform_tests&ISECT_TEST_SHADOW_LINKING!=0&&scene.skip_shadow_link {
        return true; }
    if perform_tests&ISECT_TEST_SELF_SHADOW!=0&&scene.skip_self_shadow {
        return true; }
    if !transparent_shadows { payload.throughput=[0.0;3]; return false; }
    if scene.shader_flags&SD_HAS_TRANSPARENT_SHADOW==0 {
        payload.throughput=[0.0;3]; return false; }
    if enabled_types&(PRIMITIVE_ALL&!PRIMITIVE_CURVE)!=0
        && isect.ty&PRIMITIVE_CURVE==0 && scene.already_recorded { return true; }
    if scene.shader_flags&SD_HAS_ONLY_VOLUME==0 {
        payload.num_transparent_hits+=1; }
    if payload.num_transparent_hits>payload.max_transparent_hits {
        payload.throughput=[0.0;3]; return false; }
    if enabled_types&PRIMITIVE_CURVE!=0&&isect.ty&PRIMITIVE_CURVE!=0 {
        for i in 0..3 { payload.throughput[i]*=scene.curve_transparency[i]; }
        if payload.throughput[0].max(payload.throughput[1])
            .max(payload.throughput[2])<CURVE_SHADOW_TRANSPARENCY_CUTOFF {
            payload.throughput=[0.0;3]; return false; }
        return true; }
    if enabled_types&(PRIMITIVE_ALL&!PRIMITIVE_CURVE)!=0 {
        payload.num_recorded_hits+=1;
        let n=payload.num_recorded_hits;
        if n as usize<=INTEGRATOR_SHADOW_ISECT_SIZE
            || isect.t<payload.max_record_isect_t {
            let idx=payload.record_isect_index as usize;
            if idx<payload.recorded.len() { payload.recorded[idx]=*isect; }
            else { payload.recorded.push(*isect); }
            if n as usize>=INTEGRATOR_SHADOW_ISECT_SIZE {
                // Next hit replaces the furthest recorded one.
                let (mut far_idx,mut far_t)=(0usize,f32::MIN);
                for (i,r) in payload.recorded.iter().enumerate() {
                    if r.t>far_t { far_t=r.t; far_idx=i; } }
                payload.max_record_isect_t=far_t;
                payload.record_isect_index=far_idx as u32;
            } else { payload.record_isect_index=n; }
        } }
    true }
/// Volume any-hit filter: false = accepted (volume triangle), true = ignore.
pub fn bvh_volume_anyhit_triangle_filter(object_visibility:u32,object_flag:u32,
        skip_self:bool,shader_flag:i32,ray_visibility:u32,
        do_visibility_check:bool)->bool{
    if do_visibility_check&&object_visibility&ray_visibility==0 { return true; }
    if object_flag&SD_OBJECT_HAS_VOLUME==0 { return true; }
    if skip_self { return true; }
    if shader_flag&SD_HAS_VOLUME==0 { return true; }
    false }
#[cfg(test)] mod tests { use super::*;
  fn scene()->FilterScene{ FilterScene{object_visibility:1,
      shader_flags:SD_HAS_TRANSPARENT_SHADOW,curve_transparency:[0.5;3],
      ..Default::default()} }
  #[test] fn opaque_blocks(){ let mut p=BvhShadowAllPayload::new(8,10.0);
    let mut s=scene(); s.shader_flags=0;
    assert!(!bvh_shadow_all_anyhit_filter(&mut p,&Intersection::default(),&s,
        ISECT_TEST_ALL,PRIMITIVE_ALL,true,1));
    assert_eq!(p.throughput,[0.0;3]); }
  #[test] fn transparent_records(){ let mut p=BvhShadowAllPayload::new(8,10.0);
    let isect=Intersection{t:2.0,ty:PRIMITIVE_TRIANGLE,..Default::default()};
    assert!(bvh_shadow_all_anyhit_filter(&mut p,&isect,&scene(),
        ISECT_TEST_ALL,PRIMITIVE_ALL,true,1));
    assert_eq!(p.recorded.len(),1); assert_eq!(p.num_transparent_hits,1); }
  #[test] fn curve_attenuates_without_recording(){
    let mut p=BvhShadowAllPayload::new(8,10.0);
    let isect=Intersection{t:1.0,ty:PRIMITIVE_CURVE,..Default::default()};
    assert!(bvh_shadow_all_anyhit_filter(&mut p,&isect,&scene(),
        ISECT_TEST_ALL,PRIMITIVE_ALL,true,1));
    assert_eq!(p.throughput,[0.5;3]); assert!(p.recorded.is_empty()); }
  #[test] fn volume_filter(){ assert!(!bvh_volume_anyhit_triangle_filter(
      1,SD_OBJECT_HAS_VOLUME,false,SD_HAS_VOLUME,1,true));
    assert!(bvh_volume_anyhit_triangle_filter(1,0,false,SD_HAS_VOLUME,1,true)); } }
