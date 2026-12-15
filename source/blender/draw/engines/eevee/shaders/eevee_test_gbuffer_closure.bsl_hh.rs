//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_test_gbuffer_closure.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_test_gbuffer_closure.bsl.hh";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: GPU gbuffer pack/unpack test harness omitted; quantization/header CPU mirror written";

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

pub const INCLUDES: &[&str] = &["eevee_gbuffer_write.bsl.hh", "gpu_shader_test_lib.bsl.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["gbuffer_new", "quantize_round_to_nearest_10bit", "quantize_flush_to_zero_10bit", "eevee_test_gbuffer_closure_main"];
pub const STRING_LITERALS: &[&str] = &["eevee_gbuffer_write.bsl.hh", "gpu_shader_test_lib.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "TEST", "CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID", "EXPECT_EQ", "ADDITIONAL_DATA", "EXPECT_NEAR", "CLOSURE_BSDF_DIFFUSE_ID", "CLOSURE_BSSRDF_BURLEY_ID", "CLOSURE_BSDF_TRANSLUCENT_ID", "CLOSURE_BSDF_MICROFACET_GGX_REFLECTION_ID", "CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID", "NORMAL_DATA_1", "CLOSURE_DATA_2", "CLOSURE_DATA_3"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "0", "1", "2", "1.0f", "1023.0f", "0.5f", "0.0f", "0.2f", "0.1f", "0.3f", "1e-5f", "0u", "0.4f", "0.6f", "3", "0.25f", "0.75f", "1e-7f", "100.25f", "100.75f", "0.8f", "511.5f", "1022.75f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_test_gbuffer_closure.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: 
// entries: gbuffer_new, quantize_round_to_nearest_10bit, quantize_flush_to_zero_10bit, eevee_test_gbuffer_closure_main
// includes: eevee_gbuffer_write.bsl.hh, gpu_shader_test_lib.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_test_gbuffer_closure.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"gbuffer_new",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_test_gbuffer_closure.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub const QUANTIZATION_STEP:f32=1.0/1023.0;
pub fn quantize_round_to_nearest_10bit(data:Float3)->Float3{let q=|v:f32|(clamp01(v)/QUANTIZATION_STEP).round()*QUANTIZATION_STEP;[q(data[0]),q(data[1]),q(data[2])]}
pub fn quantize_flush_to_zero_10bit(data:Float3)->Float3{let q=|v:f32|if v.abs()<QUANTIZATION_STEP{0.0}else{(clamp01(v)/QUANTIZATION_STEP).floor()*QUANTIZATION_STEP};[q(data[0]),q(data[1]),q(data[2])]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GbufferInput{pub albedo:Float3,pub roughness:f32,pub metallic:f32,pub thickness:f32}
pub fn gbuffer_new()->GbufferInput{GbufferInput{albedo:[0.8,0.8,0.8],roughness:0.5,metallic:0.0,thickness:0.0}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct GbufferHeader{pub closure_type:u32,pub has_thickness:bool}
impl GbufferHeader{pub fn pack(&self)->u32{(self.closure_type&0xff)|if self.has_thickness{1<<8}else{0}}
 pub fn from_data(data:u32)->Self{Self{closure_type:data&0xff,has_thickness:data&(1<<8)!=0}}}
pub fn gbuffer_roundtrip_error(data:Float3)->f32{let q=quantize_round_to_nearest_10bit(data);(q[0]-data[0]).abs().max((q[1]-data[1]).abs()).max((q[2]-data[2]).abs())}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,350);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert!(gbuffer_roundtrip_error([0.5,0.25,0.75])<=QUANTIZATION_STEP);assert_eq!(quantize_flush_to_zero_10bit([0.0001,0.0,0.0])[0],0.0);assert_eq!(GbufferHeader::from_data(GbufferHeader{closure_type:3,has_thickness:true}.pack()).closure_type,3);
}}
