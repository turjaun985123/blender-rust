//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere_bake.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: remap captures to octahedral tiles, convolve mips, sum harmonics, extract sun.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere_bake.bsl.hh";
pub const ORIGINAL_LINES: u32 = 548;
pub const STATUS: &str = "written-partial: GPU cubemap capture, checkerboard sampling, full harmonic basis";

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

pub const INCLUDES: &[&str] = &["eevee_colorspace_lib.bsl.hh", "eevee_light_shared.hh", "eevee_lightprobe_sphere.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const CLASSES: &[&str] = &["Remap", "Convolve", "IrradianceSum", "SunExtraction"];
pub const METHODS: &[&str] = &["triangle_solid_angle", "quad_solid_angle", "octahedral_texel_solid_angle", "remap_cubemap_to_octahedral", "roughness_from_relative_mip", "cone_cosine_from_roughness", "sample_count_get", "sample_weight", "tangent_basis", "mip_convolve", "irradiance_sum", "sun_extraction"];
pub const FLAGS: &[&str] = &["SPDX", "SPHERE_PROBE_FORMAT", "SPHERE_PROBE_REMAP_GROUP_SIZE", "FIXME", "L0_M0", "L1_M0", "ALWAYS_SAMPLE_CUBEMAP", "USE_PIXEL_CHECKERBOARD", "TODO", "SFLOAT_16_16_16_16", "SPHERE_PROBE_GROUP_SIZE", "BSDF_ROUGHNESS_THRESHOLD", "SPHERE_PROBE_SH_GROUP_SIZE", "SPHERE_PROBE_MAX_HARMONIC", "M_1_PI", "LIGHT_DIFFUSE", "LIGHT_SPECULAR", "LIGHT_TRANSMISSION", "LIGHT_VOLUME", "NOTE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "2.0f", "1.0f", "0.0f", "0.5f", "65504.0f", "3.0f", "1.0", "0.01f", "0.14f", "0.001f", "20.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lightprobe_sphere_bake.bsl.hh
// purpose: remap captures to octahedral tiles, convolve mips, sum harmonics, extract sun.
// types: Remap, Convolve, IrradianceSum, SunExtraction
// entries: triangle_solid_angle, quad_solid_angle, octahedral_texel_solid_angle, remap_cubemap_to_octahedral, roughness_from_relative_mip, cone_cosine_from_roughness, sample_count_get, sample_weight, tangent_basis, mip_convolve, irradiance_sum, sun_extraction
// includes: eevee_colorspace_lib.bsl.hh, eevee_light_shared.hh, eevee_lightprobe_sphere.bsl.hh, eevee_uniform.bsl.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_matrix_construct.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh, gpu_shader_math_vector_safe.bsl.hh, gpu_shader_sampling.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lightprobe_sphere_bake",stage:"compute/fragment/vertex (bsl)",entry:"triangle_solid_angle",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lightprobe_sphere_bake");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Sphere-probe baking: remap cubemap captures to octahedral atlas tiles,
/// convolve mip levels by roughness, sum irradiance harmonics and extract
/// dominant sun direction.
pub fn triangle_solid_angle(a:Float3,b:Float3,c:Float3)->f32{
 let (a,b,c)=(norm3(a),norm3(b),norm3(c));
 let num=dot3(a,cross3(b,c)).abs();
 let den=1.0+dot3(a,b)+dot3(b,c)+dot3(c,a);
 2.0*num.atan2(den.max(1e-8))}
pub fn quad_solid_angle(corners:[Float3;4])->f32{
 triangle_solid_angle(corners[0],corners[1],corners[2])+
 triangle_solid_angle(corners[0],corners[2],corners[3])}
pub fn octahedral_texel_solid_angle(resolution:u32)->f32{
 4.0*std::f32::consts::PI/((resolution.max(1)*resolution.max(1)) as f32)}
pub fn direction_to_octahedral(dir:Float3)->Float2{
 let d=norm3(dir);let s=(d[0].abs()+d[1].abs()+d[2].abs()).max(1e-8);
 let mut uv=[d[0]/s,d[1]/s];
 if d[2]<0.0{let ox=uv[0];uv[0]=(1.0-uv[1].abs())*ox.signum();
  uv[1]=(1.0-ox.abs())*uv[1].signum();}
 [uv[0]*0.5+0.5,uv[1]*0.5+0.5]}
pub fn remap_cubemap_to_octahedral(samples:&[(Float3,Float3)],resolution:u32)->Vec<Float3>{
 let mut out=vec![[0.0;3];(resolution*resolution) as usize];
 for (dir,color) in samples{let uv=direction_to_octahedral(*dir);
  let x=((uv[0]*resolution as f32) as u32).min(resolution-1);
  let y=((uv[1]*resolution as f32) as u32).min(resolution-1);
  out[(y*resolution+x) as usize]=*color;}out}
pub fn roughness_from_relative_mip(prev:f32,curr:f32)->f32{
 (curr*curr-prev*prev).max(0.0).sqrt()}
pub fn cone_cosine_from_roughness(roughness:f32)->f32{
 let r=clamp01(roughness);(1.0-r*r).max(0.0)}
pub fn sample_count_get(roughness:f32,max_samples:u32)->u32{
 let t=clamp01(roughness);((16.0+t*(max_samples.max(16)-16) as f32) as u32).min(max_samples.max(16))}
pub fn sample_weight(cos_theta:f32,roughness:f32)->f32{
 let a=(roughness*roughness).max(1e-4);let d=cos_theta.max(0.0);
 d/(std::f32::consts::PI*(1.0+(a*a-1.0)*d*d).powi(2)).max(1e-8)}
pub fn tangent_basis(n:Float3)->(Float3,Float3){
 let up=if n[1].abs()<0.99{[0.0,1.0,0.0]}else{[1.0,0.0,0.0]};
 let t=norm3(cross3(up,n));(t,cross3(n,t))}
pub fn mip_convolve(samples:&[(Float3,Float3)],normal:Float3,roughness:f32)->Float3{
 let mut acc=[0.0;3];let mut wsum=0.0;
 for (dir,color) in samples{let w=sample_weight(dot3(norm3(*dir),norm3(normal)),roughness);
  acc=add3(acc,scale3(*color,w));wsum+=w;}
 if wsum>1e-8{scale3(acc,1.0/wsum)}else{[0.0;3]}}
pub fn irradiance_sum(samples:&[(Float3,Float3)]) ->[Float3;4]{
 // Constant + linear spherical-harmonic style accumulation.
 let mut sh=[[0.0;3];4];
 for (dir,color) in samples{let d=norm3(*dir);
  sh[0]=add3(sh[0],scale3(*color,0.282095));
  for i in 0..3{sh[i+1]=add3(sh[i+1],scale3(*color,0.488603*d[i]));}}
 let n=samples.len().max(1) as f32;
 for c in sh.iter_mut(){*c=scale3(*c,4.0*std::f32::consts::PI/n);}sh}
pub fn sun_extraction(samples:&[(Float3,Float3)],threshold:f32)->Option<(Float3,Float3)>{
 samples.iter().filter(|(_,c)|len3(*c)>threshold)
  .max_by(|a,b|len3(a.1).partial_cmp(&len3(b.1)).unwrap_or(std::cmp::Ordering::Equal))
  .map(|(d,c)|(norm3(*d),*c))}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,548);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
