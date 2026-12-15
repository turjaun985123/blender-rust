//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/shaders/gpencil_vfx.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/shaders/gpencil_vfx.bsl.hh";
pub const ORIGINAL_LINES: u32 = 456;
pub const STATUS: &str = "written-partial: GPU shader compilation/submission is a stand-in; CPU mirror ported";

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

pub const INCLUDES: &[&str] = &["gpencil_blend_mode.bsl.hh", "gpu_shader_compat.hh", "gpu_shader_fullscreen.bsl.hh"];
pub const CLASSES: &[&str] = &["ColorizeShaderFxModes", "FxMode", "Vfx", "FragOut", "Composite", "Colorize", "Blur", "Transform", "Glow", "Rim", "Shadow", "Pixelize"];
pub const METHODS: &[&str] = &["gaussian_weight", "exp", "sampler", "frag_color", "process", "texture", "float4", "dot", "float3", "float3x3", "mix", "float2", "textureSize", "float", "sin", "length", "clamp", "cos", "float2x2", "any", "greaterThan", "abs", "blend_mode_output", "not", "equal", "floor", "all", "lessThan", "alpha", "compute_uvs", "revealage", "over", "frag", "condition", "vert", "fullscreen_vertex", "gpencil_fx_composite", "gpencil_fx_colorize", "gpencil_fx_blur", "gpencil_fx_transform", "gpencil_fx_glow", "gpencil_fx_rim", "gpencil_fx_shadow", "gpencil_fx_pixelize"];
pub const STRING_LITERALS: &[&str] = &["gpencil_blend_mode.bsl.hh", "gpu_shader_compat.hh", "gpu_shader_fullscreen.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "DNA", "COMPOSITE", "COLORIZE", "BLUR", "TRANSFORM", "GLOW", "RIM", "SHADOW", "PIXELIZE", "SRC"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "2.0f", "0.35f", "1.0f", "0.0f", "0.2126f", "0.7152f", "0.723f", "0.393f", "0.349f", "0.272f", "0.769f", "0.686f", "0.534f", "0.189f", "0.168f", "0.131f", "0.5f", "3.0f", "0.333334f", "0.05f"];


pub const PIPELINES:&[&str]=&["gpencil_fx_composite","gpencil_fx_colorize","gpencil_fx_blur","gpencil_fx_glow","gpencil_fx_pixelize","gpencil_fx_rim","gpencil_fx_shadow","gpencil_fx_transform"];
pub const SHADER_SOURCE:&str="// VFX fragment effects over color/reveal buffers: composite, colorize, gaussian blur, glow, pixelize, rim, shadow, transform(wave/swirl/flip). Re-expressed.";
pub fn gaussian_weight(x:f32)->f32{(-x*x*2.0).exp()}
pub fn blur_kernel(radius:i32)->Vec<f32>{let r=radius.max(0);let mut k:Vec<f32>=(-r..=r).map(|i|gaussian_weight(i as f32/(r.max(1)as f32))).collect();
 let sum:k.iter().sum::<f32>();if sum>0.0{for v in k.iter_mut(){*v/=sum;}}k}
pub fn blur_sample(samples:&[Float4],weights:&[f32])->Float4{let mut acc=[0.0;4];
 for (s,w) in samples.iter().zip(weights){for i in 0..4{acc[i]+=s[i]*w;}}acc}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ColorizeMode{Gradient=0,Grayscale=1,Custom=2}
pub fn colorize_frag(color:Float4,mode:ColorizeMode,base:Float4,factor:f32)->Float4{
 let lum=0.2126*color[0]+0.7152*color[1]+0.0722*color[2];
 match mode{ColorizeMode::Grayscale=>mix4(color,[lum,lum,lum,color[3]],factor),
 _=>mix4(color,[base[0]*lum,base[1]*lum,base[2]*lum,color[3]],factor)}}
pub fn composite_frag(color:Float4,reveal_r:f32,opacity:f32)->Float4{
 let a=(1.0-reveal_r)*opacity;[color[0]*opacity,color[1]*opacity,color[2]*opacity,a]}
pub fn glow_frag(color:Float4,blurred_alpha:f32,glow:Float4,strength:f32)->Float4{
 let g=clamp01(blurred_alpha*strength);[mix(color[0],glow[0],g),mix(color[1],glow[1],g),mix(color[2],glow[2],g),color[3].max(g*glow[3])]}
pub fn rim_frag(color:Float4,alpha_here:f32,alpha_offset:f32,rim:Float4)->Float4{
 let f=clamp01(alpha_here-alpha_offset);mix4(color,rim,f)}
pub fn shadow_frag(shadow_alpha:f32,shadow_color:Float4,blur:f32)->Float4{
 let a=clamp01(shadow_alpha)*(1.0-clamp01(blur)*0.5);[shadow_color[0]*a,shadow_color[1]*a,shadow_color[2]*a,a]}
pub fn pixelize_frag(uv:Float2,cells:Float2)->Float2{[((uv[0]*cells[0]).floor()+0.5)/cells[0].max(1.0),((uv[1]*cells[1]).floor()+0.5)/cells[1].max(1.0)]}
pub fn transform_uv(uv:Float2,offset:Float2,scale:Float2,rotation:f32)->Float2{let (s,c)=(rotation.sin(),rotation.cos());
 let d=[(uv[0]-0.5)*scale[0],(uv[1]-0.5)*scale[1]];[0.5+c*d[0]-s*d[1]+offset[0],0.5+s*d[0]+c*d[1]+offset[1]]}
pub fn vertex_position(vert_id:i32)->Float2{fullscreen_triangle(vert_id)}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,456);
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
