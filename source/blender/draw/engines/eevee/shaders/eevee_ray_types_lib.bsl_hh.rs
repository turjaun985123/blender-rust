//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_types_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: screen-space ray and thickness estimator types.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_types_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 175;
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

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "draw_shader_shared.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_ray.bsl.hh"];
pub const CLASSES: &[&str] = &["ScreenSpaceRay", "ScreenThicknessEstimator"];
pub const METHODS: &[&str] = &["from_start_end", "create", "screen_position_at", "init", "thickness", "intersect"];
pub const FLAGS: &[&str] = &["SPDX", "AABB"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "7.0f", "0.00001f", "0.0f", "0.5f", "1.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_types_lib.bsl.hh
// purpose: screen-space ray and thickness estimator types.
// types: ScreenSpaceRay, ScreenThicknessEstimator
// entries: from_start_end, create, screen_position_at, init, thickness, intersect
// includes: draw_math_geom.bsl.hh, draw_shader_shared.hh, gpu_shader_math_safe.bsl.hh, gpu_shader_ray.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_types_lib",stage:"compute/fragment/vertex (bsl)",entry:"from_start_end",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_types_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Screen-space ray type: origin/direction in screen space with slope
/// tracking for thickness intersection tests.
pub const RAY_BIAS:f32=-2.4e-7*7.0;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ScreenSpaceRay{pub origin:Float3,pub direction:Float3,pub max_time:f32,
 pub prev_ss_z_slope:f32,pub prev_ss_z:f32,pub prev_t:f32}
impl ScreenSpaceRay{
 pub fn from_start_end(start:Float3,end:Float3)->Self{
  let d=sub3(end,start);let len=len3(d).max(1e-8);
  Self{origin:start,direction:scale3(d,1.0/len),max_time:len,
   prev_ss_z_slope:0.0,prev_ss_z:start[2],prev_t:0.0}}
 pub fn create(origin:Float3,direction:Float3,max_time:f32)->Self{
  Self{origin,direction:norm3(direction),max_time:max_time.max(0.0),
   prev_ss_z_slope:0.0,prev_ss_z:origin[2],prev_t:0.0}}
 pub fn screen_position_at(&self,t:f32)->Float3{
  add3(self.origin,scale3(self.direction,t.clamp(0.0,self.max_time)))}
 pub fn slope(&self)->f32{
  if self.direction[2].abs()<1e-8{0.0}else{
   len2([self.direction[0],self.direction[1]])/self.direction[2]}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ScreenThicknessEstimator{pub thickness:f32,pub bias:f32}
impl ScreenThicknessEstimator{
 pub fn init(thickness:f32)->Self{Self{thickness:thickness.max(0.0),bias:RAY_BIAS}}
 pub fn thickness(&self,depth:f32)->f32{self.thickness*(1.0+depth.max(0.0)*0.1)}
 pub fn intersect(&self,ray_z:f32,scene_depth:f32)->bool{
  ray_z+self.bias>=scene_depth&&ray_z<=scene_depth+self.thickness(scene_depth)}}
pub fn ray_end(ray:&ScreenSpaceRay)->Float3{ray.screen_position_at(ray.max_time)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,175);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
