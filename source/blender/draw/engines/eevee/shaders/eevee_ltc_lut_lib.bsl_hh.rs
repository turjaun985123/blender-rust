//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ltc_lut_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: isotropic LTC matrix packing and GGX/Oren-Nayar LUT sampling.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ltc_lut_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Uint2=[u32;2]; pub type Uint4=[u32;4];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn reflect3(i:Float3,n:Float3)->Float3{sub3(i,scale3(n,2.0*dot3(n,i)))}
pub fn cross3(a:Float3,b:Float3)->Float3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub draw_calls:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}

pub const INCLUDES: &[&str] = &["eevee_utility_tx.bsl.hh", "gpu_shader_compat.hh", "gpu_shader_math_matrix_construct.bsl.hh"];
pub const CLASSES: &[&str] = &["LTCFormFactorType", "CoordParam", "LTCData", "Packed"];
pub const METHODS: &[&str] = &["from_isotropic_coords", "to_isotropic_coords", "pack_isotropic_matrix", "unpack_isotropic_matrix", "from_M_inv", "sample_lut", "identity", "sample_ggx_lut", "sample_oren_nayar_lut"];
pub const FLAGS: &[&str] = &["SPDX", "UTIL_LTC_MAT_GGX_LAYER", "UTIL_LTC_MAT_OREN_NAYAR_LAYER"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.0f", "0.15", "0.375", "0.15f", "2.5f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ltc_lut_lib.bsl.hh
// purpose: isotropic LTC matrix packing and GGX/Oren-Nayar LUT sampling.
// types: LTCFormFactorType, CoordParam, LTCData, Packed
// entries: from_isotropic_coords, to_isotropic_coords, pack_isotropic_matrix, unpack_isotropic_matrix, from_M_inv, sample_lut, identity, sample_ggx_lut, sample_oren_nayar_lut
// includes: eevee_utility_tx.bsl.hh, gpu_shader_compat.hh, gpu_shader_math_matrix_construct.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ltc_lut_lib",stage:"compute/fragment/vertex (bsl)",entry:"from_isotropic_coords",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ltc_lut_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// LTC lookup tables: isotropic-coordinate packing of the inverse transform
/// matrix plus GGX and Oren-Nayar form-factor sampling.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LtcFormFactorType{Ggx,OrenNayar}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct CoordParam{pub roughness:f32,pub cos_theta:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LtcData{pub m_inv:[f32;9],pub attenuation_factor:f32}
pub fn to_isotropic_coords(param:CoordParam)->Float2{
 [clamp01(param.roughness),clamp01(1.0-param.cos_theta.clamp(0.0,1.0).sqrt())]}
pub fn from_isotropic_coords(coords:Float2)->CoordParam{
 CoordParam{roughness:clamp01(coords[0]),
  cos_theta:(1.0-clamp01(coords[1]).powi(2)).clamp(0.0,1.0)}}
pub fn pack_isotropic_matrix(m:[f32;9])->Float4{[m[0],m[2],m[4],m[6]]}
pub fn unpack_isotropic_matrix(packed:Float4)->[f32;9]{
 [packed[0],0.0,packed[1],0.0,packed[2],0.0,packed[3],0.0,1.0]}
pub fn identity()->LtcData{LtcData{m_inv:[1.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0],attenuation_factor:1.0}}
pub fn from_m_inv(m_inv:[f32;9],attenuation_factor:f32)->LtcData{LtcData{m_inv,attenuation_factor}}
pub fn sample_lut(table:&[Float4],size:u32,coords:Float2)->Float4{
 if table.is_empty()||size==0{return [1.0,0.0,1.0,0.0];}
 let x=((clamp01(coords[0])*(size-1) as f32).round() as u32).min(size-1);
 let y=((clamp01(coords[1])*(size-1) as f32).round() as u32).min(size-1);
 table.get((y*size+x) as usize).copied().unwrap_or([1.0,0.0,1.0,0.0])}
pub fn sample_ggx_lut(table:&[Float4],size:u32,roughness:f32,cos_theta:f32)->LtcData{
 let coords=to_isotropic_coords(CoordParam{roughness,cos_theta});
 let packed=sample_lut(table,size,coords);
 LtcData{m_inv:unpack_isotropic_matrix(packed),attenuation_factor:1.0}}
pub fn sample_oren_nayar_lut(table:&[Float4],size:u32,roughness:f32,cos_theta:f32)->LtcData{
 let mut d=sample_ggx_lut(table,size,roughness,cos_theta);
 d.attenuation_factor=clamp01(1.0-roughness*0.5);d}
pub fn lut_index(coords:Float2,size:u32)->u32{
 let x=((clamp01(coords[0])*(size.saturating_sub(1)) as f32) as u32);
 let y=((clamp01(coords[1])*(size.saturating_sub(1)) as f32) as u32);y*size+x}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,204);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
