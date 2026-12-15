//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_forward_resolve.bsl.hh";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment resolve of forward transparency: four transposed channel textures (or monochromatic packed) unpacked to dual-source radiance/transmittance, clamped to half-float max, render-pass store";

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
 binding(0,"sampler2d","transparency_r_tx","float"),
 binding(1,"sampler2d","transparency_g_tx","float"),
 binding(2,"sampler2d","transparency_b_tx","float"),
 binding(3,"sampler2d","transparency_a_tx","float")];
pub fn fullscreen_vert(vert_id:i32)->Vec4{
 let v=vert_id.rem_euclid(3);[((v&1)<<2) as f32-1.0,((v&2)<<1) as f32-1.0,0.0,1.0]}
#[derive(Clone,Copy,Debug,Default)]
pub struct ForwardResolveFragOut{pub radiance:Vec4,pub transmittance:Vec4}
/// channels[c] = (radiance_c, transmittance_c) as stored transposed.
pub fn resolve_frag(channels:[Vec2;4],monochromatic:bool,mono_data:Vec4)->ForwardResolveFragOut{
 let mut out=ForwardResolveFragOut::default();
 if monochromatic{
  out.radiance=[mono_data[0],mono_data[1],mono_data[2],0.0];
  out.transmittance=[mono_data[3];4];
 }else{
  for c in 0..4{out.radiance[c]=channels[c][0];out.transmittance[c]=channels[c][1];}
 }
 for c in 0..4{out.radiance[c]=out.radiance[c].min(HALF_MAX);}
 out}
/// Render-pass transparent colour: radiance rgb with transmittance alpha.
pub fn render_pass_color(out:&ForwardResolveFragOut)->Vec4{
 [out.radiance[0],out.radiance[1],out.radiance[2],out.transmittance[3]]}
/// Dual-source blend application over the framebuffer colour.
pub fn apply(framebuffer:Vec4,out:&ForwardResolveFragOut)->Vec4{
 [framebuffer[0]*out.transmittance[0]+out.radiance[0],
  framebuffer[1]*out.transmittance[1]+out.radiance[1],
  framebuffer[2]*out.transmittance[2]+out.radiance[2],
  framebuffer[3]*out.transmittance[3]+out.radiance[3]]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn transposed_unpack(){let o=resolve_frag(
  [[1.0,0.1],[2.0,0.2],[3.0,0.3],[4.0,0.4]],false,[0.0;4]);
  assert_eq!(o.radiance,[1.0,2.0,3.0,4.0]);assert_eq!(o.transmittance[3],0.4);}
 #[test] fn clamps_half(){let o=resolve_frag([[1e9,0.0];4],false,[0.0;4]);
  assert_eq!(o.radiance[0],HALF_MAX);}
 #[test] fn mono(){let o=resolve_frag([[0.0;2];4],true,[1.0,2.0,3.0,0.5]);
  assert_eq!(o.transmittance,[0.5;4]);}}
