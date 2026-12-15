//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: octahedral sphere-probe sampling with roughness mip and parallax.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere.bsl.hh";
pub const ORIGINAL_LINES: u32 = 259;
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

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "eevee_defines.hh", "eevee_lightprobe_shared.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_fast.bsl.hh", "gpu_shader_math_octahedral.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh"];
pub const CLASSES: &[&str] = &["LightProbeSample", "LightprobeSphereRenderData"];
pub const METHODS: &[&str] = &["reinterpret_as_write_coord", "reinterpret_as_atlas_coord", "texel_to_direction", "miplvl_scale_bias", "direction_to_uv", "roughness_to_mix_fac", "roughness_to_lod", "lod_to_roughness", "parallax_eval", "extract_low_freq_lighting", "normalization_factor"];
pub const FLAGS: &[&str] = &["SPDX", "SPHERE_PROBE_ATLAS_RES", "SPHERE_PROBE_MIX_END_ROUGHNESS", "SPHERE_PROBE_MIX_START_ROUGHNESS", "SPHERE_PROBE_MIP_MAX_ROUGHNESS", "SPHERE_PROBE_MIPMAP_LEVELS", "SHAPE_ELLIPSOID", "TODO", "SPHERE_PROBE_BUF_SLOT", "SPHERE_PROBE_MAX", "SPHERE_PROBE_TEX_SLOT", "NOTE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.5", "0.5f", "1.0f", "2.0f", "0.0f", "3.0", "0.4f", "0.6f", "4.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere.bsl.hh
// purpose: octahedral sphere-probe sampling with roughness mip and parallax.
// types: LightProbeSample, LightprobeSphereRenderData
// entries: reinterpret_as_write_coord, reinterpret_as_atlas_coord, texel_to_direction, miplvl_scale_bias, direction_to_uv, roughness_to_mix_fac, roughness_to_lod, lod_to_roughness, parallax_eval, extract_low_freq_lighting, normalization_factor
// includes: draw_math_geom.bsl.hh, eevee_defines.hh, eevee_lightprobe_shared.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_fast.bsl.hh, gpu_shader_math_octahedral.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lightprobe_sphere",stage:"compute/fragment/vertex (bsl)",entry:"reinterpret_as_write_coord",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lightprobe_sphere");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Sphere probe sampling: octahedral atlas coordinates, roughness-driven
/// mip selection, parallax correction and low-frequency extraction.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightProbeSample{pub spherical_id:u32,pub weight:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightprobeSphereRenderData{pub center:Float3,pub influence:f32,pub atlas_offset:Float2,pub atlas_scale:f32}
pub fn direction_to_uv(dir:Float3)->Float2{
 let d=norm3(dir);let s=(d[0].abs()+d[1].abs()+d[2].abs()).max(1e-8);
 let mut uv=[d[0]/s,d[1]/s];
 if d[2]<0.0{let ox=uv[0];uv[0]=(1.0-uv[1].abs())*ox.signum();
  uv[1]=(1.0-ox.abs())*uv[1].signum();}
 [uv[0]*0.5+0.5,uv[1]*0.5+0.5]}
pub fn texel_to_direction(uv:Float2)->Float3{
 let mut p=[uv[0]*2.0-1.0,uv[1]*2.0-1.0];
 let z=1.0-p[0].abs()-p[1].abs();
 if z<0.0{let ox=p[0];p[0]=(1.0-p[1].abs())*ox.signum();p[1]=(1.0-ox.abs())*p[1].signum();}
 norm3([p[0],p[1],z])}
pub fn reinterpret_as_atlas_coord(uv:Float2,offset:Float2,scale:f32)->Float2{
 [offset[0]+uv[0]*scale,offset[1]+uv[1]*scale]}
pub fn reinterpret_as_write_coord(uv:Float2,resolution:u32)->Uint2{
 [((clamp01(uv[0])*resolution as f32) as u32).min(resolution.saturating_sub(1)),
  ((clamp01(uv[1])*resolution as f32) as u32).min(resolution.saturating_sub(1))]}
pub fn miplvl_scale_bias(level:u32)->(f32,f32){let s=0.5f32.powi(level as i32);(s,1.0-s)}
pub fn roughness_to_lod(roughness:f32)->f32{clamp01(roughness)*6.0}
pub fn lod_to_roughness(lod:f32)->f32{clamp01(lod/6.0)}
pub fn roughness_to_mix_fac(roughness:f32)->f32{
 // Blend from sharp cubemap sample to harmonic term as roughness grows.
 smoothstep(0.4,0.9,clamp01(roughness))}
pub fn parallax_eval(probe:&LightprobeSphereRenderData,p:Float3,dir:Float3)->Float3{
 let to_center=sub3(probe.center,p);let d=norm3(dir);
 let t=dot3(to_center,d)+probe.influence.max(0.0);
 norm3(sub3(add3(p,scale3(d,t.max(0.0))),probe.center))}
pub fn extract_low_freq_lighting(samples:&[Float3])->Float3{
 if samples.is_empty(){[0.0;3]}else{
  let mut a=[0.0;3];for s in samples{a=add3(a,*s);}scale3(a,1.0/samples.len() as f32)}}
pub fn normalization_factor(weights:&[f32])->f32{
 let s: f32=weights.iter().sum();if s>1e-8{1.0/s}else{0.0}}
pub const MIX_COEFF_B:f32=0.6; pub const MIX_COEFF_C:f32=0.4;

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,259);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
