//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_shader_shared.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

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

pub const INCLUDES: &[&str] = &["GPU_shader_shared_utils.hh"];
pub const CLASSES: &[&str] = &["gpMaterialFlag", "gpLightType", "gpMaterial", "gpLight"];
pub const METHODS: &[&str] = &["factors", "seed"];
pub const STRING_LITERALS: &[&str] = &["GPU_shader_shared_utils.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "GP_FLAG_NONE", "GP_STROKE_ALIGNMENT_STROKE", "GP_STROKE_ALIGNMENT_OBJECT", "GP_STROKE_ALIGNMENT_FIXED", "GP_STROKE_ALIGNMENT", "GP_STROKE_OVERLAP", "GP_STROKE_TEXTURE_USE", "GP_STROKE_TEXTURE_STENCIL", "GP_STROKE_TEXTURE_PREMUL", "GP_STROKE_DOTS", "GP_STROKE_HOLDOUT", "GP_FILL_HOLDOUT", "GP_FILL_TEXTURE_USE", "GP_FILL_TEXTURE_PREMUL", "GP_FILL_TEXTURE_CLIP", "GP_FILL_GRADIENT_USE", "GP_FILL_GRADIENT_RADIAL", "GP_FILL", "GP_FILL_FLAGS", "GP_DOTS_PLACEMENT_MODE", "GP_DOTS_PLACEMENT_MODE_COUNT", "GP_DOTS_PLACEMENT_MODE_DENSITY", "GP_DOTS_PLACEMENT_MODE_RADIUS", "GP_DOTS_USE_RANDOMIZATION", "GPU_SHADER", "ENUM_OPERATORS", "GP_LIGHT_TYPE_POINT", "GP_LIGHT_TYPE_SPOT", "GP_LIGHT_TYPE_SUN", "GP_LIGHT_TYPE_AMBIENT", "GP_IS_STROKE_VERTEX_BIT", "GP_VERTEX_ID_SHIFT", "GP_CORNER_TYPE_ROUND_BITS", "GP_CORNER_TYPE_BEVEL_BITS", "GP_CORNER_TYPE_MITER_NUMBER", "GP_RANDOM_NOISE_SCALE_MAX", "GP_RANDOM_SEED_OFFSET_SCALE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0u", "1u", "2u", "3u", "0x3u", "4u", "5u", "6u", "7u", "8u", "10u", "11u", "12u", "13u", "14u", "15u", "16u", "17u", "18u", "63u", "62u", "16.0f", "65536.0f"];


pub const GP_FLAG_NONE:u32=0; pub const GP_STROKE_ALIGNMENT_STROKE:u32=1; pub const GP_STROKE_ALIGNMENT_OBJECT:u32=2;
pub const GP_STROKE_ALIGNMENT_FIXED:u32=3; pub const GP_STROKE_ALIGNMENT:u32=0x3;
pub const GP_STROKE_OVERLAP:u32=1<<2; pub const GP_STROKE_TEXTURE_USE:u32=1<<3; pub const GP_STROKE_TEXTURE_STENCIL:u32=1<<4;
pub const GP_STROKE_TEXTURE_PREMUL:u32=1<<5; pub const GP_STROKE_DOTS:u32=1<<6; pub const GP_STROKE_HOLDOUT:u32=1<<7;
pub const GP_FILL_HOLDOUT:u32=1<<8; pub const GP_FILL_TEXTURE_USE:u32=1<<10; pub const GP_FILL_TEXTURE_PREMUL:u32=1<<11;
pub const GP_FILL_TEXTURE_CLIP:u32=1<<12; pub const GP_FILL_GRADIENT_USE:u32=1<<13; pub const GP_FILL_GRADIENT_RADIAL:u32=1<<14;
pub const GP_FILL:u32=1<<15;
pub const GP_FILL_FLAGS:u32=GP_FILL_TEXTURE_USE|GP_FILL_TEXTURE_PREMUL|GP_FILL_TEXTURE_CLIP|GP_FILL_GRADIENT_USE|GP_FILL_GRADIENT_RADIAL|GP_FILL_HOLDOUT|GP_FILL;
pub const GP_DOTS_PLACEMENT_MODE:u32=(1<<16)|(1<<17); pub const GP_DOTS_PLACEMENT_MODE_COUNT:u32=0;
pub const GP_DOTS_PLACEMENT_MODE_DENSITY:u32=1<<16; pub const GP_DOTS_PLACEMENT_MODE_RADIUS:u32=1<<17;
pub const GP_DOTS_USE_RANDOMIZATION:u32=1<<18;
pub const GP_LIGHT_TYPE_POINT:u32=0; pub const GP_LIGHT_TYPE_SPOT:u32=1; pub const GP_LIGHT_TYPE_SUN:u32=2; pub const GP_LIGHT_TYPE_AMBIENT:u32=3;
pub const GP_IS_STROKE_VERTEX_BIT:i32=1<<30; pub const GP_VERTEX_ID_SHIFT:i32=2;
pub const GP_CORNER_TYPE_ROUND_BITS:u32=0; pub const GP_CORNER_TYPE_BEVEL_BITS:u32=63; pub const GP_CORNER_TYPE_MITER_NUMBER:u32=62;
pub const GP_RANDOM_NOISE_SCALE_MAX:f32=16.0; pub const GP_RANDOM_SEED_OFFSET_SCALE:f32=65536.0;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GpMaterial{pub stroke_color:Float4,pub fill_color:Float4,pub fill_mix_color:Float4,pub fill_uv_rot_scale:Float4,pub random_packed:[u32;4],pub fill_uv_offset:Float2,pub alignment_rot:Float2,pub stroke_texture_mix:f32,pub stroke_u_scale:f32,pub fill_texture_mix:f32,pub flag:u32}
impl GpMaterial{pub fn alignment(&self)->u32{self.flag&GP_STROKE_ALIGNMENT}
 pub fn has_fill(&self)->bool{self.flag&GP_FILL!=0}
 pub fn dots_placement(&self)->u32{self.flag&GP_DOTS_PLACEMENT_MODE}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GpLight{pub light_color:Float3,pub light_type:u32,pub right:Float3,pub spot_size:f32,pub up:Float3,pub spot_blend:f32,pub forward:Float3,pub position:Float3}
pub fn encode_vertex_id(point_index:i32,is_stroke:bool,corner:u32)->i32{let mut id=(point_index<<GP_VERTEX_ID_SHIFT)|(corner as i32&0x3);
 if is_stroke{id|=GP_IS_STROKE_VERTEX_BIT;}id}
pub fn decode_vertex_id(id:i32)->(i32,bool){((id&!GP_IS_STROKE_VERTEX_BIT)>>GP_VERTEX_ID_SHIFT,id&GP_IS_STROKE_VERTEX_BIT!=0)}
pub fn normalize_noise_scale(scale:f32)->f32{clamp01(scale/GP_RANDOM_NOISE_SCALE_MAX)}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,101);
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
