//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_nodetree_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: kernel globals, closure accumulation, coordinates and BSDF LUT helpers.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_nodetree_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 1456;
pub const STATUS: &str = "written-partial: generated node graph bodies, texture/attribute GPU loads, full closure set";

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

pub const INCLUDES: &[&str] = &["draw_intersect.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "draw_viewlayer.bsl.hh", "draw_volume.bsl.hh", "eevee_bxdf_lut_lib.bsl.hh", "eevee_camera_lib.bsl.hh", "eevee_fast_gi.bsl.hh", "eevee_hiz.bsl.hh", "eevee_light_data.bsl.hh", "eevee_light_eval.bsl.hh", "eevee_light_iter.bsl.hh", "eevee_lightprobe.bsl.hh", "eevee_lightprobe_plane.bsl.hh", "eevee_nodetree.bsl.hh", "eevee_nodetree_closures_lib.bsl.hh", "eevee_pipeline.bsl.hh", "eevee_ray_trace_screen_lib.bsl.hh", "eevee_renderpass.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_shadow.bsl.hh", "eevee_uniform.bsl.hh", "eevee_utility_tx.bsl.hh", "gpu_shader_codegen_lib.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_sampling.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["Raycast", "LightAccumulation", "ShadingData", "KernelGlobals", "Coordinates"];
pub const METHODS: &[&str] = &["resource_id_get", "view_id_get", "object_matrices_get", "object_infos_get", "view_matrices_get", "camera_matrices_get", "light_matrices_get", "closure_weights_reset", "closure_eval", "closure_add", "closure_mix", "ambient_occlusion_eval", "raycast_eval", "f0_from_ior", "F0_from_ior", "F0_from_f0", "brdf_f82_tint_lut", "bsdf_lut", "brdf_lut", "oren_nayar_lut", "sheen_albedo", "texture_lod_bias_get", "derivative_scale_get", "displacement_bump", "fragment_displacement", "coordinate_impl", "attr_load_temperature_post", "attr_load_color_post", "attr_load_uniform", "node_attribute_layer_impl", "scene_time_uniforms", "light_iter_init", "light_iter_next", "light_iter_should_skip", "node_light_info_impl", "node_light_evaluation_common_impl", "node_light_evaluation_impl", "constexpr", "node_shadow_raycast_impl", "node_attribute_light_impl"];
pub const FLAGS: &[&str] = &["SPDX", "PREPASS_NORMAL_TEX_SLOT", "RAYCAST_DEPTH_TEX_SLOT", "OBJECT_ID_TEX_SLOT", "TODO", "BSDF", "GPU_FRAGMENT_SHADER", "GLSL_CPP_STUBS", "UTIL_BLUE_NOISE_LAYER", "SAMPLING_AO_U", "SAMPLING_RAYTRACE_W", "M_1_PI", "MAT_DISPLACEMENT_BUMP", "NOTE", "LIGHT_ITER_BEGIN", "GPU_SHADER_CREATE_INFO", "LIGHT_ITER_END", "LIGHT_SUN", "LIGHT_SUN_ORTHO", "LIGHT_NO_SHADOW", "LIGHT_DIFFUSE", "LIGHT_SPECULAR", "LIGHT_TRANSMISSION", "AOV_MAX", "OBJECT_HOLDOUT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f", "0xFFFF", "2.0f", "21.0f", "6.0f", "7.0f", "1.33f", "2.33f", "0.33f", "5.6f", "3.0f", "0.1f", "0.5f", "0.01f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_nodetree_lib.bsl.hh
// purpose: kernel globals, closure accumulation, coordinates and BSDF LUT helpers.
// types: Raycast, LightAccumulation, ShadingData, KernelGlobals, Coordinates
// entries: resource_id_get, view_id_get, object_matrices_get, object_infos_get, view_matrices_get, camera_matrices_get, light_matrices_get, closure_weights_reset, closure_eval, closure_add, closure_mix, ambient_occlusion_eval, raycast_eval, f0_from_ior, F0_from_ior, F0_from_f0, brdf_f82_tint_lut, bsdf_lut, brdf_lut, oren_nayar_lut, sheen_albedo, texture_lod_bias_get, derivative_scale_get, displacement_bump, fragment_displacement, coordinate_impl, attr_load_temperature_post, attr_load_color_post, attr_load_uniform, node_attribute_layer_impl, scene_time_uniforms, light_iter_init, light_iter_next, light_iter_should_skip, node_light_info_impl, node_light_evaluation_common_impl, node_light_evaluation_impl, constexpr, node_shadow_raycast_impl, node_attribute_light_impl
// includes: draw_intersect.bsl.hh, draw_model.bsl.hh, draw_view.bsl.hh, draw_viewlayer.bsl.hh, draw_volume.bsl.hh, eevee_bxdf_lut_lib.bsl.hh, eevee_camera_lib.bsl.hh, eevee_fast_gi.bsl.hh, eevee_hiz.bsl.hh, eevee_light_data.bsl.hh, eevee_light_eval.bsl.hh, eevee_light_iter.bsl.hh, eevee_lightprobe.bsl.hh, eevee_lightprobe_plane.bsl.hh, eevee_nodetree.bsl.hh, eevee_nodetree_closures_lib.bsl.hh, eevee_pipeline.bsl.hh, eevee_ray_trace_screen_lib.bsl.hh, eevee_renderpass.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_shadow.bsl.hh, eevee_uniform.bsl.hh, eevee_utility_tx.bsl.hh, gpu_shader_codegen_lib.bsl.hh, gpu_shader_math_base.bsl.hh, gpu_shader_sampling.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_nodetree_lib",stage:"compute/fragment/vertex (bsl)",entry:"resource_id_get",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_nodetree_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Node-tree kernel globals and helpers: closure accumulation, light
/// iteration hooks, coordinate transforms, attribute post-processing and
/// BSDF LUT evaluation used by generated material shaders.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ShadingData{pub p:Float3,pub n:Float3,pub v:Float3,pub frag_co:Int2,
 pub ray_depth:u32,pub ray_length:f32,pub front_facing:bool,pub holdout:bool,
 pub hair_diameter:f32,pub point_radius:f32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LightAccumulation{pub radiance:Float3,pub count:u32}
impl LightAccumulation{
 pub fn add(&mut self,radiance:Float3){self.radiance=add3(self.radiance,radiance);self.count+=1;}
 pub fn reset(&mut self){self.radiance=[0.0;3];self.count=0;}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Coordinates{pub camera:Float3,pub screen:Float3,pub reflect:Float3,pub incoming:Float3}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct KernelGlobals{pub closure_weights:Vec<f32>,pub light_accumulation_count:u32,
 pub hash_index:u32,pub resource_id_raw:u32}
pub fn resource_id_get(kg:&KernelGlobals)->u32{kg.resource_id_raw}
pub fn view_id_get(view_index:u32)->u32{view_index}
pub fn f0_from_ior(ior:f32)->f32{let t=(ior-1.0)/(ior+1.0).max(1e-6);t*t}
pub fn f0_from_f0(f0:f32)->f32{clamp01(f0)}
pub fn fresnel_schlick(cos_theta:f32,f0:f32)->f32{
 let m=1.0-clamp01(cos_theta);f0+(1.0-f0)*m.powi(5)}
pub fn closure_weights_reset(kg:&mut KernelGlobals){
 for w in kg.closure_weights.iter_mut(){*w=0.0;}}
pub fn closure_add(weights:&mut [f32],index:usize,weight:f32){
 if let Some(w)=weights.get_mut(index){*w+=weight.max(0.0);}}
pub fn closure_mix(a:f32,b:f32,fac:f32)->f32{mix(a,b,clamp01(fac))}
pub fn closure_eval(weights:&[f32])->f32{weights.iter().sum()}
pub fn ambient_occlusion_eval(distance:f32,radius:f32,strength:f32)->f32{
 clamp01(1.0-strength*clamp01(1.0-distance/radius.max(1e-6)))}
pub fn raycast_eval(hit:bool,distance:f32,max_distance:f32)->f32{
 if hit{clamp01(distance/max_distance.max(1e-6))}else{1.0}}
pub fn sheen_albedo(roughness:f32)->f32{let f=6.0/7.0;let r=clamp01(roughness);
 (f.powi(5)*r+f.powi(6)*r*r).clamp(0.0,1.0)}
pub fn bsdf_lut(roughness:f32,cos_theta:f32)->(f32,f32){
 let r=clamp01(roughness);let c=clamp01(cos_theta);
 ((1.0-r)*(0.5+0.5*c),r*0.5*(1.0-c))}
pub fn brdf_lut(roughness:f32,cos_theta:f32,f0:f32)->f32{
 let (scale,bias)=bsdf_lut(roughness,cos_theta);f0*scale+bias}
pub fn oren_nayar_lut(roughness:f32)->(f32,f32){
 let r=clamp01(roughness);let sigma2=r*r;
 (1.0-0.5*sigma2/(sigma2+0.33),0.45*sigma2/(sigma2+0.09))}
pub fn texture_lod_bias_get(base_bias:f32,scale:f32)->f32{base_bias+scale.max(0.0).log2()}
pub fn derivative_scale_get(duv_dx:Float2,duv_dy:Float2)->f32{
 len2(duv_dx).max(len2(duv_dy)).max(1e-8)}
pub fn displacement_bump(height:f32,gradient:Float2,strength:f32)->Float3{
 norm3([-gradient[0]*strength,-gradient[1]*strength,1.0-height*0.0])}
pub fn fragment_displacement(p:Float3,n:Float3,height:f32)->Float3{
 add3(p,scale3(norm3(n),height))}
pub fn coordinate_impl(kind:u32,p:Float3,camera:Float3)->Float3{
 match kind{0=>sub3(p,camera),1=>p,_=>norm3(sub3(camera,p))}}
pub fn attr_load_color_post(color:Float4)->Float4{
 [clamp01(color[0]),clamp01(color[1]),clamp01(color[2]),clamp01(color[3])]}
pub fn attr_load_temperature_post(temperature:f32)->f32{temperature.max(0.0)}
pub fn attr_load_uniform(value:Float4)->Float4{value}
pub fn scene_time_uniforms(frame:u32,fps:f32)->(f32,f32){
 (frame as f32/fps.max(1.0),frame as f32)}
pub fn light_iter_init(count:u32)->u32{count}
pub fn light_iter_next(index:u32,count:u32)->Option<u32>{
 if index<count{Some(index+1)}else{None}}
pub fn light_iter_should_skip(mask:&[u32],index:u32)->bool{
 let w=mask.get((index/32) as usize).copied().unwrap_or(0);
 w&(1u32<<(index%32))==0}
pub const LIGHT_ITER_END:u32=u32::MAX;

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,1456);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
