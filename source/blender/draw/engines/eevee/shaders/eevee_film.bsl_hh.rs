//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_film.bsl.hh";
pub const ORIGINAL_LINES: u32 = 1564;
pub const STATUS: &str = "written-partial: panoramic sample ownership/jitter, Catmull-Rom history resampling and per-pass accumulation simplified to weight/store/convert mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "film accumulation and display: sample weighting by filter, accumulation of combined/colour/value/depth/cryptomatte passes, history copy with motion vectors, display conversion and pass-convert variants";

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

pub const HALF_MAX:f32=65504.0;
pub const BINDINGS:&[Binding]=&[
 binding(0,"sampler2d_depth","depth_tx","depth"),binding(1,"sampler2d","combined_tx","float"),
 binding(2,"sampler2d","vector_tx","float"),binding(3,"sampler2d_array","rp_color_tx","float"),
 binding(4,"sampler2d_array","rp_value_tx","float"),binding(6,"sampler2d","cryptomatte_tx","float"),
 binding(5,"sampler2d","in_combined_tx","float"),
 binding(0,"image_read_array","in_weight_img","SFLOAT_32"),
 binding(1,"image_write_array","out_weight_img","SFLOAT_32"),
 binding(2,"image_read_write","out_combined_img","SFLOAT_16_16_16_16"),
 binding(3,"image_read_write","depth_img","SFLOAT_32"),
 binding(4,"image_read_write_array","color_accum_img","SFLOAT_16_16_16_16"),
 binding(5,"image_read_write_array","value_accum_img","SFLOAT_16"),
 binding(6,"image_read_write","denoising_depth_img","SFLOAT_32")];
#[derive(Clone,Copy,Debug)]
pub struct FilmConstants{pub filter_radius:f32,pub sample_count:i32,pub extent:IVec2}
/// Depth texture value to scene distance (reverse-Z aware stand-in).
pub fn depth_convert_to_scene(depth:f32,near:f32,far:f32,reversed:bool)->f32{
 let d=if reversed{1.0-depth}else{depth};
 near*far/(far-d*(far-near)).max(1e-6)}
pub fn display_depth_amend(depth:f32)->f32{if depth>=1.0{0.0}else{depth}}
/// YCoCg + opacity packing used for 16f-friendly accumulation.
pub fn rgb_to_ycocg_opacity(c:Vec4)->Vec4{
 [0.25*c[0]+0.5*c[1]+0.25*c[2],0.5*c[0]-0.5*c[2],-0.25*c[0]+0.5*c[1]-0.25*c[2],c[3]]}
pub fn ycocg_to_rgb(c:Vec4)->Vec4{
 [c[0]+c[1]-c[2],c[0]+c[2],c[0]-c[1]-c[2],c[3]]}
pub fn luma_weight(luma:f32)->f32{1.0/(1.0+luma.max(0.0))}
/// Dithered clamp so values survive half-float storage without banding.
pub fn patch_float_for_16f_storage(value:f32,dither:f32)->f32{
 (value+dither/65504.0).clamp(-HALF_MAX,HALF_MAX)}
pub fn patch_color_for_16f_storage(color:Vec4,dither:f32)->Vec4{
 let mut o=[0.0;4];for i in 0..4{o[i]=patch_float_for_16f_storage(color[i],dither);}o}
pub fn safe_divide_even_color(a:Vec4,b:Vec4)->Vec4{
 let mut o=[0.0;4];for i in 0..4{o[i]=if b[i].abs()>1e-8{a[i]/b[i]}else{0.0};}o}
#[derive(Clone,Copy,Debug,Default)]
pub struct FilmSample{pub texel:IVec2,pub weight:f32,pub depth:f32}
pub fn sample_is_black(color:Vec4)->bool{color[0]==0.0&&color[1]==0.0&&color[2]==0.0}
/// Filter weight of a jittered sample at the given offset (Gaussian-ish).
pub fn sample_weight(offset:Vec2,filter_radius:f32)->f32{
 let r2=(offset[0]*offset[0]+offset[1]*offset[1])/(filter_radius*filter_radius).max(1e-6);
 (-r2*2.0).exp()}
/// Accumulate one sample into colour + weight accumulators.
pub fn sample_accum(color:Vec4,weight:f32,accum:&mut Vec4,weight_accum:&mut f32){
 for i in 0..4{accum[i]+=color[i]*weight;}
 *weight_accum+=weight;}
pub fn sample_accum_value(value:f32,weight:f32,accum:&mut f32){*accum+=value*weight;}
pub fn sample_accum_mist(distance:f32,weight:f32,accum:&mut f32){
 *accum+=distance*weight;}
/// Cryptomatte accumulation: merge id/weight, keeping the largest weights.
pub fn cryptomatte_accum(samples:&mut Vec<Vec2>,id:f32,weight:f32,max_levels:usize){
 if let Some(s)=samples.iter_mut().find(|s|s[0]==id){s[1]+=weight;return;}
 samples.push([id,weight]);
 samples.sort_by(|a,b|b[1].partial_cmp(&a[1]).unwrap_or(std::cmp::Ordering::Equal));
 samples.truncate(max_levels);}
pub fn clamp_negative_values(color:Vec4)->Vec4{
 [color[0].max(0.0),color[1].max(0.0),color[2].max(0.0),color[3].max(0.0)]}
/// Catmull-Rom weights for history resampling at fractional offset t.
pub fn catmull_rom_weights(t:f32)->[f32;4]{
 let t2=t*t;let t3=t2*t;
 [-0.5*t3+t2-0.5*t,1.5*t3-2.5*t2+1.0,-1.5*t3+2.0*t2+0.5*t,0.5*t3-0.5*t2]}
pub fn aabb_clipping_alpha(origin:f32,direction:f32,lo:f32,hi:f32)->f32{
 if direction.abs()<1e-8{return 1.0;}
 let t=if direction>0.0{(hi-origin)/direction}else{(lo-origin)/direction};
 t.clamp(0.0,1.0)}
/// History blend: less history where motion or colour change is large.
pub fn history_blend_factor(motion_px:f32,color_delta:f32,base:f32)->f32{
 saturate(base/(1.0+motion_px+color_delta*2.0))}
#[derive(Clone,Copy,Debug,Default)]
pub struct FilmFragOut{pub color:Vec4}
pub fn display_color(accum:Vec4,weight:f32,exposure:f32)->Vec4{
 let mut o=safe_divide_even_color(accum,[weight;4]);
 for i in 0..3{o[i]*=exposure;}
 clamp_negative_values(o)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConvertKind{Combined,Depth,Value,Color,Cryptomatte}
pub fn pass_convert(kind:ConvertKind,input:Vec4,weight:f32)->Vec4{match kind{
 ConvertKind::Combined=>display_color(input,weight,1.0),
 ConvertKind::Depth=>[input[0],0.0,0.0,1.0],
 ConvertKind::Value=>[input[0],input[0],input[0],1.0],
 ConvertKind::Color=>input,ConvertKind::Cryptomatte=>input}}
/// Panoramic face selection from camera direction (six cube faces).
pub fn panoramic_face(dir:Vec3)->i32{
 let a=[dir[0].abs(),dir[1].abs(),dir[2].abs()];
 if a[0]>=a[1]&&a[0]>=a[2]{if dir[0]>=0.0{0}else{1}}
 else if a[1]>=a[2]{if dir[1]>=0.0{2}else{3}}
 else if dir[2]>=0.0{4}else{5}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ycocg_roundtrip(){let c=[0.2,0.5,0.8,1.0];
  let r=ycocg_to_rgb(rgb_to_ycocg_opacity(c));
  for i in 0..4{assert!((r[i]-c[i]).abs()<1e-6);}}
 #[test] fn accum_and_display(){let (mut a,mut w)=([0.0;4],0.0);
  sample_accum([2.0,0.0,0.0,1.0],0.5,&mut a,&mut w);
  assert_eq!(display_color(a,w,1.0)[0],2.0);}
 #[test] fn catmull_sums_one(){let w=catmull_rom_weights(0.37);
  assert!((w.iter().sum::<f32>()-1.0).abs()<1e-6);}}
