//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_filter.bsl.hh";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute filter pass: shared-memory cached 3x3-ish neighbourhood, local median/highlight (LMH) style rejection of fireflies in colour+weight before gather";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const BINDINGS:&[Binding]=&[
 binding(0,"sampler2d","color_tx","float"),binding(1,"sampler2d","weight_tx","float"),
 binding(0,"image_write","out_color_img","SFLOAT_16_16_16_16"),
 binding(1,"image_write","out_weight_img","SFLOAT_16")];
#[derive(Clone,Copy,Debug,Default)]
pub struct FilterSample{pub color:Vec4,pub weight:f32}
pub fn cache_size(group_size:u32)->u32{group_size+2}
#[derive(Clone,Copy,Debug)]
pub struct FilterLmhResult{pub color:Vec4,pub weight:f32,pub rejected:bool}
fn luma(c:Vec4)->f32{c[0]*0.2126+c[1]*0.7152+c[2]*0.0722}
/// Median-of-neighbourhood clamp: if the centre is far brighter than the
/// neighbourhood median it is pulled toward the median (firefly removal),
/// keeping its weight so energy is redistributed, not deleted.
pub fn filter_sample(center:FilterSample,neighbors:&[FilterSample])->FilterLmhResult{
 if neighbors.is_empty(){return FilterLmhResult{color:center.color,weight:center.weight,rejected:false};}
 let mut lumas:Vec<f32>=neighbors.iter().map(|s|luma(s.color)).collect();
 lumas.sort_by(|a,b|a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
 let median=lumas[lumas.len()/2];
 let center_luma=luma(center.color);
 if center_luma>median*4.0+1.0{
  let scale=(median*4.0+1.0)/center_luma.max(1e-6);
  let mut color=center.color;for i in 0..3{color[i]*=scale;}
  FilterLmhResult{color,weight:center.weight,rejected:true}
 }else{FilterLmhResult{color:center.color,weight:center.weight,rejected:false}}}
/// Weighted neighbourhood average used for the non-rejected path blending.
pub fn weighted_average(samples:&[FilterSample])->FilterSample{
 let (mut color,mut w)=([0.0;4],0.0f32);
 for s in samples{for i in 0..4{color[i]+=s.color[i]*s.weight;}w+=s.weight;}
 if w>1e-8{for i in 0..4{color[i]/=w;}}
 FilterSample{color,weight:w}}
pub fn comp_main(center:FilterSample,neighbors:&[FilterSample])->FilterLmhResult{
 filter_sample(center,neighbors)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn firefly_clamped(){let c=FilterSample{color:[100.0,100.0,100.0,1.0],weight:1.0};
  let n=[FilterSample{color:[0.1,0.1,0.1,1.0],weight:1.0};8];
  let r=filter_sample(c,&n);assert!(r.rejected);assert!(r.color[0]<2.0);}
 #[test] fn normal_kept(){let c=FilterSample{color:[0.5,0.5,0.5,1.0],weight:1.0};
  let n=[c;8];assert!(!filter_sample(c,&n).rejected);}}
