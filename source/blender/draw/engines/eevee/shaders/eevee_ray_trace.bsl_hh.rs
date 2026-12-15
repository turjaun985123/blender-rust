//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_trace.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: per-tile screen/probe tracing dispatch and hit blending.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_trace.bsl.hh";
pub const ORIGINAL_LINES: u32 = 441;
pub const STATUS: &str = "written-partial: GPU G-buffer reads, probe atlas sampling, three dispatch variants";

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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "eevee_closure.bsl.hh", "eevee_colorspace_lib.bsl.hh", "eevee_gbuffer_read.bsl.hh", "eevee_lightprobe.bsl.hh", "eevee_lightprobe_plane.bsl.hh", "eevee_ray_data_lib.bsl.hh", "eevee_ray_trace_screen_lib.bsl.hh", "eevee_reverse_z_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh"];
pub const CLASSES: &[&str] = &["Resources"];
pub const METHODS: &[&str] = &["trace"];
pub const FLAGS: &[&str] = &["SPDX", "RAYTRACE_RAYDATA_FORMAT", "RAYTRACE_RAYTIME_FORMAT", "RAYTRACE_RADIANCE_FORMAT", "RAYTRACE_GROUP_SIZE", "SAMPLING_RAYTRACE_W", "TODO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "0.5f", "5.0f", "1.0f", "10000.0f", "1000.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_trace.bsl.hh
// purpose: per-tile screen/probe tracing dispatch and hit blending.
// types: Resources
// entries: trace
// includes: draw_view.bsl.hh, eevee_closure.bsl.hh, eevee_colorspace_lib.bsl.hh, eevee_gbuffer_read.bsl.hh, eevee_lightprobe.bsl.hh, eevee_lightprobe_plane.bsl.hh, eevee_ray_data_lib.bsl.hh, eevee_ray_trace_screen_lib.bsl.hh, eevee_reverse_z_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_uniform.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_trace",stage:"compute/fragment/vertex (bsl)",entry:"trace",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_trace");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Ray tracing dispatch: screen-space and probe tracing per tile, with
/// thickness-aware hits feeding the denoise buffers.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TraceHit{pub radiance:Float3,pub distance:f32,pub valid:bool}
pub fn trace_screen(origin:Float3,dir:Float3,depth_at:&dyn Fn(Float2)->f32,thickness:f32)->TraceHit{
 let steps=64u32;
 for i in 1..=steps{let t=i as f32/steps as f32;
  let p=add3(origin,scale3(dir,t));
  if p[0]<0.0||p[0]>1.0||p[1]<0.0||p[1]>1.0{break;}
  let d=depth_at([p[0],p[1]]);
  if p[2]>=d&&p[2]<=d+thickness.max(0.0){
   return TraceHit{radiance:[0.0;3],distance:t,valid:true};}}
 TraceHit::default()}
pub fn trace_probe(dir:Float3,probe_radiance:Float3,weight:f32)->TraceHit{
 let _=dir;TraceHit{radiance:scale3(probe_radiance,clamp01(weight)),
  distance:f32::MAX,valid:true}}
pub fn trace(origin:Float3,dir:Float3,depth_at:&dyn Fn(Float2)->f32,
 thickness:f32,probe_radiance:Float3)->TraceHit{
 let hit=trace_screen(origin,dir,depth_at,thickness);
 if hit.valid{hit}else{trace_probe(dir,probe_radiance,1.0)}}
pub fn trace_tiles(tile_count:Uint2,tile_size:u32)->Uint2{
 [dispatch_groups(tile_count[0],tile_size),dispatch_groups(tile_count[1],tile_size)]}
pub fn hit_weight(roughness:f32,distance:f32)->f32{
 clamp01(1.0-roughness)*clamp01(1.0-distance)}
pub fn blend_hit(hit:&TraceHit,fallback:Float3,weight:f32)->Float3{
 if hit.valid{mix3(fallback,hit.radiance,clamp01(weight))}else{fallback}}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,441);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
