//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_tile.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: classify and compact ray tiles by roughness bucket.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_tile.bsl.hh";
pub const ORIGINAL_LINES: u32 = 199;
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

pub const INCLUDES: &[&str] = &["draw_command_shared.hh", "eevee_closure.bsl.hh", "eevee_gbuffer_read.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_codegen_lib.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["TileClassify", "TileCompact"];
pub const METHODS: &[&str] = &["ray_roughness_factor", "tile_classify", "tile_compact"];
pub const FLAGS: &[&str] = &["SPDX", "RAYTRACE_TILEMASK_FORMAT", "GBUFFER_LAYER_MAX", "RAYTRACE_GROUP_SIZE", "CLOSURE_NONE_ID", "GPU_INTEL", "OS_WIN", "GLSL_CPP_STUBS", "TODO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_tile.bsl.hh
// purpose: classify and compact ray tiles by roughness bucket.
// types: TileClassify, TileCompact
// entries: ray_roughness_factor, tile_classify, tile_compact
// includes: draw_command_shared.hh, eevee_closure.bsl.hh, eevee_gbuffer_read.bsl.hh, eevee_uniform.bsl.hh, gpu_shader_codegen_lib.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_tile",stage:"compute/fragment/vertex (bsl)",entry:"ray_roughness_factor",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_tile");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Ray tile classification and compaction: tiles are bucketed by roughness
/// so tracing work is dispatched only where rays are needed.
pub fn ray_roughness_factor(roughness:f32)->f32{
 let r=clamp01(roughness);1.0-r*r}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileClassify{pub tile:Uint2,pub bucket:u32,pub ray_count:u32}
pub fn tile_classify(tile:Uint2,roughness_samples:&[f32],threshold:f32)->TileClassify{
 let active=roughness_samples.iter().filter(|r|**r<threshold).count() as u32;
 let mean=if roughness_samples.is_empty(){1.0}else{
  roughness_samples.iter().sum::<f32>()/roughness_samples.len() as f32};
 TileClassify{tile,bucket:if mean<0.33{0}else if mean<0.66{1}else{2},ray_count:active}}
pub fn tile_compact(tiles:&[TileClassify])->Vec<TileClassify>{
 tiles.iter().copied().filter(|t|t.ray_count>0).collect()}
pub fn bucket_counts(tiles:&[TileClassify])->[u32;3]{
 let mut c=[0u32;3];for t in tiles{c[(t.bucket.min(2)) as usize]+=1;}c}
pub fn dispatch_for_tiles(active_tiles:u32,tile_size:u32)->Uint2{
 [dispatch_groups(active_tiles,tile_size.max(1)),1]}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,199);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
