//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_surf_deferred.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_surf_deferred.bsl.hh";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written-partial: nodetree closure evaluation and GBuffer framebuffer writes omitted; packing CPU mirror written";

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

pub const INCLUDES: &[&str] = &["eevee_cryptomatte.bsl.hh", "eevee_gbuffer_write.bsl.hh", "eevee_nodetree_frag_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_surf_common.bsl.hh", "eevee_thickness_lib.bsl.hh"];
pub const CLASSES: &[&str] = &["SurfaceDeferred", "DeferredFragOut"];
pub const METHODS: &[&str] = &["closure_to_rgba", "write_closure_data", "write_normal_data", "write_header_data", "surf_deferred"];
pub const STRING_LITERALS: &[&str] = &["eevee_cryptomatte.bsl.hh", "eevee_gbuffer_write.bsl.hh", "eevee_nodetree_frag_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_surf_common.bsl.hh", "eevee_thickness_lib.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "UTIL_BLUE_NOISE_LAYER", "SAMPLING_CLOSURE", "GBUF_CLOSURE_SLOT", "UNORM_10_10_10_2", "GBUF_NORMAL_SLOT", "UNORM_16_16", "GBUF_HEADER_SLOT", "UINT_32", "NOTE", "GBUF_CLOSURE_FB_LAYER_COUNT", "GBUF_NORMAL_FB_LAYER_COUNT", "GBUF_HEADER_FB_LAYER_COUNT", "DEFERRED_GBUFFER_ROG_ID", "OBJECT_HOLDOUT", "SAMPLING_GBUFFER_U", "CLOSURE_DATA_2", "CLOSURE_DATA_3", "NORMAL_DATA_1", "CLOSURE_DATA_4", "CLOSURE_DATA_5", "NORMAL_DATA_2", "ADDITIONAL_DATA", "OBJECT_ID"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2022", "2023", "2.0", "1.0f", "0.0f", "0", "1", "2", "3", "4", "0.0", "159161", "0u", "1u", "2u", "3u", "4u", "5", "5u"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_surf_deferred.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: SurfaceDeferred, DeferredFragOut
// entries: closure_to_rgba, write_closure_data, write_normal_data, write_header_data, surf_deferred
// includes: eevee_cryptomatte.bsl.hh, eevee_gbuffer_write.bsl.hh, eevee_nodetree_frag_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_surf_common.bsl.hh, eevee_thickness_lib.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_surf_deferred.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"closure_to_rgba",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_surf_deferred.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub fn closure_to_rgba(albedo:Float3,alpha:f32)->Float4{[albedo[0],albedo[1],albedo[2],clamp01(alpha)]}
pub fn pack_normal_octahedral(n:Float3)->Float2{let n=norm3(n);let d=n[0].abs()+n[1].abs()+n[2].abs();if d<1e-8{return [0.5,0.5];}let mut p=[n[0]/d,n[1]/d];if n[2]<0.0{let x=p[0];let y=p[1];p=[(1.0-y.abs())*x.signum(),(1.0-x.abs())*y.signum()];}[p[0]*0.5+0.5,p[1]*0.5+0.5]}
pub fn pack_header(closure_type:u32,layer:u32,use_object_id:bool)->u32{(closure_type&0xff)|((layer&0xff)<<8)|if use_object_id{1<<16}else{0}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct SurfaceDeferred{pub closure_data:Vec<(Int2,i32,Float4)>,pub normal_data:Vec<(Int2,i32,Float2)>,pub header_data:Vec<(Int2,i32,u32)>}
impl SurfaceDeferred{pub fn write_closure_data(&mut self,texel:Int2,layer:i32,data:Float4){self.closure_data.push((texel,layer,data));}
 pub fn write_normal_data(&mut self,texel:Int2,layer:i32,data:Float2){self.normal_data.push((texel,layer,data));}
 pub fn write_header_data(&mut self,texel:Int2,layer:i32,data:u32){self.header_data.push((texel,layer,data));}
 pub fn write_surface(&mut self,texel:Int2,albedo:Float3,normal:Float3,closure_type:u32){self.write_closure_data(texel,0,closure_to_rgba(albedo,1.0));self.write_normal_data(texel,0,pack_normal_octahedral(normal));self.write_header_data(texel,0,pack_header(closure_type,0,false));}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct DeferredFragOut{pub color:Float4}
pub fn use_object_id(use_sss:bool,use_light_linking:bool,use_terminator:bool)->bool{use_sss||use_light_linking||use_terminator}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,246);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
let mut s=SurfaceDeferred::default();s.write_surface([0,0],[1.0,0.0,0.0],[0.0,0.0,1.0],2);assert_eq!(s.normal_data[0].2,[0.5,0.5]);assert!(use_object_id(true,false,false));
}}
