//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_cryptomatte_sort.bsl.hh";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute: per film texel and cryptomatte layer, load id/weight pairs packed two per RGBA32F texel, sort descending by weight until a zero weight, store back with a fence";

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

pub const CRYPTOMATTE_LEVELS_MAX: usize = 16;
pub const BINDINGS: &[Binding] = &[binding(0,"image_read_write","cryptomatte_img","SFLOAT_32_32_32_32")];
#[derive(Clone,Copy,Debug)]
pub struct Resources{pub cryptomatte_layer_len:i32,pub cryptomatte_samples_per_layer:i32}
impl Resources{
 pub fn pass_len(&self)->usize{((self.cryptomatte_samples_per_layer.max(0)+1)/2) as usize}
 /// Unpack `pass_len` RGBA texels of one layer into id/weight pairs.
 pub fn load_samples(&self,texels:&[Vec4])->[Vec2;CRYPTOMATTE_LEVELS_MAX]{
  let mut s=[[0.0;2];CRYPTOMATTE_LEVELS_MAX];
  for p in 0..self.pass_len().min(texels.len()){s[p*2]=[texels[p][0],texels[p][1]];s[p*2+1]=[texels[p][2],texels[p][3]];}
  s}
 /// Selection sort, descending weight, stopping at the first zero weight
 /// exactly like the shader (zero marks the end of valid samples).
 pub fn sort_samples(&self,samples:&mut [Vec2;CRYPTOMATTE_LEVELS_MAX]){
  let n=(self.cryptomatte_samples_per_layer.max(0) as usize).min(CRYPTOMATTE_LEVELS_MAX);
  for i in 0..n.saturating_sub(1){
   if samples[i][1]==0.0{break;}
   let (mut hi,mut hw)=(i,samples[i][1]);
   for j in i+1..n{if samples[j][1]==0.0{break;} if samples[j][1]>hw{hi=j;hw=samples[j][1];}}
   samples.swap(i,hi);}}
 pub fn store_samples(&self,samples:&[Vec2;CRYPTOMATTE_LEVELS_MAX])->Vec<Vec4>{
  (0..self.pass_len()).map(|p|[samples[p*2][0],samples[p*2][1],samples[p*2+1][0],samples[p*2+1][1]]).collect()}
}
/// Whole dispatch for one texel: returns false when outside the film extent.
pub fn sort_texel(res:&Resources,texel:IVec2,extent:IVec2,layers:&mut [Vec<Vec4>])->bool{
 if texel[0]>=extent[0]||texel[1]>=extent[1]||texel[0]<0||texel[1]<0{return false;}
 for layer in layers.iter_mut().take(res.cryptomatte_layer_len.max(0) as usize){
  let mut s=res.load_samples(layer);res.sort_samples(&mut s);*layer=res.store_samples(&s);}
 true}
pub const PIPELINE:&str="eevee_film_cryptomatte_post (compute, film group size squared)";
#[cfg(test)] mod tests{use super::*;
 #[test] fn sorts_descending(){let r=Resources{cryptomatte_layer_len:1,cryptomatte_samples_per_layer:4};
  let mut s=[[1.0,0.2],[2.0,0.9],[3.0,0.5],[4.0,0.0]];let mut a=[[0.0;2];16];a[..4].copy_from_slice(&s);
  r.sort_samples(&mut a);assert_eq!(a[0][0],2.0);assert_eq!(a[1][0],3.0);s[0]=a[0];}
 #[test] fn outside_extent_skips(){let r=Resources{cryptomatte_layer_len:1,cryptomatte_samples_per_layer:2};
  assert!(!sort_texel(&r,[9,0],[8,8],&mut [vec![[0.0;4]]]));}}
