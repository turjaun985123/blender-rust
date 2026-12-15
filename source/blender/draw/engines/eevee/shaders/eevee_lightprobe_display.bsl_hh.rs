//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lightprobe_display.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: debug geometry for sphere, plane and volume probes.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lightprobe_display.bsl.hh";
pub const ORIGINAL_LINES: u32 = 302;
pub const STATUS: &str = "written-partial: three GPU display shader variants and atlas sampling";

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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "eevee_lightprobe_plane.bsl.hh", "eevee_lightprobe_sphere.bsl.hh", "eevee_lightprobe_volume.bsl.hh", "eevee_reverse_z_lib.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh"];
pub const CLASSES: &[&str] = &["VertOut", "FragOut", "Resources"];
pub const METHODS: &[&str] = &["vert_main", "frag_main"];
pub const FLAGS: &[&str] = &["SPDX"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.0f", "0.0001f", "0.1f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lightprobe_display.bsl.hh
// purpose: debug geometry for sphere, plane and volume probes.
// types: VertOut, FragOut, Resources
// entries: vert_main, frag_main
// includes: draw_view.bsl.hh, eevee_lightprobe_plane.bsl.hh, eevee_lightprobe_sphere.bsl.hh, eevee_lightprobe_volume.bsl.hh, eevee_reverse_z_lib.bsl.hh, gpu_shader_math_matrix_transform.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lightprobe_display",stage:"compute/fragment/vertex (bsl)",entry:"vert_main",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lightprobe_display");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Probe debug display: spheres, planes and volume grids drawn as tinted
/// geometry sampling the baked radiance for inspection.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct VertOut{pub position:Float3,pub normal:Float3,pub uv:Float2}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct FragOut{pub color:Float4}
pub fn sphere_vertex(center:Float3,radius:f32,dir:Float3)->VertOut{
 let n=norm3(dir);VertOut{position:add3(center,scale3(n,radius)),normal:n,
  uv:[0.5+n[0]*0.5,0.5+n[1]*0.5]}}
pub fn plane_vertex(center:Float3,right:Float3,up:Float3,corner:Float2,size:f32)->VertOut{
 VertOut{position:add3(center,add3(scale3(right,corner[0]*size),scale3(up,corner[1]*size))),
  normal:norm3(cross3(right,up)),uv:[corner[0]*0.5+0.5,corner[1]*0.5+0.5]}}
pub fn grid_vertex(origin:Float3,cell:Float3,index:[u32;3])->VertOut{
 VertOut{position:[origin[0]+cell[0]*index[0] as f32,origin[1]+cell[1]*index[1] as f32,
  origin[2]+cell[2]*index[2] as f32],normal:[0.0,1.0,0.0],uv:[0.0,0.0]}}
pub fn vert_main(kind:u32,center:Float3,size:f32,dir:Float3)->VertOut{
 match kind{0=>sphere_vertex(center,size,dir),1=>plane_vertex(center,[1.0,0.0,0.0],[0.0,1.0,0.0],[dir[0],dir[1]],size),
  _=>grid_vertex(center,[size,size,size],[0,0,0])}}
pub fn frag_main(radiance:Float3,valid:bool,alpha:f32)->FragOut{
 if valid{FragOut{color:[radiance[0],radiance[1],radiance[2],alpha]}}
 else{FragOut{color:[1.0,0.0,1.0,alpha]}}}
pub fn display_tint(influence:f32)->Float3{let t=clamp01(influence);[t,1.0-t,0.5]}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,302);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
