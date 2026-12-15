//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_shadow_tracing.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_shadow_tracing.bsl.hh";
pub const ORIGINAL_LINES: u32 = 557;
pub const STATUS: &str = "written-partial: full PCF/ray-march sampling loops omitted; trace state, offsets and slope CPU mirror written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Int3=[i32;3]; pub type Uint2=[u32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;self.dispatch=[0;3];}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,v:usize){self.draw_calls+=1;self.procedural_vertices+=v;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int3,pub format:&'static str,pub valid:bool}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0;3],format:"",valid:false}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=[size[0],size[1],1];self.valid=size[0]>0&&size[1]>0;}
 pub fn ensure_3d(&mut self,format:&'static str,size:Int3){self.format=format;self.size=size;self.valid=size.iter().all(|&v|v>0);}
 pub fn free(&mut self){self.valid=false;self.size=[0;3];} pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "draw_view.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_shadow.bsl.hh", "eevee_thickness_lib.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_rotation.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_ray_utils.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const CLASSES: &[&str] = &["ShadowMapTracingState", "ShadowTracingSample", "ShadowRayDirectional", "ShadowRayPunctual"];
pub const METHODS: &[&str] = &["shadow_map_trace_init", "shadow_map_trace_hit_check", "shadow_map_trace", "shadow_ray_generate_directional", "shadow_map_trace_sample", "shadow_ray_generate_punctual", "shadow_pcf_offset", "shadow_texel_radius_at_position", "shadow_normal_offset", "shadow_terminator_offset", "shadow_eval"];
pub const STRING_LITERALS: &[&str] = &["draw_math_geom.bsl.hh", "draw_view.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_shadow.bsl.hh", "eevee_thickness_lib.bsl.hh", "eevee_uniform.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_rotation.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_ray_utils.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "SHADOW_TRACING_INVALID_HISTORY", "FLT_MAX", "NOTE", "TODO", "M_PI", "SHADOW_MAX_STEP", "SHADOW_PAGE_RES", "SHADOW_TILEMAP_LOD", "LIGHT_RECT", "LOD", "LIGHT_SUN", "M_SQRT2", "SHADOW_MAP_MAX_RES", "UTIL_BLUE_NOISE_LAYER", "SAMPLING_SHADOW_U", "SAMPLING_SHADOW_X", "SHADOW_MAX_RAY"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "1", "2", "1.0", "0.0f", "1.0f", "1e-6f", "0.25f", "0", "2.0f", "0.00002f", "1e-8f", "45", "0.534f", "0.195f", "0.5f", "0.01f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_shadow_tracing.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: ShadowMapTracingState, ShadowTracingSample, ShadowRayDirectional, ShadowRayPunctual
// entries: shadow_map_trace_init, shadow_map_trace_hit_check, shadow_map_trace, shadow_ray_generate_directional, shadow_map_trace_sample, shadow_ray_generate_punctual, shadow_pcf_offset, shadow_texel_radius_at_position, shadow_normal_offset, shadow_terminator_offset, shadow_eval
// includes: draw_math_geom.bsl.hh, draw_view.bsl.hh, eevee_light_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_shadow.bsl.hh, eevee_thickness_lib.bsl.hh, eevee_uniform.bsl.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_matrix_construct.bsl.hh, gpu_shader_math_rotation.bsl.hh, gpu_shader_math_vector_safe.bsl.hh, gpu_shader_ray_utils.bsl.hh, gpu_shader_sampling.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_shadow_tracing.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"shadow_map_trace_init",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_shadow_tracing.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub const SHADOW_TRACING_INVALID_HISTORY:f32=f32::MAX;
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ShadowMapTracingState{pub sample_count:i32,pub step_offset:f32,pub occluder_history:Float2,pub occluder_slope:f32,pub visibility:f32}
pub fn shadow_map_trace_init(sample_count:i32,step_offset:f32)->ShadowMapTracingState{ShadowMapTracingState{sample_count: sample_count.max(1),step_offset,occluder_history:[SHADOW_TRACING_INVALID_HISTORY;2],occluder_slope:SHADOW_TRACING_INVALID_HISTORY,visibility:1.0}}
impl ShadowMapTracingState{pub fn record_occluder(&mut self,depth:f32,slope:f32){self.occluder_history=[depth,self.occluder_history[0]];self.occluder_slope=if slope>=SHADOW_TRACING_INVALID_HISTORY{(std::f32::consts::PI*0.25).tan()}else{slope.max((std::f32::consts::PI*0.25).tan())};}
 pub fn step(&mut self,receiver:f32,occluder:f32){if occluder<receiver{self.visibility-=1.0/self.sample_count as f32;self.record_occluder(occluder,self.occluder_slope);}self.visibility=clamp01(self.visibility);}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ShadowTracingSample{pub depth:f32,pub weight:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ShadowRayDirectional{pub origin:Float3,pub direction:Float3}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ShadowRayPunctual{pub origin:Float3,pub direction:Float3,pub max_distance:f32}
pub fn shadow_pcf_offset(random:Float2,radius:f32)->Float2{let a=random[0]*std::f32::consts::TAU;let r=radius*random[1].max(0.0).sqrt();[a.cos()*r,a.sin()*r]}
pub fn shadow_normal_offset(normal:Float3,light_dir:Float3,texel_radius:f32)->Float3{let cos_t=dot3(norm3(normal),norm3(light_dir)).clamp(-1.0,1.0);let amount=saturate(1.0-cos_t/0.5);scale3(norm3(normal),texel_radius*amount)}
pub fn terminator_offset_amount(cos_theta:f32,cutoff:f32)->f32{if cutoff<=0.0{0.0}else{saturate(1.0-cos_theta/cutoff)}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,557);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
let mut s=shadow_map_trace_init(4,0.5);s.step(1.0,0.5);assert_eq!(s.visibility,0.75);assert_eq!(terminator_offset_amount(0.0,0.5),1.0);
}}
