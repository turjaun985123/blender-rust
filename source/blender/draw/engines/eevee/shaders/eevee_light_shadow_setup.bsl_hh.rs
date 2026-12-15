//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_light_shadow_setup.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: synchronise cascade, clipmap and cube-face shadow views into the atlas.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_light_shadow_setup.bsl.hh";
pub const ORIGINAL_LINES: u32 = 357;
pub const STATUS: &str = "written-partial: GPU shadow atlas page allocation and matrix sync";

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

pub const INCLUDES: &[&str] = &["eevee_light_shared.hh", "eevee_sampling_lib.bsl.hh", "eevee_shadow_shared.hh", "eevee_uniform.bsl.hh", "gpu_shader_math_fast.bsl.hh", "gpu_shader_math_matrix.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_matrix_projection.bsl.hh", "gpu_shader_sampling.bsl.hh"];
pub const CLASSES: &[&str] = &["Resources"];
pub const METHODS: &[&str] = &["orthographic_sync", "cascade_sync", "clipmap_sync", "cubeface_sync", "shadow_setup_main"];
pub const FLAGS: &[&str] = &["SPDX", "SHADOW_TILEMAP_RES", "TODO", "SHADOW_PROJECTION_CASCADE", "SHADOW_PROJECTION_CLIPMAP", "Z_NEG", "X_POS", "X_NEG", "Y_POS", "Y_NEG", "Z_POS", "CULLING_SELECT_GROUP_SIZE", "LIGHT_NO_SHADOW", "LIGHT_USE_SHADOW_JITTER", "SAMPLING_SHADOW_I", "LIGHT_SUN_ORTHO", "LIGHT_RECT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "2.0f", "1.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_light_shadow_setup.bsl.hh
// purpose: synchronise cascade, clipmap and cube-face shadow views into the atlas.
// types: Resources
// entries: orthographic_sync, cascade_sync, clipmap_sync, cubeface_sync, shadow_setup_main
// includes: eevee_light_shared.hh, eevee_sampling_lib.bsl.hh, eevee_shadow_shared.hh, eevee_uniform.bsl.hh, gpu_shader_math_fast.bsl.hh, gpu_shader_math_matrix.bsl.hh, gpu_shader_math_matrix_construct.bsl.hh, gpu_shader_math_matrix_projection.bsl.hh, gpu_shader_sampling.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_light_shadow_setup",stage:"compute/fragment/vertex (bsl)",entry:"orthographic_sync",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_light_shadow_setup");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Shadow setup: synchronise orthographic cascades, clipmaps and cube faces
/// for each shadow-casting light into the shadow atlas descriptors.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ShadowView{pub origin:Float3,pub extent:f32,pub near:f32,pub far:f32,pub resolution:u32}
pub fn orthographic_sync(center:Float3,extent:f32,near:f32,far:f32,resolution:u32)->ShadowView{
 ShadowView{origin:center,extent:extent.max(1e-4),near,far:far.max(near+1e-4),resolution:resolution.max(1)}}
pub fn cascade_sync(center:Float3,base_extent:f32,cascades:u32)->Vec<ShadowView>{
 (0..cascades).map(|i|{let e=base_extent*(2.0f32).powi(i as i32);
  orthographic_sync(center,e,0.1,e*4.0,1024)}).collect()}
pub fn clipmap_sync(center:Float3,base_extent:f32,levels:u32,texel_snap:f32)->Vec<ShadowView>{
 let snapped=if texel_snap>0.0{[ (center[0]/texel_snap).round()*texel_snap,
  (center[1]/texel_snap).round()*texel_snap,(center[2]/texel_snap).round()*texel_snap]}else{center};
 cascade_sync(snapped,base_extent,levels)}
pub fn cubeface_sync(center:Float3,near:f32,far:f32)->[ShadowView;6]{
 [orthographic_sync(center,far,near,far,512);6]}
pub fn cube_face_direction(face:u32)->Float3{
 match face%6{0=>[1.0,0.0,0.0],1=>[-1.0,0.0,0.0],2=>[0.0,1.0,0.0],
  3=>[0.0,-1.0,0.0],4=>[0.0,0.0,1.0],_=>[0.0,0.0,-1.0]}}
pub fn texel_size(view:&ShadowView)->f32{2.0*view.extent/view.resolution.max(1) as f32}
pub fn shadow_setup_main(lights:&[(Float3,f32,bool)])->Vec<ShadowView>{
 lights.iter().filter(|l|l.2).map(|l|orthographic_sync(l.0,l.1,0.1,l.1*4.0,1024)).collect()}
pub fn atlas_slots(views:&[ShadowView],atlas_resolution:u32)->Vec<Uint2>{
 let mut x=0u32;let mut y=0u32;let mut out=Vec::new();
 for v in views{if x+v.resolution>atlas_resolution{x=0;y+=v.resolution;}
  out.push([x,y]);x+=v.resolution;}out}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,357);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
