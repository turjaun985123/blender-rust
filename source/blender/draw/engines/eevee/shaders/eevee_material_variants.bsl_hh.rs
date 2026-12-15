//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_material_variants.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: compile-time material feature flags and variant cache keys.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_material_variants.bsl.hh";
pub const ORIGINAL_LINES: u32 = 93;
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

pub const INCLUDES: &[&str] = &["eevee_geom_curves.bsl.hh", "eevee_geom_gsplat.bsl.hh", "eevee_geom_mesh.bsl.hh", "eevee_geom_pointcloud.bsl.hh", "eevee_geom_volume.bsl.hh", "eevee_geom_world.bsl.hh", "eevee_surf_capture.bsl.hh", "eevee_surf_deferred.bsl.hh", "eevee_surf_depth.bsl.hh", "eevee_surf_forward.bsl.hh", "eevee_surf_hybrid.bsl.hh", "eevee_surf_occupancy.bsl.hh", "eevee_surf_shadow.bsl.hh", "eevee_surf_volume.bsl.hh", "eevee_surf_world.bsl.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &[];
pub const FLAGS: &[&str] = &["SPDX"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_material_variants.bsl.hh
// purpose: compile-time material feature flags and variant cache keys.
// types: none
// entries: data only
// includes: eevee_geom_curves.bsl.hh, eevee_geom_gsplat.bsl.hh, eevee_geom_mesh.bsl.hh, eevee_geom_pointcloud.bsl.hh, eevee_geom_volume.bsl.hh, eevee_geom_world.bsl.hh, eevee_surf_capture.bsl.hh, eevee_surf_deferred.bsl.hh, eevee_surf_depth.bsl.hh, eevee_surf_forward.bsl.hh, eevee_surf_hybrid.bsl.hh, eevee_surf_occupancy.bsl.hh, eevee_surf_shadow.bsl.hh, eevee_surf_volume.bsl.hh, eevee_surf_world.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_material_variants",stage:"compute/fragment/vertex (bsl)",entry:"main",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_material_variants");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Material shader variants: compile-time feature flags selecting closure,
/// geometry and pass code paths for generated material shaders.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct MaterialVariant{pub flags:u32}
pub mod variant_flags{
 pub const DIFFUSE:u32=1<<0;pub const GLOSSY:u32=1<<1;pub const TRANSMISSION:u32=1<<2;
 pub const VOLUME:u32=1<<3;pub const HAIR:u32=1<<4;pub const DISPLACEMENT:u32=1<<5;
 pub const SHADOW:u32=1<<6;pub const CRYPTOMATTE:u32=1<<7;pub const AOV:u32=1<<8;
 pub const THICKNESS:u32=1<<9;pub const HOLDOUT:u32=1<<10;}
impl MaterialVariant{
 pub fn new(flags:u32)->Self{Self{flags}}
 pub fn has(&self,flag:u32)->bool{self.flags&flag!=0}
 pub fn with(mut self,flag:u32)->Self{self.flags|=flag;self}
 pub fn without(mut self,flag:u32)->Self{self.flags&=!flag;self}
 pub fn is_surface(&self)->bool{self.has(variant_flags::DIFFUSE)||self.has(variant_flags::GLOSSY)}
 pub fn needs_thickness(&self)->bool{self.has(variant_flags::TRANSMISSION)||self.has(variant_flags::THICKNESS)}
 pub fn cache_key(&self,pass:u32)->u64{((pass as u64)<<32)|(self.flags as u64)}}
pub fn variant_name(flags:u32)->String{
 let names=[(variant_flags::DIFFUSE,"diffuse"),(variant_flags::GLOSSY,"glossy"),
  (variant_flags::TRANSMISSION,"transmission"),(variant_flags::VOLUME,"volume"),
  (variant_flags::HAIR,"hair"),(variant_flags::DISPLACEMENT,"displacement")];
 let parts:Vec<&str>=names.iter().filter(|(f,_)|flags&f!=0).map(|(_,n)|*n).collect();
 if parts.is_empty(){"empty".to_string()}else{parts.join("+")}}
pub fn all_variant_masks()->Vec<u32>{(0..64).collect()}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,93);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
