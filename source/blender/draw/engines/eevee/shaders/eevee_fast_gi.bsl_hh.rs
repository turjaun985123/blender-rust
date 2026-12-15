//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_fast_gi.bsl.hh";
pub const ORIGINAL_LINES: u32 = 1138;
pub const STATUS: &str = "written-partial: screen-space ray marching, spherical-harmonic projection and tile scan/denoise scheduling simplified to bitmask/visibility/weight mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fast GI / AO: horizon bitmask from slice angles, visibility and occlusion from bitmask (uniform and cosine weighted), sample setup/scan/denoise/resolve passes writing SH radiance, AO-only pass";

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

pub const BITMASK_LEN:i32=32;
pub const BINDINGS:&[Binding]=&[
 binding(1,"sampler2d_depth","depth_tx","depth"),
 binding(4,"sampler2d","fast_gi_radiance_0_tx","float"),
 binding(5,"sampler2d","fast_gi_radiance_1_tx","float"),
 binding(8,"sampler2d","fast_gi_radiance_2_tx","float"),
 binding(9,"sampler2d","fast_gi_radiance_3_tx","float"),
 binding(10,"sampler2d","screen_normal_tx","float"),
 binding(2,"image_write","sh_0_img","SFLOAT_16_16_16_16"),
 binding(3,"image_write","sh_1_img","UNORM_8_8_8_8"),
 binding(4,"image_write","sh_2_img","UNORM_8_8_8_8"),
 binding(5,"image_write","sh_3_img","UNORM_8_8_8_8")];
/// Mark horizon sectors between two angles (radians, -pi/2..pi/2 mapped
/// onto 32 bits) as occluded.
pub fn angles_to_bitmask(theta:Vec2)->u32{
 let to_bit=|a:f32|(((a/std::f32::consts::PI)+0.5)*BITMASK_LEN as f32)
  .clamp(0.0,BITMASK_LEN as f32) as i32;
 let (lo,hi)=(to_bit(theta[0].min(theta[1])),to_bit(theta[0].max(theta[1])));
 let mut mask=0u32;
 for b in lo..hi.min(BITMASK_LEN){mask|=1u32<<b;}
 mask}
pub fn bitmask_to_visibility_uniform(bitmask:u32)->f32{
 1.0-bitmask.count_ones() as f32/BITMASK_LEN as f32}
pub fn bitmask_to_occlusion_uniform(bitmask:u32)->f32{
 bitmask.count_ones() as f32/BITMASK_LEN as f32}
/// Cosine-weighted occlusion: sectors near the normal (bit centre) count
/// more, using the shader's grouped weight/mask table.
pub fn bitmask_to_occlusion_cosine(bitmask:u32)->f32{
 const WEIGHTS:[f32;4]=[0.0095061,0.0270951,0.0405571,0.0478421];
 const MASKS:[u32;4]=[0xF000000F,0x0F0000F0,0x00F00F00,0x000FF000];
 let mut occ=0.0;
 for i in 0..4{occ+=(bitmask&MASKS[i]).count_ones() as f32*WEIGHTS[i];}
 saturate(occ*2.0)}
/// Project the normal onto a slice plane: returns (angle, length) of the
/// projected normal used to weight horizon integration.
pub fn projected_normal_to_plane(normal:Vec3,slice_dir:Vec3)->(f32,f32){
 let n=norm3(normal);let d=norm3(slice_dir);
 let tangent=norm3([d[1],-d[0],0.0]);
 let x=dot3(n,d);let y=dot3(n,tangent);
 (y.atan2(x),(x*x+y*y).sqrt())}
#[derive(Clone,Copy,Debug)]
pub struct SampleInput{pub normal:Vec3,pub depth:f32,pub roughness:f32,pub processed:bool}
impl SampleInput{
 pub fn sample_normal_get(&self)->(Vec3,bool){(self.normal,self.processed)}
 /// Weight falls with depth difference and normal disagreement.
 pub fn sample_weight_get(&self,center_normal:Vec3,center_depth:f32,depth_scale:f32)->f32{
  let nd=saturate(dot3(norm3(self.normal),norm3(center_normal)));
  let dd=(-(self.depth-center_depth).abs()*depth_scale).exp();
  nd*nd*dd}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct SphericalHarmonicL1{pub l0:Vec4,pub l1:[Vec4;3]}
impl SphericalHarmonicL1{
 /// Accumulate radiance from a direction into L1 SH coefficients.
 pub fn add(&mut self,radiance:Vec3,dir:Vec3,weight:f32){
  let d=norm3(dir);
  for i in 0..3{self.l0[i]+=radiance[i]*weight;}
  for axis in 0..3{for i in 0..3{self.l1[axis][i]+=radiance[i]*d[axis]*weight;}}}
 pub fn evaluate(&self,normal:Vec3)->Vec3{
  let n=norm3(normal);let mut out=[self.l0[0],self.l0[1],self.l0[2]];
  for axis in 0..3{for i in 0..3{out[i]+=self.l1[axis][i]*n[axis]*0.5;}}
  clamp3(out,0.0,f32::MAX)}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct SampleOutput{pub sh:SphericalHarmonicL1}
#[derive(Clone,Copy,Debug)]
pub struct Tiles{pub tile_size:u32}
#[derive(Clone,Copy,Debug)]
pub struct Constants{pub slice_count:i32,pub sample_count:i32,pub ao_only:bool,pub reversed:bool}
/// One slice of horizon integration over precomputed horizon angles.
pub fn slice_occlusion(horizons:&[Vec2],cosine_weighted:bool)->f32{
 let mut mask=0u32;
 for &h in horizons{mask|=angles_to_bitmask(h);}
 if cosine_weighted{bitmask_to_occlusion_cosine(mask)}
 else{bitmask_to_occlusion_uniform(mask)}}
/// Resolve: AO factor from occlusion and roughness (rough surfaces keep
/// more ambient), radiance from SH along the normal.
pub fn resolve_ao(occlusion:f32,roughness:f32)->f32{
 saturate(1.0-occlusion*(1.0-roughness*0.5))}
pub fn denoise_weight(center:&SampleInput,sample:&SampleInput,depth_scale:f32)->f32{
 sample.sample_weight_get(center.normal,center.depth,depth_scale)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn full_mask_occludes(){assert_eq!(bitmask_to_occlusion_uniform(u32::MAX),1.0);
  assert_eq!(bitmask_to_visibility_uniform(0),1.0);}
 #[test] fn angles_mark_bits(){let m=angles_to_bitmask([-0.5,0.5]);
  assert!(m.count_ones()>4&&m.count_ones()<20);}
 #[test] fn sh_evaluates(){let mut sh=SphericalHarmonicL1::default();
  sh.add([1.0,0.5,0.0],[0.0,0.0,1.0],1.0);
  assert!(sh.evaluate([0.0,0.0,1.0])[0]>0.9);}}
