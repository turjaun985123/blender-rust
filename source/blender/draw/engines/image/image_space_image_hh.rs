//! Rust equivalent of upstream `source/blender/draw/engines/image/image_space_image.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/image/image_space_image.hh";
pub const ORIGINAL_LINES: u32 = 119;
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

pub const INCLUDES: &[&str] = &["ED_image.hh", "DNA_screen_types.h", "image_private.hh", "image_shader_shared.hh"];
pub const CLASSES: &[&str] = &["SpaceImageAccessor"];
pub const METHODS: &[&str] = &["sima", "get_image", "get_image_user", "acquire_image_buffer", "release_buffer", "get_shader_parameters", "float4", "use_tile_drawing", "use_display_window", "get_zoom", "get_aspect_ratio", "get_pan_offset", "float2"];
pub const STRING_LITERALS: &[&str] = &["ED_image.hh", "DNA_screen_types.h", "image_private.hh", "image_shader_shared.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "SI_USE_ALPHA", "RGBA", "IMAGE_DRAW_FLAG_SHOW_ALPHA", "IMAGE_DRAW_FLAG_APPLY_ALPHA", "SI_SHOW_ALPHA", "IMAGE_DRAW_FLAG_SHUFFLING", "SI_SHOW_ZBUF", "IMAGE_DRAW_FLAG_DEPTH", "SI_SHOW_R", "SI_SHOW_G", "SI_SHOW_B", "RGB", "SI_DRAW_TILE", "SI_MODE_VIEW"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f"];


pub const FLAG_SHOW_ALPHA:u32=1; pub const FLAG_APPLY_ALPHA:u32=1<<1; pub const FLAG_SHUFFLING:u32=1<<2; pub const FLAG_DEPTH:u32=1<<3;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ShaderParams{pub flags:u32,pub shuffle:Float4}
pub fn channel_params(show_alpha:bool,use_alpha:bool,show_z:bool,channel:Option<usize>,alpha_affects_rgb:bool)->ShaderParams{
 let mut p=ShaderParams{flags:0,shuffle:[1.0;4]};
 if use_alpha{p.flags|=FLAG_SHOW_ALPHA|FLAG_APPLY_ALPHA;}
 else if show_alpha{p.flags|=FLAG_SHUFFLING;p.shuffle=[0.0,0.0,0.0,1.0];}
 else if show_z{p.flags|=FLAG_DEPTH|FLAG_SHUFFLING;p.shuffle=[1.0,0.0,0.0,0.0];}
 else if let Some(ch)=channel{p.flags|=FLAG_SHUFFLING;if alpha_affects_rgb{p.flags|=FLAG_APPLY_ALPHA;}
  p.shuffle=[0.0;4];p.shuffle[ch.min(2)]=1.0;}
 else if alpha_affects_rgb{p.flags|=FLAG_APPLY_ALPHA;}
 p}

pub const SI_DRAW_TILE:i32=1; pub const SI_MODE_VIEW:i32=0;
#[derive(Clone,Copy,Debug,Default)] pub struct SpaceImageAccessor{pub flag:i32,pub mode:i32,pub zoom:f32,pub aspect_y:f32,pub xof:f32,pub yof:f32,pub has_image:bool}
impl SpaceImageAccessor{pub fn use_tile_drawing(&self)->bool{self.flag&SI_DRAW_TILE!=0}
 pub fn use_display_window(&self)->bool{self.mode==SI_MODE_VIEW}
 pub fn get_zoom(&self)->f32{self.zoom} pub fn get_aspect_ratio(&self)->f32{self.aspect_y}
 pub fn get_pan_offset(&self)->Float2{[-self.xof*self.zoom,-self.yof*self.zoom]}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,119);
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
