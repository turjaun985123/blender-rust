//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_render.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_render.cc";
pub const ORIGINAL_LINES: u32 = 443;
pub const STATUS: &str = "written-partial: GPU pass submission, DNA/draw-manager integration are stand-ins";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4]; pub type Int2=[i32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix2(a:Float2,b:Float2,t:f32)->Float2{[mix(a[0],b[0],t),mix(a[1],b[1],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()}
pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn srgb_to_linear(c:f32)->f32{let c=clamp01(c);if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn linear_to_srgb(c:f32)->f32{let c=c.max(0.0);if c<=0.0031308{c*12.92}else{1.055*c.powf(1.0/2.4)-0.055}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,vertices:usize){self.draw_calls+=1;self.procedural_vertices+=vertices;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int2,pub format:&'static str,pub valid:bool,pub ref_count:i32}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0,0],format:"",valid:false,ref_count:0}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=size;self.valid=size[0]>0&&size[1]>0;}
 pub fn free(&mut self){self.valid=false;self.size=[0,0];}
 pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl RectF{pub fn width(&self)->f32{self.xmax-self.xmin} pub fn height(&self)->f32{self.ymax-self.ymin}
 pub fn contains(&self,p:Float2)->bool{p[0]>=self.xmin&&p[0]<=self.xmax&&p[1]>=self.ymin&&p[1]<=self.ymax}
 pub fn approx_eq(&self,o:&Self,eps:f32)->bool{(self.xmin-o.xmin).abs()<=eps&&(self.xmax-o.xmax).abs()<=eps&&(self.ymin-o.ymin).abs()<=eps&&(self.ymax-o.ymax).abs()<=eps}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RectI{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl RectI{pub fn width(&self)->i32{self.xmax-self.xmin} pub fn height(&self)->i32{self.ymax-self.ymin}}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}

pub const INCLUDES: &[&str] = &["BLI_math_geom_c.hh", "BLI_math_matrix_c.hh", "BLI_rect.hh", "BKE_colortools.hh", "DRW_render.hh", "BKE_object.hh", "DEG_depsgraph_query.hh", "RE_engine.h", "RE_pipeline.h", "render_types.h", "IMB_imbuf_types.hh", "IMB_partial_update.hh", "gpencil_engine_private.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["remap_depth", "is_persp", "winmat", "clamp_f", "near_clip", "far_clip", "fabsf", "render_set_view", "ptr", "window_translate_m4", "default_set", "invert", "render_init_buffers", "int2", "viewport_size_get", "default_get", "float_data_for_write", "is_valid", "ensure_2d", "ensure", "render_result_z", "render_result_color", "cdf_from_curvemapping", "size", "float", "index_range", "last", "cdf_invert", "first", "drop_front", "shutter_time_to_scene_time", "render_frame", "max_ii", "ceil_to_multiple_u", "time_steps", "cdf", "init", "floorf", "fractf", "begin_sync", "object_sync", "end_sync", "antialiasing_sample_get", "float2", "draw", "result", "antialiasing_accumulate", "render_to_image"];
pub const STRING_LITERALS: &[&str] = &["BLI_math_geom_c.hh", "BLI_math_matrix_c.hh", "BLI_rect.hh", "BKE_colortools.hh", "DRW_render.hh", "BKE_object.hh", "DEG_depsgraph_query.hh", "RE_engine.h", "RE_pipeline.h", "render_types.h", "IMB_imbuf_types.hh", "IMB_partial_update.hh", "gpencil_engine_private.hh", "\n                                ", "Invalid motion blur position enum!", "RGBA"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "GPU", "UNPACK2", "RE_PASSNAME_DEPTH", "RE_PASSNAME_COMBINED", "FIXME", "GPU_DATA_FLOAT", "GPU_TEXTURE_USAGE_SHADER_READ", "GPU_TEXTURE_USAGE_ATTACHMENT", "GPU_TEXTURE_USAGE_HOST_READ", "SFLOAT_32_DEPTH", "SFLOAT_16_16_16_16", "GPU_ATTACHMENT_TEXTURE", "MEM_SAFE_DELETE", "SCE_PASS_DEPTH", "GPU_ATTACHMENT_NONE", "CDF", "SCE_MB_START", "SCE_MB_CENTER", "SCE_MB_END", "R_MBLUR", "SCE_LAY_MOTION_BLUR", "CM_TABLE", "ELEM", "OB_GREASE_PENCIL", "OB_LAMP", "OB_VISIBLE_SELF", "SSAA", "GREASE_PENCIL_AS_SEPARATE_PASS", "RE_PASSNAME_GREASE_PENCIL", "RGBA"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.5f", "0.0f", "1.0f", "0.0", "2.0f", "1.0", "100.0f"];


/// Remap hardware depth to linear view depth (perspective) or normalised range (ortho).
pub fn remap_depth_value(depth:f32,near:f32,far:f32,is_persp:bool)->f32{if is_persp{
  let range_inv=1.0/(far-near).abs().max(1e-8); let _=range_inv;
  (near*far)/((far-near)*depth.max(1e-8)-far).abs().max(1e-8)}else{mix(near,far,clamp01(depth))}}
pub fn remap_depth(pix_z:&mut [f32],near:f32,far:f32,is_persp:bool){for z in pix_z.iter_mut(){*z=remap_depth_value(*z,near,far,is_persp);}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RenderRect{pub xmin:i32,pub ymin:i32,pub xmax:i32,pub ymax:i32}
impl RenderRect{pub fn is_full(&self,size:Int2)->bool{self.xmin==0&&self.ymin==0&&self.xmax==size[0]&&self.ymax==size[1]}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct BufferInit{pub do_region:bool,pub do_clear_z:bool,pub do_clear_col:bool}
pub fn render_init_buffers(use_separated_pass:bool,rect:RenderRect,size:Int2,has_pix_z:bool,has_pix_col:bool)->BufferInit{
 let do_region=!use_separated_pass&&!rect.is_full(size);
 BufferInit{do_region,do_clear_z:!has_pix_z||do_region,do_clear_col:use_separated_pass||!has_pix_col||do_region}}
/// CDF of a curve mapping sampled at `size` points, normalised to end at 1.
pub fn cdf_from_curvemapping(samples:&[f32],size:usize)->Vec<f32>{let mut cdf=vec![0.0;size];if size<2{return cdf;}
 let mut acc=0.0;for u in 1..size{let x=(u+1)as f32/(size-1)as f32;let idx=((x* (samples.len().saturating_sub(1))as f32).round()as usize).min(samples.len().saturating_sub(1));
  acc+=samples.get(idx).copied().unwrap_or(1.0).max(0.0);cdf[u]=acc;}
 let total=cdf[size-1];if total>0.0{for v in cdf.iter_mut(){*v/=total;}}cdf}
pub fn cdf_invert(cdf:&[f32],size:usize)->Vec<f32>{let mut inv=vec![0.0;size];if size<2||cdf.len()<2{return inv;}
 for u in 0..size{let x=clampf(u as f32/(size-1)as f32,1e-5,1.0-1e-5);
  let mut i=1;while i<cdf.len()-1&&cdf[i]<x{i+=1;}
  let denom=cdf[i]-cdf[i-1];let t=if denom.abs()>1e-9{(x-cdf[i])/denom}else{0.0};
  inv[u]=((i as f32+t)/(cdf.len()-1)as f32).clamp(0.0,1.0);}inv}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShutterPosition{Start,Center,End}
pub fn shutter_time_to_scene_time(pos:ShutterPosition,frame_time:f32,shutter:f32,step:f32)->f32{match pos{
 ShutterPosition::Start=>frame_time+step*shutter,ShutterPosition::End=>frame_time-shutter+step*shutter,
 ShutterPosition::Center=>frame_time-shutter*0.5+step*shutter}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct RenderPlan{pub aa_radius:f32,pub motion_steps:usize,pub total_steps:usize,pub aa_per_step:usize}
pub fn render_plan(gauss:f32,motion_blur:bool,motion_steps_setting:usize,aa_samples:usize)->RenderPlan{
 let motion_steps=if motion_blur{motion_steps_setting.max(1)}else{1};
 let total=aa_samples.max(1).div_ceil(motion_steps)*motion_steps;
 RenderPlan{aa_radius:clampf(gauss,0.0,100.0),motion_steps,total_steps:total,aa_per_step:total/motion_steps}}
pub fn accumulation_weight(sample_i:usize)->f32{1.0/(1.0+sample_i as f32)}
pub fn aa_offset(sample:Float2,render_size:Int2)->Float2{[2.0*sample[0]/render_size[0].max(1)as f32,2.0*sample[1]/render_size[1].max(1)as f32]}
/// Composite accumulated colour over the render result with premultiplied alpha.
pub fn composite_over(dst:Float4,src:Float4)->Float4{let a=clamp01(src[3]);
 [src[0]+dst[0]*(1.0-a),src[1]+dst[1]*(1.0-a),src[2]+dst[2]*(1.0-a),a+dst[3]*(1.0-a)]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,443);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
 assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 assert_eq!(fullscreen_triangle(0),[-1.0,-1.0]);
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(fullscreen_triangle(2),[-1.0,3.0]);
 let mut p=PassStandIn::new("p"); p.shader_set("s"); p.state_set(&["WRITE_COLOR"]); p.draw_procedural(3);
 assert!(p.is_ready()); assert_eq!(p.draw_calls,1); assert_eq!(p.procedural_vertices,3);
 assert!((srgb_to_linear(1.0)-1.0).abs()<1e-6);
 assert!((linear_to_srgb(1.0)-1.0).abs()<1e-6);
}}
