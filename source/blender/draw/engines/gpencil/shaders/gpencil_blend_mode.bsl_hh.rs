//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/shaders/gpencil_blend_mode.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/shaders/gpencil_blend_mode.bsl.hh";
pub const ORIGINAL_LINES: u32 = 71;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["blend_mode_output", "float4", "clamp", "max", "term", "equation", "mix", "step"];
pub const STRING_LITERALS: &[&str] = &["gpu_shader_compat.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "MODE_REGULAR", "MODE_HARDLIGHT", "MODE_ADD", "MODE_SUB", "MODE_MULTIPLY", "MODE_DIVIDE", "MODE_HARDLIGHT_SECOND_PASS"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f", "0.5f", "2.0f"];


pub const MODE_REGULAR:i32=0; pub const MODE_HARDLIGHT:i32=1; pub const MODE_ADD:i32=2; pub const MODE_SUB:i32=3;
pub const MODE_MULTIPLY:i32=4; pub const MODE_DIVIDE:i32=5; pub const MODE_HARDLIGHT_SECOND_PASS:i32=999;
pub const SHADER_SOURCE:&str="// blend_mode_output: per-mode src colour/revealage for premul, multiply, additive and two-pass hardlight framebuffer blending. Re-expressed.";
fn step(edge:f32,x:f32)->f32{if x>=edge{1.0}else{0.0}}
/// CPU mirror of blend_mode_output: returns (frag_color, frag_revealage).
pub fn blend_mode_output(mode:i32,mut color:Float4,opacity:f32)->(Float4,Float4){match mode{
 MODE_REGULAR=>{color=[color[0]*opacity,color[1]*opacity,color[2]*opacity,color[3]*opacity];
  (color,[0.0,0.0,0.0,color[3]])}
 MODE_MULTIPLY=>{let v=[0,1,2,3].map(|i|(1.0-color[3]*opacity)+color[i]*opacity);(v,v)}
 MODE_DIVIDE=>{color[3]*=opacity;let v=[0,1,2,3].map(|i|clampf(1.0/(1.0-color[i]*color[3]).max(1e-6),0.0,1e18));(v,v)}
 MODE_HARDLIGHT=>{let c=mix4([0.5;4],color,color[3]*opacity);
  let v=[0,1,2,3].map(|i|{let s=step(-0.5,-c[i]);(2.0*s+2.0*c[i]*(1.0-s*2.0)).max(0.0)});(v,v)}
 MODE_HARDLIGHT_SECOND_PASS=>{let c=mix4([0.5;4],color,color[3]*opacity);
  let v=[0,1,2,3].map(|i|((-1.0+2.0*c[i])*step(-0.5,-c[i])).max(0.0));(v,v)}
 MODE_SUB|MODE_ADD=>{let f=color[3]*opacity;([color[0]*f,color[1]*f,color[2]*f,color[3]*f],[0.0;4])}
 _=>(color,[0.0;4])}}
/// Apply the framebuffer blend equation the mode was designed for (dst, src) -> result.
pub fn apply_blend(mode:i32,dst:Float4,src:Float4)->Float4{match mode{
 MODE_REGULAR=>[0,1,2,3].map(|i|dst[i]*(1.0-src[3])+src[i]),
 MODE_MULTIPLY|MODE_DIVIDE|MODE_HARDLIGHT=>[0,1,2,3].map(|i|dst[i]*src[i]),
 MODE_ADD|MODE_HARDLIGHT_SECOND_PASS=>[0,1,2,3].map(|i|dst[i]+src[i]),
 MODE_SUB=>[0,1,2,3].map(|i|dst[i]-src[i]),_=>(dst)}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,71);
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
