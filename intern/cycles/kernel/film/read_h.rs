//! Film pass read-back: scaling, per-type pixel extraction, shadow-catcher matte.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/read.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/read.h";
pub const ORIGINAL_LINES: u32 = 599;
pub const STATUS: &str = "written-partial: pass-layout struct fields and overlay compositing variants";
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

#[derive(Clone,Copy,Debug)]
pub struct FilmConvert{pub exposure:f32,pub pass_stride:usize,pub use_light_pass:bool,
 pub pass_combined:usize,pub pass_alpha:usize}
impl Default for FilmConvert{fn default()->Self{Self{exposure:1.0,pass_stride:4,use_light_pass:false,pass_combined:0,pass_alpha:3}}}
pub fn transparency_to_alpha(transparency:f32)->f32{clampf(1.0-transparency,0.0,1.0)}
pub fn get_scale(sample_count:f32)->f32{if sample_count>0.0{1.0/sample_count}else{0.0}}
pub fn get_scale_exposure(c:&FilmConvert,sample_count:f32)->f32{get_scale(sample_count)*c.exposure}
pub fn get_scales(c:&FilmConvert,sample_count:f32)->Option<(f32,f32)>{
  if sample_count<=0.0{None}else{Some((get_scale(sample_count),get_scale_exposure(c,sample_count)))}}
fn at(buffer:&[f32],pixel:usize,off:usize)->f32{buffer.get(pixel+off).copied().unwrap_or(0.0)}
pub fn pass_depth(buffer:&[f32],pixel:usize,off:usize,scale:f32)->f32{at(buffer,pixel,off)*scale}
pub fn pass_mist(buffer:&[f32],pixel:usize,off:usize,scale:f32)->f32{clampf(at(buffer,pixel,off)*scale,0.0,1.0)}
pub fn pass_sample_count(buffer:&[f32],pixel:usize,off:usize)->f32{at(buffer,pixel,off)}
pub fn pass_float(buffer:&[f32],pixel:usize,off:usize,scale:f32)->f32{at(buffer,pixel,off)*scale}
pub fn pass_float3(buffer:&[f32],pixel:usize,off:usize,scale:f32)->V3{
  v3_scale([at(buffer,pixel,off),at(buffer,pixel,off+1),at(buffer,pixel,off+2)],scale)}
pub fn pass_float4(buffer:&[f32],pixel:usize,off:usize,scale:f32)->V4{
  [at(buffer,pixel,off)*scale,at(buffer,pixel,off+1)*scale,at(buffer,pixel,off+2)*scale,at(buffer,pixel,off+3)*scale]}
pub fn pass_motion(buffer:&[f32],pixel:usize,off:usize,scale:f32)->V4{pass_float4(buffer,pixel,off,scale)}
pub fn pass_cryptomatte(buffer:&[f32],pixel:usize,off:usize,slots:usize)->Vec<(f32,f32)>{
  (0..slots).map(|i|(at(buffer,pixel,off+i*2),at(buffer,pixel,off+i*2+1))).collect()}
/// RGBE shared-exponent decode.
pub fn rgbe_to_rgb(packed:f32)->V3{
  let b=packed.to_bits(); let e=((b>>24)&0xFF)as i32;
  if e==0{return [0.0;3];}
  let s=2f32.powi(e-136);
  [((b&0xFF)as f32+0.5)*s,(((b>>8)&0xFF)as f32+0.5)*s,(((b>>16)&0xFF)as f32+0.5)*s]}
pub fn pass_rgbe(buffer:&[f32],pixel:usize,off:usize,scale:f32)->V3{v3_scale(rgbe_to_rgb(at(buffer,pixel,off)),scale)}
pub fn pass_combined(buffer:&[f32],pixel:usize,c:&FilmConvert,sample_count:f32)->V4{
  let (scale,scale_exp)=get_scales(c,sample_count).unwrap_or((0.0,0.0));
  let rgb=pass_float3(buffer,pixel,c.pass_combined,scale_exp);
  [rgb[0],rgb[1],rgb[2],at(buffer,pixel,c.pass_alpha)*scale]}
pub fn safe_divide(a:V3,b:V3)->V3{let mut r=[0.0;3];for i in 0..3{r[i]=if b[i]!=0.0{a[i]/b[i]}else{0.0};}r}
pub fn shadow_catcher_denoised(matte:V3,background:V3)->V3{safe_divide(matte,background)}
pub fn shadow_catcher_matte_with_shadow(combined:V3,catcher:V3,alpha:f32)->V4{
  let m=v3_sub(combined,catcher);[m[0],m[1],m[2],alpha]}
pub fn apply_overlay(rgba:V4,overlay:V4)->V4{
  let a=clampf(overlay[3],0.0,1.0);
  [rgba[0]*(1.0-a)+overlay[0]*a,rgba[1]*(1.0-a)+overlay[1]*a,rgba[2]*(1.0-a)+overlay[2]*a,rgba[3].max(a)]}
#[cfg(test)]mod tests{use super::*;
#[test]fn read(){let b=vec![8.0,4.0,2.0,4.0];let c=FilmConvert{exposure:2.0,..Default::default()};
assert_eq!(pass_combined(&b,0,&c,4.0),[4.0,2.0,1.0,1.0]);
assert_eq!(transparency_to_alpha(0.25),0.75);assert_eq!(get_scale(0.0),0.0);
assert_eq!(safe_divide([1.0,2.0,3.0],[1.0,0.0,3.0]),[1.0,0.0,1.0]);}}
