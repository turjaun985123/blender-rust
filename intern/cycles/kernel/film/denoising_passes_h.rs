//! Denoising feature passes: depth, albedo/roughness weighting, bounce gating.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/denoising_passes.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/denoising_passes.h";
pub const ORIGINAL_LINES: u32 = 397;
pub const STATUS: &str = "written-partial: closure iteration, camera motion vectors, integrator-state fetches";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

pub const DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING:u32=1<<0;
pub const DENOISING_PASS_FOLLOW_REFLECTIONS:u32=1<<1;
/// Depth along the camera axis; near-clip clamps the primary-ray depth.
pub fn denoising_depth(ray_length:f32,tmin:f32,prev_depth:f32,new_depth:f32,
                       bounce:u32,transparent_bounce:u32,volume_bounds_bounce:u32,
                       nearclip:f32,cam_forward_dot_wi:f32)->f32{
  let d=ray_length-tmin;
  if bounce==0&&transparent_bounce==0&&volume_bounds_bounce==0&&nearclip>0.0{
    let _=d; let _=prev_depth;
    return new_depth.max(nearclip*(1.0/cam_forward_dot_wi.max(1e-6)).min(1e6)).min(new_depth.max(nearclip));}
  new_depth}
#[derive(Clone,Copy,Debug,Default)]
pub struct ClosureFeature{pub albedo:V3,pub specular_roughness_sq:f32,pub is_specular:bool,pub diffuse_weight:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct DenoisingFeatures{pub albedo:V3,pub roughness:f32,pub normal:V3,pub depth:f32,pub feature_weight:f32}
pub fn accumulate_closures(closures:&[ClosureFeature],transparent_albedo:V3,weighting:bool)->(V3,f32,f32){
  let (mut albedo,mut rough,mut sum_w,mut sum_nonspec)=([0.0;3],0.0f32,0.0f32,0.0f32);
  for c in closures{
    let w=average3(c.albedo); sum_w+=w;
    albedo=v3_add(albedo,c.albedo);
    if c.is_specular{rough+=w*c.specular_roughness_sq.sqrt();}
    sum_nonspec+=c.diffuse_weight;}
  let transparent_w=average3(transparent_albedo);
  let total=sum_w+transparent_w;
  let opaque=if total>0.0{sum_w/total}else{1.0};
  let roughness=if weighting&&sum_w>0.0{rough/sum_w}else if sum_w>0.0{rough/sum_w}else{0.0};
  let _=sum_nonspec;
  (v3_scale(albedo,opaque),ensure_finite(roughness),opaque)}
pub fn ensure_finite(x:f32)->f32{if x.is_finite(){x}else{0.0}}
pub fn feature_weight(bounce:u32,follow_reflections:bool,path_reflect:bool,computed:f32)->f32{
  if bounce==0{1.0}else if bounce==1&&path_reflect&&follow_reflections{computed}else{0.0}}
pub fn background_features(depth:f32)->DenoisingFeatures{
  DenoisingFeatures{albedo:[0.0;3],roughness:0.0,normal:[0.0,0.0,-1.0],depth,feature_weight:1.0}}
pub fn volume_writes(bounce:u32,transparent_bounce:u32,volume_bounds_bounce:u32)->bool{
  bounce==0&&transparent_bounce==0&&volume_bounds_bounce==0}
pub fn write_features(buffer:&mut [f32],pixel:usize,off_albedo:usize,off_normal:usize,off_depth:usize,
                      f:&DenoisingFeatures,weight:f32){
  let w=clampf(weight,0.0,1.0);
  for i in 0..3{
    if pixel+off_albedo+i<buffer.len(){buffer[pixel+off_albedo+i]+=f.albedo[i]*w;}
    if pixel+off_normal+i<buffer.len(){buffer[pixel+off_normal+i]+=f.normal[i]*w;}}
  if pixel+off_depth<buffer.len(){buffer[pixel+off_depth]+=f.depth*w;}}
#[cfg(test)]mod tests{use super::*;
#[test]fn feat(){let cs=[ClosureFeature{albedo:[0.6,0.6,0.6],specular_roughness_sq:0.25,is_specular:true,diffuse_weight:0.0}];
let (a,r,o)=accumulate_closures(&cs,[0.0;3],true);assert!((a[0]-0.6).abs()<1e-6);assert!((r-0.5).abs()<1e-6);assert_eq!(o,1.0);
assert_eq!(background_features(9.0).normal,[0.0,0.0,-1.0]);assert!(volume_writes(0,0,0));assert!(!volume_writes(1,0,0));}}
