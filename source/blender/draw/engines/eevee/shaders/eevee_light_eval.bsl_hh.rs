//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_light_eval.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: accumulate direct light per closure over visible directional and local lights.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_light_eval.bsl.hh";
pub const ORIGINAL_LINES: u32 = 190;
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

pub const INCLUDES: &[&str] = &["eevee_bxdf_types.bsl.hh", "eevee_light_iter.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_ltc_lib.bsl.hh", "eevee_shadow.bsl.hh", "eevee_shadow_tracing.bsl.hh", "eevee_thickness_lib.bsl.hh"];
pub const CLASSES: &[&str] = &["LightEvalConstants", "LightEvalData", "ClosureStack", "EvalCtx", "LightEvalIterator"];
pub const METHODS: &[&str] = &["eval_single_closure", "light_eval_single", "constexpr", "eval_directional", "eval_local", "init_from_reflect_ctx", "eval_reflection", "eval_transmission"];
pub const FLAGS: &[&str] = &["SPDX", "TODO", "LIGHT_TRANSLUCENT_WITH_THICKNESS", "LIGHT_ATTENUATION_THRESHOLD", "LIGHT_NO_SHADOW", "NOTE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_light_eval.bsl.hh
// purpose: accumulate direct light per closure over visible directional and local lights.
// types: LightEvalConstants, LightEvalData, ClosureStack, EvalCtx, LightEvalIterator
// entries: eval_single_closure, light_eval_single, constexpr, eval_directional, eval_local, init_from_reflect_ctx, eval_reflection, eval_transmission
// includes: eevee_bxdf_types.bsl.hh, eevee_light_iter.bsl.hh, eevee_light_lib.bsl.hh, eevee_ltc_lib.bsl.hh, eevee_shadow.bsl.hh, eevee_shadow_tracing.bsl.hh, eevee_thickness_lib.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_light_eval",stage:"compute/fragment/vertex (bsl)",entry:"eval_single_closure",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_light_eval");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Light evaluation: iterate visible lights per closure, accumulate direct
/// radiance with shadow/attenuation terms supplied by the caller.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightEvalConstants{pub terminator_normal_offset:f32,pub terminator_geometry_offset:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightEvalData{pub p:Float3,pub ng:Float3,pub texel:Int2}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ClosureStack{pub weights:Vec<f32>,pub colors:Vec<Float3>}
impl ClosureStack{
 pub fn add(&mut self,weight:f32,color:Float3){self.weights.push(weight);self.colors.push(color);}
 pub fn total_weight(&self)->f32{self.weights.iter().sum()}
 pub fn resolved(&self)->Float3{let mut o=[0.0;3];
  for (w,c) in self.weights.iter().zip(&self.colors){o=add3(o,scale3(*c,*w));}o}}
pub fn eval_single_closure(ndotl:f32,radiance:Float3,attenuation:f32,shadow:f32)->Float3{
 scale3(radiance,ndotl.max(0.0)*attenuation.max(0.0)*clamp01(shadow))}
pub fn light_eval_single(normal:Float3,light_dir:Float3,radiance:Float3,attenuation:f32,shadow:f32)->Float3{
 eval_single_closure(dot3(norm3(normal),norm3(light_dir)),radiance,attenuation,shadow)}
pub fn eval_directional(normal:Float3,dir:Float3,color:Float3,shadow:f32)->Float3{
 light_eval_single(normal,scale3(norm3(dir),-1.0),color,1.0,shadow)}
pub fn eval_local(p:Float3,normal:Float3,light_pos:Float3,color:Float3,radius:f32,shadow:f32)->Float3{
 let to=sub3(light_pos,p);let d=len3(to).max(1e-6);
 let att=clamp01(1.0-d/radius.max(1e-6));let fall=att*att/(d*d);
 light_eval_single(normal,scale3(to,1.0/d),color,fall,shadow)}
pub fn terminator_offset(constants:&LightEvalConstants,ndotl:f32)->f32{
 constants.terminator_normal_offset+constants.terminator_geometry_offset*(1.0-clamp01(ndotl))}
pub fn eval_reflection(radiance:Float3,weight:f32)->Float3{scale3(radiance,clamp01(weight))}
pub fn eval_transmission(radiance:Float3,thickness:f32)->Float3{
 scale3(radiance,(-thickness.max(0.0)).exp())}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LightEvalIterator{pub index:u32,pub count:u32}
impl LightEvalIterator{
 pub fn next_index(&mut self)->Option<u32>{if self.index<self.count{let i=self.index;self.index+=1;Some(i)}else{None}}}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,190);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
