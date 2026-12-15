//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_scatter.bsl.hh";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "vertex/fragment scatter: expand one quad sprite per gather texel sized by CoC and bokeh LUT, fragment weights by occlusion texture and LUT radius, additive blending";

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

pub const FAST_GATHER_COC_ERROR:f32=0.0; // placeholder value replaced by pipeline constant
pub const BINDINGS:&[Binding]=&[
 binding(0,"uniform","dof_buf","DepthOfFieldData"),
 binding(0,"sampler2d","occlusion_tx","float"),binding(1,"sampler2d","bokeh_lut_tx","float")];
pub fn linearstep(p0:f32,p1:f32,v:Vec4)->Vec4{
 let mut o=[0.0;4];for i in 0..4{o[i]=saturate((v[i]-p0)/(p1-p0).max(1e-6));}o}
#[derive(Clone,Copy,Debug,Default)]
pub struct VertOut{pub uv:Vec2,pub color:Vec4,pub coc:f32,pub texel:IVec2}
#[derive(Clone,Copy,Debug)]
pub struct ScatterSprite{pub center_ndc:Vec2,pub radius_ndc:Vec2,pub coc:f32}
/// Sprite extent: CoC diameter in pixels converted to NDC, corrected for
/// the fast-gather CoC error factor used by the fragment stage.
pub fn sprite_radius_ndc(coc:f32,viewport:Vec2,correction:f32)->Vec2{
 let diameter=coc.abs()*2.0*correction;
 [diameter/viewport[0].max(1.0),diameter/viewport[1].max(1.0)]}
pub fn vert_main(texel:IVec2,coc:f32,viewport:Vec2,corner:Vec2)->(Vec4,VertOut){
 let center=[(texel[0] as f32+0.5)/viewport[0]*2.0-1.0,
             (texel[1] as f32+0.5)/viewport[1]*2.0-1.0];
 let radius=sprite_radius_ndc(coc,viewport,1.0-FAST_GATHER_COC_ERROR);
 let pos=[center[0]+corner[0]*radius[0],center[1]+corner[1]*radius[1]];
 ([pos[0],pos[1],0.0,1.0],VertOut{uv:corner,color:[0.0;4],coc,texel})}
#[derive(Clone,Copy,Debug,Default)]
pub struct FragOut{pub color:Vec4}
/// Fragment weight: inside the bokeh shape (LUT radius <= 1) full weight,
/// feathered edge, modulated by gather occlusion.
pub fn frag_main(color:Vec4,lut_radius:f32,occlusion:f32)->FragOut{
 let shape=1.0-saturate((lut_radius-0.9)/0.1);
 let w=shape*(1.0-saturate(occlusion));
 FragOut{color:[color[0]*w,color[1]*w,color[2]*w,w]}}
/// Additive accumulation of scattered sprites (CPU mirror of blending).
pub fn accumulate(dst:Vec4,src:FragOut)->Vec4{
 [dst[0]+src.color[0],dst[1]+src.color[1],dst[2]+src.color[2],dst[3]+src.color[3]]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn outside_shape_zero(){assert_eq!(frag_main([1.0;4],1.5,0.0).color[3],0.0);}
 #[test] fn occluded_zero(){assert_eq!(frag_main([1.0;4],0.0,1.0).color[3],0.0);}
 #[test] fn radius_scales(){assert!(sprite_radius_ndc(10.0,[100.0,100.0],1.0)[0]>
  sprite_radius_ndc(5.0,[100.0,100.0],1.0)[0]);}}
