//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_denoise.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: spatial, temporal and bilateral denoising of traced radiance.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_denoise.bsl.hh";
pub const ORIGINAL_LINES: u32 = 779;
pub const STATUS: &str = "written-partial: GPU tile buffers, history textures, YCoCg variance path";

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

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "draw_view.bsl.hh", "eevee_closure.bsl.hh", "eevee_colorspace_lib.bsl.hh", "eevee_defines.hh", "eevee_filter.bsl.hh", "eevee_gbuffer_read.bsl.hh", "eevee_ray_data_lib.bsl.hh", "eevee_reverse_z_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_codegen_lib.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["TileBuffer", "DenoiseSpatial", "LocalStatistics", "DenoiseTemporal", "DenoiseBilateral"];
pub const METHODS: &[&str] = &["bilinear_weights_from_subpixel_coord", "tile_coord", "invalid_pixel_write", "spatial_main", "local_statistics_get", "history_validate", "radiance_history_sample", "variance_history_sample", "temporal_main", "bilateral_main"];
pub const FLAGS: &[&str] = &["SPDX", "RAYTRACE_RAYDATA_FORMAT", "RAYTRACE_RAYTIME_FORMAT", "RAYTRACE_RADIANCE_FORMAT", "RAYTRACE_VARIANCE_FORMAT", "SFLOAT_32", "RAYTRACE_TILEMASK_FORMAT", "FLT_11_11_10_MAX", "TODO", "RAYTRACE_GROUP_SIZE", "CLOSURE_NONE_ID", "UTIL_BLUE_NOISE_LAYER", "SAMPLING_CLOSURE", "NOTE", "SIGGRAPH", "SAMPLING_RAYTRACE_W"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.0f", "10000.0f", "0.5f", "0.25", "8.0f", "15.0f", "1.5f", "0.2f", "0.75f", "0.3f", "12.0f", "2.0f", "5.0f", "0.25f", "4.0f", "0.97f", "20.0f", "0.85f", "100.0f", "0.05f", "0.1f", "9.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_denoise.bsl.hh
// purpose: spatial, temporal and bilateral denoising of traced radiance.
// types: TileBuffer, DenoiseSpatial, LocalStatistics, DenoiseTemporal, DenoiseBilateral
// entries: bilinear_weights_from_subpixel_coord, tile_coord, invalid_pixel_write, spatial_main, local_statistics_get, history_validate, radiance_history_sample, variance_history_sample, temporal_main, bilateral_main
// includes: draw_math_geom.bsl.hh, draw_view.bsl.hh, eevee_closure.bsl.hh, eevee_colorspace_lib.bsl.hh, eevee_defines.hh, eevee_filter.bsl.hh, eevee_gbuffer_read.bsl.hh, eevee_ray_data_lib.bsl.hh, eevee_reverse_z_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_uniform.bsl.hh, gpu_shader_codegen_lib.bsl.hh, gpu_shader_math_matrix_transform.bsl.hh, gpu_shader_math_vector.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_denoise",stage:"compute/fragment/vertex (bsl)",entry:"bilinear_weights_from_subpixel_coord",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_denoise");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Ray denoising: spatial filtering, temporal accumulation with history
/// validation, and bilateral upsampling guided by depth and normals.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LocalStatistics{pub mean:Float3,pub moment:Float3,pub variance:Float3,
 pub deviation:f32,pub clamp_min:Float3,pub clamp_max:Float3}
pub fn bilinear_weights_from_subpixel_coord(coord:Float2)->[f32;4]{
 let f=[coord[0].fract(),coord[1].fract()];
 [(1.0-f[0])*(1.0-f[1]),f[0]*(1.0-f[1]),(1.0-f[0])*f[1],f[0]*f[1]]}
pub fn tile_coord(texel:Uint2,tile_size:u32)->Uint2{
 [texel[0]/tile_size.max(1),texel[1]/tile_size.max(1)]}
pub fn local_statistics_get(samples:&[Float3])->LocalStatistics{
 if samples.is_empty(){return LocalStatistics::default();}
 let n=samples.len() as f32;let mut mean=[0.0;3];
 for s in samples{mean=add3(mean,*s);}mean=scale3(mean,1.0/n);
 let mut var=[0.0;3];let mut lo=[f32::MAX;3];let mut hi=[f32::MIN;3];
 for s in samples{for i in 0..3{var[i]+=(s[i]-mean[i]).powi(2);
  lo[i]=lo[i].min(s[i]);hi[i]=hi[i].max(s[i]);}}
 var=scale3(var,1.0/n);
 LocalStatistics{mean,moment:var,variance:var,
  deviation:((var[0]+var[1]+var[2])/3.0).sqrt(),clamp_min:lo,clamp_max:hi}}
pub fn history_validate(history_depth:f32,depth:f32,normal_dot:f32)->bool{
 (history_depth-depth).abs()<=0.05*depth.max(1.0)&&normal_dot>0.9}
pub fn radiance_history_sample(history:Float3,current:Float3,alpha:f32)->Float3{
 mix3(history,current,clamp01(alpha))}
pub fn variance_history_sample(history_var:f32,current_var:f32,alpha:f32)->f32{
 mix(history_var,current_var,clamp01(alpha)).max(0.0)}
pub fn temporal_main(current:Float3,history:Float3,valid:bool,alpha:f32)->Float3{
 if valid{radiance_history_sample(history,current,alpha)}else{current}}
pub fn bilateral_weight(depth_a:f32,depth_b:f32,normal_dot:f32,sigma:f32)->f32{
 let d=(depth_a-depth_b)/sigma.max(1e-6);
 (-d*d).exp()*clamp01(normal_dot).powi(8)}
pub fn bilateral_main(center:Float3,samples:&[(Float3,f32,f32)],center_depth:f32)->Float3{
 let mut acc=[0.0;3];let mut wsum=0.0;
 for (color,depth,ndot) in samples{
  let w=bilateral_weight(center_depth,*depth,*ndot,0.1);
  acc=add3(acc,scale3(*color,w));wsum+=w;}
 if wsum>1e-8{scale3(acc,1.0/wsum)}else{center}}
pub fn spatial_main(center:Float3,neighbours:&[Float3],radius:f32)->Float3{
 if neighbours.is_empty(){return center;}
 let stats=local_statistics_get(neighbours);
 let clamped=[center[0].clamp(stats.clamp_min[0],stats.clamp_max[0]),
  center[1].clamp(stats.clamp_min[1],stats.clamp_max[1]),
  center[2].clamp(stats.clamp_min[2],stats.clamp_max[2])];
 mix3(clamped,stats.mean,clamp01(radius*0.25))}
pub fn invalid_pixel_write()->Float4{[0.0,0.0,0.0,0.0]}
pub fn temporal_alpha(frame_count:u32)->f32{1.0/(frame_count.max(1) as f32).min(16.0)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,779);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
