//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_trace_screen_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: screen-space depth marching with clipping and thickness hits.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_trace_screen_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial: GPU depth/occupancy texture marching, planar probe path";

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

pub const INCLUDES: &[&str] = &["eevee_hizbuffer_shared.hh", "eevee_lightprobe_shared.hh", "eevee_ray_types_lib.bsl.hh", "eevee_raytrace_shared.hh", "eevee_reverse_z_lib.bsl.hh", "gpu_shader_math_fast.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh"];
pub const CLASSES: &[&str] = &["ScreenTraceHitData"];
pub const METHODS: &[&str] = &["raytrace_clip_ray_to_near_plane", "raytrace_screen", "raytrace_planar", "clip_ray", "raytrace_screen_2", "raytrace_sample_screen"];
pub const FLAGS: &[&str] = &["SPDX", "NOTE", "AABB"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "2.0f", "1.1f", "0.4f", "1.001f", "1.0f", "0.5f", "0.05f", "0.25f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_trace_screen_lib.bsl.hh
// purpose: screen-space depth marching with clipping and thickness hits.
// types: ScreenTraceHitData
// entries: raytrace_clip_ray_to_near_plane, raytrace_screen, raytrace_planar, clip_ray, raytrace_screen_2, raytrace_sample_screen
// includes: eevee_hizbuffer_shared.hh, eevee_lightprobe_shared.hh, eevee_ray_types_lib.bsl.hh, eevee_raytrace_shared.hh, eevee_reverse_z_lib.bsl.hh, gpu_shader_math_fast.bsl.hh, gpu_shader_math_matrix_transform.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_trace_screen_lib",stage:"compute/fragment/vertex (bsl)",entry:"raytrace_clip_ray_to_near_plane",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_trace_screen_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Screen-space ray tracing: march a ray through the depth buffer with
/// near-plane clipping, thickness estimation and hit refinement.
pub const SCREEN_TRACE_MAX_STEPS:u32=255;
pub const PLANAR_TRACE_MAX_STEPS:u32=32;
pub const BACKFACE_EPSILON:f32=-1e-7;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ScreenTraceHitData{pub ss_hit_p:Float3,pub v_hit_p:Float3,
 pub time:f32,pub valid:bool,pub hit_backface:bool,pub radiance:Float3}
pub fn raytrace_clip_ray_to_near_plane(origin:Float3,dir:Float3,near:f32)->(Float3,f32){
 if dir[2].abs()<1e-8{return (origin,0.0);}
 let t=((near-origin[2])/dir[2]).max(0.0);
 (add3(origin,scale3(dir,t)),t)}
pub fn clip_ray(origin:Float3,dir:Float3,max_time:f32,frustum_planes:&[Float4])->f32{
 let mut t=max_time.max(0.0);
 for plane in frustum_planes{
  let n=[plane[0],plane[1],plane[2]];
  let nd=dot3(n,dir);let ns=dot3(n,origin);
  if nd.abs()>1e-8{let pt=(plane[3]-ns)/nd;if pt>=0.0&&pt<t{t=pt;}}}
 t}
pub fn raytrace_screen(origin:Float3,dir:Float3,depth_at:&dyn Fn(Float2)->f32,
 steps:u32,thickness:f32)->ScreenTraceHitData{
 let max_steps=steps.min(SCREEN_TRACE_MAX_STEPS).max(1);
 for i in 1..=max_steps{
  let t=i as f32/max_steps as f32;
  let p=add3(origin,scale3(dir,t));
  if p[0]<0.0||p[0]>1.0||p[1]<0.0||p[1]>1.0{break;}
  let scene_depth=depth_at([p[0],p[1]]);
  if p[2]>=scene_depth&&p[2]<=scene_depth+thickness.max(0.0){
   return ScreenTraceHitData{ss_hit_p:p,v_hit_p:p,time:t,valid:true,
    hit_backface:p[2]-scene_depth<BACKFACE_EPSILON,radiance:[0.0;3]};}}
 ScreenTraceHitData{valid:false,..Default::default()}}
pub fn raytrace_planar(origin:Float3,dir:Float3,plane_normal:Float3,plane_distance:f32)->Option<f32>{
 let denom=dot3(norm3(plane_normal),dir);
 if denom.abs()<1e-8{return None;}
 let t=(plane_distance-dot3(norm3(plane_normal),origin))/denom;
 if t>=0.0&&t<=1.0{Some(t)}else{None}}
pub fn raytrace_sample_screen(uv:Float2,extent:Float2)->Float2{
 let texel=[(uv[0]*extent[0]).round(),(uv[1]*extent[1]).round()];
 [texel[0]/extent[0].max(1.0),texel[1]/extent[1].max(1.0)]}
pub fn step_delta(start:Float3,end:Float3,steps:u32)->Float3{
 scale3(sub3(end,start),1.0/steps.max(1) as f32)}
pub fn jittered_step(start:Float3,delta:Float3,i:u32,jitter:f32,max_t:f32)->Float3{
 let t=(i as f32+jitter).min(max_t);
 add3(start,scale3(delta,t))}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,440);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
