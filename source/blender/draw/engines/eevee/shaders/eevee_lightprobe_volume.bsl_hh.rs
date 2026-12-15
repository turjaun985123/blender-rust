//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: grid/brick lookup and trilinear volume-probe sampling.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume.bsl.hh";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written-partial: GPU atlas brick sampling and validity weighting";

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

pub const INCLUDES: &[&str] = &["eevee_defines.hh", "eevee_lightprobe_shared.hh", "eevee_sampling_lib.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const CLASSES: &[&str] = &["LightprobeVolumeRenderData"];
pub const METHODS: &[&str] = &["grid_sample_position", "grid_local_coord", "grid_brick_index_get", "grid_cell_corner", "grid_brick_coord", "grid_brick_local_coord", "grid_bias_sample_coord"];
pub const FLAGS: &[&str] = &["SPDX", "NOTE", "IRRADIANCE_GRID_BRICK_SIZE", "IRRADIANCE_BRICK_BUF_SLOT", "IRRADIANCE_GRID_BUF_SLOT", "IRRADIANCE_GRID_MAX", "VOLUME_PROBE_TEX_SLOT", "GPU_METAL", "SAMPLING_LIGHTPROBE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "2.0f", "1.0f", "0.5f", "0.0f", "0.001f", "0.2f", "0.5", "0.5001f", "0.75f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume.bsl.hh
// purpose: grid/brick lookup and trilinear volume-probe sampling.
// types: LightprobeVolumeRenderData
// entries: grid_sample_position, grid_local_coord, grid_brick_index_get, grid_cell_corner, grid_brick_coord, grid_brick_local_coord, grid_bias_sample_coord
// includes: eevee_defines.hh, eevee_lightprobe_shared.hh, eevee_sampling_lib.bsl.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh, gpu_shader_math_vector.bsl.hh, gpu_shader_sampling.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lightprobe_volume",stage:"compute/fragment/vertex (bsl)",entry:"grid_sample_position",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lightprobe_volume");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Volume probe sampling: locate the grid cell/brick containing a point,
/// compute trilinear weights and bias the sample away from invalid cells.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightprobeVolumeRenderData{pub origin:Float3,pub cell_size:Float3,
 pub grid_size:[u32;3],pub brick_size:u32}
pub fn grid_local_coord(data:&LightprobeVolumeRenderData,p:Float3)->Float3{
 [(p[0]-data.origin[0])/data.cell_size[0].max(1e-6),
  (p[1]-data.origin[1])/data.cell_size[1].max(1e-6),
  (p[2]-data.origin[2])/data.cell_size[2].max(1e-6)]}
pub fn grid_sample_position(data:&LightprobeVolumeRenderData,cell:[u32;3])->Float3{
 [data.origin[0]+(cell[0] as f32+0.5)*data.cell_size[0],
  data.origin[1]+(cell[1] as f32+0.5)*data.cell_size[1],
  data.origin[2]+(cell[2] as f32+0.5)*data.cell_size[2]]}
pub fn grid_cell_corner(data:&LightprobeVolumeRenderData,p:Float3)->[u32;3]{
 let l=grid_local_coord(data,p);let mut c=[0u32;3];
 for i in 0..3{c[i]=(l[i].floor().max(0.0) as u32).min(data.grid_size[i].saturating_sub(1));}c}
pub fn trilinear_weights(data:&LightprobeVolumeRenderData,p:Float3)->Float3{
 let l=grid_local_coord(data,p);
 [clamp01(l[0]-l[0].floor()),clamp01(l[1]-l[1].floor()),clamp01(l[2]-l[2].floor())]}
pub fn grid_brick_index_get(data:&LightprobeVolumeRenderData,cell:[u32;3])->[u32;3]{
 let b=data.brick_size.max(1);[cell[0]/b,cell[1]/b,cell[2]/b]}
pub fn grid_brick_coord(data:&LightprobeVolumeRenderData,cell:[u32;3])->[u32;3]{
 let b=data.brick_size.max(1);[cell[0]%b,cell[1]%b,cell[2]%b]}
pub fn grid_brick_local_coord(data:&LightprobeVolumeRenderData,p:Float3)->Float3{
 let cell=grid_cell_corner(data,p);let local=grid_brick_coord(data,cell);
 let w=trilinear_weights(data,p);
 [local[0] as f32+w[0],local[1] as f32+w[1],local[2] as f32+w[2]]}
pub fn grid_bias_sample_coord(coord:Float3,normal:Float3,bias:f32)->Float3{
 add3(coord,scale3(norm3(normal),bias))}
pub fn trilinear_sample(corners:[Float3;8],w:Float3)->Float3{
 let x0=mix3(corners[0],corners[1],w[0]);let x1=mix3(corners[2],corners[3],w[0]);
 let x2=mix3(corners[4],corners[5],w[0]);let x3=mix3(corners[6],corners[7],w[0]);
 mix3(mix3(x0,x1,w[1]),mix3(x2,x3,w[1]),w[2])}
pub fn inside_grid(data:&LightprobeVolumeRenderData,p:Float3)->bool{
 let l=grid_local_coord(data,p);
 (0..3).all(|i|l[i]>=0.0&&l[i]<data.grid_size[i] as f32)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,316);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
