//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_resolve.bsl.hh";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute resolve: combine focus/slight-focus/foreground/background/hole-fill layers by CoC and weights, neighbourhood clamp against stable colour, optional debug layer colours";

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
 binding(0,"sampler2d_depth","depth_tx","depth"),binding(1,"sampler2d","color_tx","float"),
 binding(2,"sampler2d","color_bg_tx","float"),binding(3,"sampler2d","color_fg_tx","float"),
 binding(4,"sampler2d","color_hole_fill_tx","float"),binding(7,"sampler2d","weight_bg_tx","float"),
 binding(8,"sampler2d","weight_fg_tx","float"),binding(9,"sampler2d","weight_hole_fill_tx","float"),
 binding(10,"sampler2d","stable_color_tx","float"),
 binding(2,"image_write","out_color_img","SFLOAT_16_16_16_16")];
pub const DEBUG_HOLE_FILL:Vec3=[0.2,0.1,1.0];
pub const DEBUG_BACKGROUND:Vec3=[0.1,0.2,1.0];
pub const DEBUG_SLIGHT_FOCUS:Vec3=[1.0,0.2,0.1];
pub const DEBUG_FOCUS:Vec3=[1.0,1.0,0.1];
pub const DEBUG_FOREGROUND:Vec3=[0.2,1.0,0.1];
#[derive(Clone,Copy,Debug,Default)]
pub struct ResolveLayers{pub focus:Vec4,pub slight_focus:Vec4,pub background:Vec4,
 pub foreground:Vec4,pub hole_fill:Vec4,pub weight_bg:f32,pub weight_fg:f32,
 pub weight_hole_fill:f32,pub coc:f32}
/// Clamp colour to the neighbourhood bounding box scaled by weight, the
/// anti-ghosting step against the stable (history) colour.
pub fn neighborhood_clamp(color:Vec3,box_min:Vec3,box_max:Vec3,weight:f32)->Vec3{
 let mut out=[0.0;3];
 for i in 0..3{let clamped=color[i].clamp(box_min[i],box_max[i]);
  out[i]=mix(color[i],clamped,saturate(weight));}
 out}
pub fn slight_focus_weight(coc:f32,max_slight_radius:f32)->f32{
 saturate(1.0-coc.abs()/max_slight_radius.max(1e-6))}
/// Layer compositing order: hole-fill under background, slight-focus over
/// focus by CoC, foreground last with its occlusion weight.
pub fn resolve(layers:&ResolveLayers,max_slight_radius:f32)->Vec4{
 let bg_w=saturate(layers.weight_bg);
 let mut color=mix3([layers.hole_fill[0],layers.hole_fill[1],layers.hole_fill[2]],
   [layers.background[0],layers.background[1],layers.background[2]],bg_w);
 let focus_mix=if layers.coc.abs()<1.0{1.0}else{slight_focus_weight(layers.coc,max_slight_radius)};
 let focus_color=mix3([layers.slight_focus[0],layers.slight_focus[1],layers.slight_focus[2]],
   [layers.focus[0],layers.focus[1],layers.focus[2]],saturate(1.0-layers.coc.abs()));
 color=mix3(color,focus_color,focus_mix*saturate(1.0-bg_w*0.5));
 let fg_w=saturate(layers.weight_fg);
 color=mix3(color,[layers.foreground[0],layers.foreground[1],layers.foreground[2]],fg_w);
 [color[0],color[1],color[2],1.0]}
pub fn debug_layer_color(layers:&ResolveLayers)->Vec3{
 if layers.weight_fg>0.5{DEBUG_FOREGROUND}
 else if layers.coc.abs()<1.0{DEBUG_FOCUS}
 else if layers.coc.abs()<8.0{DEBUG_SLIGHT_FOCUS}
 else if layers.weight_bg>0.5{DEBUG_BACKGROUND}else{DEBUG_HOLE_FILL}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn foreground_wins(){let mut l=ResolveLayers::default();
  l.foreground=[1.0,0.0,0.0,1.0];l.weight_fg=1.0;l.coc=-20.0;
  assert_eq!(resolve(&l,8.0)[0],1.0);}
 #[test] fn clamp_bounds(){assert_eq!(neighborhood_clamp([2.0,0.5,-1.0],[0.0;3],[1.0;3],1.0),
  [1.0,0.5,0.0]);}}
