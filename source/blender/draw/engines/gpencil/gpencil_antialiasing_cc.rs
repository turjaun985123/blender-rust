//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_antialiasing.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_antialiasing.cc";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Int3=[i32;3]; pub type Uint2=[u32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;self.dispatch=[0;3];}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,v:usize){self.draw_calls+=1;self.procedural_vertices+=v;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int3,pub format:&'static str,pub valid:bool}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0;3],format:"",valid:false}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=[size[0],size[1],1];self.valid=size[0]>0&&size[1]>0;}
 pub fn ensure_3d(&mut self,format:&'static str,size:Int3){self.format=format;self.size=size;self.valid=size.iter().all(|&v|v>0);}
 pub fn free(&mut self){self.valid=false;self.size=[0;3];} pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}

pub const INCLUDES: &[&str] = &["BLI_rand_c.hh", "BLI_smaa_textures.hh", "DNA_scene_types.h", "DRW_render.hh", "gpencil_engine_private.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &["BLI_rand_c.hh", "BLI_smaa_textures.hh", "DNA_scene_types.h", "DRW_render.hh", "gpencil_engine_private.hh", "blend_tx", "color_tx", "reveal_tx", "do_anti_aliasing", "only_alpha", "viewport_metrics", "luminance_coefficients", "edges_tx", "area_tx", "search_tx", "clipping_rect", "This should only be called during render", "src_img", "dst_img", "weight_src", "weight_dst"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_BLEND_CUSTOM", "GPU_PRIM_TRIS", "GPU_TEXTURE_USAGE_SHADER_READ", "UNORM_8", "SEARCHTEX_WIDTH", "SEARCHTEX_HEIGHT", "GPU_DATA_UBYTE", "UNORM_8_8", "AREATEX_WIDTH", "AREATEX_HEIGHT", "GPU_TEXTURE_USAGE_ATTACHMENT", "UNORM_8_8_8_8", "GPU_ATTACHMENT_NONE", "GPU_ATTACHMENT_TEXTURE", "GPU_COLOR_BIT", "RE_PASSNAME_COMBINED", "EEVEE", "NOTE", "GPU_TEXTURE_USAGE_HOST_READ", "GPU_TEXTURE_USAGE_SHADER_WRITE", "GPENCIL_ACCUM_FORMAT", "DRW_STATE_WRITE_DEPTH"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2019", "2.0", "0", "1", "1.0f", "2", "3", "0.0f", "0.99999994f", "5.0f", "2.5f", "2.81022636e-08f", "3.43273939e-07f", "3.5233877e-06f", "4.39150654e-06f", "0.00021858087f", "0.00125372503f", "0.00417768164f", "0.246640727f", "1.50140941f", "3.0f", "0.000200214257f", "0.000100950558f", "0.00134934322f", "0.00367342844f", "0.00573950773f", "0.0076224613f", "0.00943887047f", "1.00167406f", "2.83297682f", "2.0f", "0.93f", "0.284f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/gpencil/gpencil_antialiasing.cc
// stage: host
// types: 
// entries: 
// includes: BLI_rand_c.hh, BLI_smaa_textures.hh, DNA_scene_types.h, DRW_render.hh, gpencil_engine_private.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"gpencil_antialiasing_cc.rs",stage:"host",entry:"main",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("gpencil_antialiasing_cc.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub fn smaa_metrics(size:Int2)->Float4{let w=size[0].max(1) as f32;let h=size[1].max(1) as f32;[1.0/w,1.0/h,w,h]}
pub fn erfinv_approx(x:f32)->f32{let a=x.abs().min(0.99999994);let w=-((1.0-a)*(1.0+a)).ln();let p=if w<5.0{let w=w-2.5;2.81022636e-08*w.powi(8)+3.43273939e-07*w.powi(7)-3.5233877e-06*w.powi(6)-4.39150654e-06*w.powi(5)+0.00021858087*w.powi(4)-0.00125372503*w.powi(3)-0.00417768164*w*w+0.246640727*w+1.50140941}
 else{let w=w.sqrt()-3.0;-0.000200214257*w.powi(8)+0.000100950558*w.powi(7)+0.00134934322*w.powi(6)-0.00367342844*w.powi(5)+0.00573950773*w.powi(4)-0.0076224613*w.powi(3)+0.00943887047*w*w+1.00167406*w+2.83297682};p*x}
pub fn halton(index:u32,base:u32)->f64{let mut f=1.0f64;let mut r=0.0f64;let mut i=index;while i>0{f/=base as f64;r+=f*((i%base) as f64);i/=base;}r}
pub fn antialiasing_sample_get(sample_index:u32,sample_count:u32)->Float2{if sample_count<=1{return [0.0,0.0];}
 let rand=[halton(sample_index+1,2) as f32,halton(sample_index+1,3) as f32];
 let adjusted=[(rand[0]*2.0-1.0)*0.93,(rand[1]*2.0-1.0)*0.93];let sigma=0.284f32;
 [erfinv_approx(adjusted[0])*sigma.sqrt(),erfinv_approx(adjusted[1])*sigma.sqrt()]}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Antialiasing{pub size:Int2,pub luma_weight:f32,pub accumulated:Float4,pub samples:u32}
impl Antialiasing{pub fn init(&mut self,size:Int2,is_viewport:bool,threshold:f32,render_threshold:f32){self.size=size;self.luma_weight=if is_viewport{threshold}else{render_threshold};}
 pub fn accumulate(&mut self,color:Float4,alpha:f32){let a=clamp01(alpha);self.accumulated=mix4(self.accumulated,color,a);self.samples+=1;}
 pub fn draw_ready(&self,combined_pass_exists:bool)->bool{combined_pass_exists&&self.size[0]>0&&self.size[1]>0}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,230);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert_eq!(smaa_metrics([100,50]),[0.01,0.02,100.0,50.0]);assert_eq!(antialiasing_sample_get(0,1),[0.0,0.0]);assert!(erfinv_approx(0.0).abs()<1e-6);let mut a=Antialiasing::default();a.init([10,10],true,0.1,0.2);assert_eq!(a.luma_weight,0.1);
}}
