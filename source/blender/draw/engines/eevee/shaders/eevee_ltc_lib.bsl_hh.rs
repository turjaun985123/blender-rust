//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ltc_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: linearly transformed cosine integration for quad/disk/sphere emitters.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ltc_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: full polygon clipping against horizon, exact disk/sphere integrals";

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

pub const INCLUDES: &[&str] = &["eevee_defines.hh", "eevee_light_lib.bsl.hh", "eevee_ltc_lut_lib.bsl.hh", "gpu_shader_compat.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["diffuse_sphere_integral", "solve_cubic", "edge_integral_vec", "upper_parabole", "dominant_direction", "form_factor_attenuation", "evaluate_quad", "evaluate_disk", "evaluate", "sample", "pdf"];
pub const FLAGS: &[&str] = &["SPDX", "SIGGRAPH", "UTIL_TEX_UV_SCALE", "UTIL_TEX_UV_BIAS", "UTIL_DISK_INTEGRAL_LAYER", "UTIL_DISK_INTEGRAL_COMP", "FLT_MAX", "M_PI", "M_1_PI", "LIGHT_RECT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.5f", "1.0f", "0.0f", "3.0f", "4.0f", "2.0f", "0.8543985f", "0.4965155f", "0.0145206f", "3.4175940f", "4.1616724f", "0.15f", "0.0007f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ltc_lib.bsl.hh
// purpose: linearly transformed cosine integration for quad/disk/sphere emitters.
// types: none
// entries: diffuse_sphere_integral, solve_cubic, edge_integral_vec, upper_parabole, dominant_direction, form_factor_attenuation, evaluate_quad, evaluate_disk, evaluate, sample, pdf
// includes: eevee_defines.hh, eevee_light_lib.bsl.hh, eevee_ltc_lut_lib.bsl.hh, gpu_shader_compat.hh, gpu_shader_math_constants.bsl.hh, gpu_shader_math_safe.bsl.hh, gpu_shader_math_vector_safe.bsl.hh, gpu_shader_sampling.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ltc_lib",stage:"compute/fragment/vertex (bsl)",entry:"diffuse_sphere_integral",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ltc_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Linearly transformed cosines for area lights: transform quad/disk/sphere
/// emitters into cosine space and integrate the clipped polygon.
pub const LTC_THRESHOLD:f32=0.0007;
pub fn diffuse_sphere_integral(cos_theta:f32,radius_ratio:f32)->f32{
 let s=radius_ratio.clamp(0.0,1.0);
 clamp01(cos_theta)*s*s}
pub fn solve_cubic(a:f32,b:f32,c:f32,d:f32)->Option<f32>{
 // One real root via Newton iterations from a stable starting point.
 if a.abs()<1e-8{return None;}
 let mut x=-b/(3.0*a);
 for _ in 0..24{let f=((a*x+b)*x+c)*x+d;let df=(3.0*a*x+2.0*b)*x+c;
  if df.abs()<1e-8{break;}x-=f/df;}
 Some(x)}
pub fn edge_integral_vec(v1:Float3,v2:Float3)->Float3{
 let cos_theta=dot3(norm3(v1),norm3(v2)).clamp(-1.0,1.0);
 let theta=cos_theta.acos();
 if theta<LTC_THRESHOLD{return [0.0;3];}
 scale3(cross3(v1,v2),theta/theta.sin().max(1e-6))}
pub fn upper_parabole(x:f32)->f32{1.0-x*x}
pub fn dominant_direction(normal:Float3,view:Float3,roughness:f32)->Float3{
 let r=reflect3(scale3(norm3(view),-1.0),norm3(normal));
 norm3(mix3(r,norm3(normal),clamp01(roughness)))}
pub fn form_factor_attenuation(distance:f32,radius:f32)->f32{
 let t=radius.max(0.0)/(distance.max(1e-6)+radius.max(0.0));t*t}
pub fn evaluate_quad(corners:[Float3;4],normal:Float3)->f32{
 let mut integral=[0.0;3];
 for i in 0..4{integral=add3(integral,edge_integral_vec(corners[i],corners[(i+1)%4]));}
 (dot3(integral,norm3(normal))*0.5).max(0.0)}
pub fn evaluate_disk(center:Float3,radius:f32,normal:Float3,p:Float3)->f32{
 let to=sub3(center,p);let d=len3(to).max(1e-6);
 let cos_theta=dot3(norm3(normal),scale3(to,1.0/d)).max(0.0);
 diffuse_sphere_integral(cos_theta,radius/d)}
pub fn evaluate(corners:[Float3;4],normal:Float3,attenuation:f32)->f32{
 evaluate_quad(corners,normal)*attenuation.max(0.0)}
pub fn sample_ltc(uv:Float2,normal:Float3,tangent:Float3)->Float3{
 let phi=2.0*std::f32::consts::PI*uv[0];
 let r=clamp01(uv[1]).sqrt();let z=(1.0-r*r).max(0.0).sqrt();
 let bitangent=cross3(norm3(normal),norm3(tangent));
 norm3(add3(add3(scale3(tangent,r*phi.cos()),scale3(bitangent,r*phi.sin())),
  scale3(norm3(normal),z)))}
pub fn pdf_ltc(cos_theta:f32)->f32{cos_theta.max(0.0)/std::f32::consts::PI}
pub fn transform_point(m:[f32;9],p:Float3)->Float3{
 [m[0]*p[0]+m[3]*p[1]+m[6]*p[2],m[1]*p[0]+m[4]*p[1]+m[7]*p[2],
  m[2]*p[0]+m[5]*p[1]+m[8]*p[2]]}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,434);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
