//! Shadow-ray intersection: opaque test or transparent hit collection.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/intersect_shadow.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/intersect_shadow.h";
pub const ORIGINAL_LINES:u32=188;
pub const STATUS:&str="written";
pub type Spectrum=[f32;3];
pub const PATH_RAY_VISIBILITY_SHADOW_OPAQUE:u32=1<<5;
pub const PATH_RAY_VISIBILITY_SHADOW_TRANSPARENT:u32=1<<6;
pub const PATH_RAY_VISIBILITY_SHADOW:u32=
    PATH_RAY_VISIBILITY_SHADOW_OPAQUE|PATH_RAY_VISIBILITY_SHADOW_TRANSPARENT;
pub const PATH_RAY_SHADOW_CATCHER_PASS:u32=1<<22;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_CPU:u32=1024;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_GPU:u32=4;
pub const K_INTERSECT_SHADOW:u32=3;pub const K_SHADE_SHADOW:u32=15;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,
    pub object:i32,pub prim_type:i32}
/// Shadow-catcher paths see visibility shifted into the high bits.
pub fn shadow_catcher_path_visibility(path_flag:u32,visibility:u32)->u32{
    if path_flag&PATH_RAY_SHADOW_CATCHER_PASS!=0{visibility<<16}
    else{visibility}}
pub fn integrate_intersect_shadow_visibility(path_flag:u32)->u32{
    shadow_catcher_path_visibility(path_flag,PATH_RAY_VISIBILITY_SHADOW)}
/// Opaque-only test: mask keeps opaque bits in both regular and
/// shadow-catcher (shifted) positions. Packed hit count is cleared
/// only when nothing was hit, so shade_shadow ignores intersections.
pub fn integrate_intersect_shadow_opaque(visibility:u32,
    scene_intersect_shadow:&dyn Fn(u32)->bool,
    packed_num_hits:&mut u32)->bool{
    let opaque_mask=(PATH_RAY_VISIBILITY_SHADOW_OPAQUE<<16)
        |PATH_RAY_VISIBILITY_SHADOW_OPAQUE;
    let opaque_hit=scene_intersect_shadow(visibility&opaque_mask);
    if !opaque_hit{*packed_num_hits=0;}
    opaque_hit}
pub fn integrate_shadow_max_transparent_hits(transparent_max_bounce:i32,
    transparent_bounce:i32)->i32{
    (transparent_max_bounce-transparent_bounce).max(0)}
pub fn shadow_intersections_compare(a:&Intersection,b:&Intersection)->i32{
    if a.t<b.t{-1}else if a.t>b.t{1}else{0}}
/// Sort recorded hits by distance (bubble sort on GPU for its memory
/// pattern, qsort on CPU; same ordering either way).
pub fn sort_shadow_intersections(isects:&mut [Intersection]){
    debug_assert!(!isects.is_empty());
    let mut n=isects.len();
    loop{
        let mut swapped=false;
        for j in 0..n.saturating_sub(1){
            if isects[j].t>isects[j+1].t{
                isects.swap(j,j+1);swapped=true;}}
        if n>0{n-=1;}
        if !swapped{break;}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TransparentResult{pub opaque_hit:bool,
    pub throughput:Spectrum,pub packed_num_hits:u32,
    pub num_recorded_hits:u32}
/// Transparent shadow collection: baked transparency throughput can
/// bypass recording; zero throughput means fully opaque. Recorded hits
/// are capped at the state array size and sorted by distance.
pub fn integrate_intersect_shadow_transparent(max_transparent_hits:u32,
    isect_size:u32,throughput_in:Spectrum,
    scene_intersect_shadow_all:&dyn Fn(u32)->(u32,Spectrum,Vec<Intersection>),
    recorded:&mut Vec<Intersection>)->TransparentResult{
    let(num_hits,baked,hits)=
        scene_intersect_shadow_all(max_transparent_hits);
    let opaque_hit=baked.iter().all(|&c|c==0.0);
    let mut throughput=throughput_in;
    if baked!=[1.0;3]{
        for i in 0..3{throughput[i]*=baked[i];}}
    if opaque_hit{
        return TransparentResult{opaque_hit,throughput,
            packed_num_hits:0,num_recorded_hits:0};}
    let num_recorded=num_hits.min(isect_size);
    *recorded=hits.into_iter().take(num_recorded as usize).collect();
    if num_recorded>0{sort_shadow_intersections(recorded);}
    TransparentResult{opaque_hit,throughput,packed_num_hits:num_hits,
        num_recorded_hits:num_recorded}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShadowIntersectOutcome{Terminate{current_kernel:u32},
    ShadeShadow{next_kernel:u32}}
/// Kernel entry: transparent path when enabled in the scene, opaque
/// otherwise; opaque hit ends the shadow path here.
pub fn integrator_intersect_shadow(transparent_shadows_enabled:bool,
    transparent_shadows_scene:bool,opaque:&dyn Fn()->bool,
    transparent:&dyn Fn()->bool)->ShadowIntersectOutcome{
    let opaque_hit=if transparent_shadows_enabled
        &&transparent_shadows_scene{transparent()}else{opaque()};
    if opaque_hit{ShadowIntersectOutcome::Terminate{
        current_kernel:K_INTERSECT_SHADOW}}
    else{ShadowIntersectOutcome::ShadeShadow{next_kernel:K_SHADE_SHADOW}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn visibility_and_opaque_mask(){
   assert_eq!(integrate_intersect_shadow_visibility(0),
              PATH_RAY_VISIBILITY_SHADOW);
   assert_eq!(integrate_intersect_shadow_visibility(
       PATH_RAY_SHADOW_CATCHER_PASS),PATH_RAY_VISIBILITY_SHADOW<<16);
   let mut packed=9;
   let hit=integrate_intersect_shadow_opaque(
       PATH_RAY_VISIBILITY_SHADOW,
       &|mask|{assert_eq!(mask,PATH_RAY_VISIBILITY_SHADOW_OPAQUE);false},
       &mut packed);
   assert!(!hit);assert_eq!(packed,0);}
 #[test]fn max_hits_sort_transparent(){
   assert_eq!(integrate_shadow_max_transparent_hits(8,3),5);
   assert_eq!(integrate_shadow_max_transparent_hits(8,9),0);
   let mut rec=Vec::new();
   let mk=|t:f32|Intersection{t,..Default::default()};
   let r=integrate_intersect_shadow_transparent(8,4,[1.0;3],
       &|_|(3,[0.5;3],vec![mk(3.0),mk(1.0),mk(2.0)]),&mut rec);
   assert!(!r.opaque_hit);assert_eq!(r.packed_num_hits,3);
   assert_eq!(rec.iter().map(|i|i.t).collect::<Vec<_>>(),
              vec![1.0,2.0,3.0]);
   assert_eq!(r.throughput,[0.5;3]);}}
