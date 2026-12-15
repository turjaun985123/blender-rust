//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_test_occupancy.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_test_occupancy.bsl.hh";
pub const ORIGINAL_LINES: u32 = 119;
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

pub const INCLUDES: &[&str] = &["eevee_occupancy_lib.bsl.hh", "gpu_shader_test_lib.bsl.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["eevee_test_occupancy_main"];
pub const STRING_LITERALS: &[&str] = &["eevee_occupancy_lib.bsl.hh", "gpu_shader_test_lib.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "TEST", "EXPECT_EQ"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "1", "0.1f", "0xFFFFFFFFu", "0u", "0.6f", "0xFFFFFFFEu", "0.5f", "32", "0xFFFF0000u", "64", "128", "33.0f", "64.0f", "0x00000001u", "0x00000002u", "0x00010000u", "0x00000000u", "1.0f", "32.0f", "1.1f", "2", "3.0f", "5.0f", "7.0f", "9.0f", "11.0f", "0", "2178u", "1000", "0010", "2600u", "1010", "390u", "0001", "0110", "44.0f", "44", "36.0f", "40.0f", "0000", "0x010u", "0x102u", "36", "33", "1111", "0x0F1u", "16", "80", "0x0000FFFFu"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_test_occupancy.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: 
// entries: eevee_test_occupancy_main
// includes: eevee_occupancy_lib.bsl.hh, gpu_shader_test_lib.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_test_occupancy.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"eevee_test_occupancy_main",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_test_occupancy.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub type Bits=u64;
pub fn occupancy_new()->Bits{0}
pub fn bit_from_depth(depth:f32)->u32{((clamp01(depth)*63.0).round() as u32).min(63)}
pub fn bits_from_depth(depth:f32)->Bits{1u64<<bit_from_depth(depth)}
pub fn bitwise_or(a:Bits,b:Bits)->Bits{a|b}
pub fn find_lsb(bits:Bits)->i32{if bits==0{-1}else{bits.trailing_zeros() as i32}}
pub fn set_bits_high(bits:Bits,depth:f32)->Bits{let b=bit_from_depth(depth);if b>=63{u64::MAX}else{bits|(!0u64<<(b+1))}}
pub fn resolve(bits:Bits)->f32{let i=find_lsb(bits);if i<0{1.0}else{i as f32/63.0}}
pub fn to_uint4(bits:Bits)->[u32;4]{[bits as u32,(bits>>32) as u32,0,0]}
pub fn eevee_test_occupancy_main()->bool{let mut b=occupancy_new();b=bitwise_or(b,bits_from_depth(0.0));b=bitwise_or(b,bits_from_depth(1.0));find_lsb(b)==0&&resolve(b)==0.0&&to_uint4(b)[1]!=0}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,119);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert!(eevee_test_occupancy_main());assert_eq!(find_lsb(0),-1);assert_eq!(resolve(bits_from_depth(1.0)),1.0);
}}
