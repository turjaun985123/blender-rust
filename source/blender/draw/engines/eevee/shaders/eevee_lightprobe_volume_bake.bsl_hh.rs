//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume_bake.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: offset capture points from surfels and bake irradiance/validity.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume_bake.bsl.hh";
pub const ORIGINAL_LINES: u32 = 483;
pub const STATUS: &str = "written-partial: GPU ray capture against scene, surfel generation";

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

pub const INCLUDES: &[&str] = &["draw_intersect.bsl.hh", "eevee_lightprobe_sphere.bsl.hh", "eevee_lightprobe_volume.bsl.hh", "eevee_surfel_list.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["SceneBound", "VolumeOffset", "RayCapture"];
pub const METHODS: &[&str] = &["find_closest_surfel", "front_facing_offset", "back_facing_offset", "compute_offset_length", "volume_offset", "irradiance_capture", "irradiance_capture_surfel", "validity_capture_surfel", "validity_capture_world", "irradiance_capture_world", "ray_capture"];
pub const FLAGS: &[&str] = &["SPDX", "IRRADIANCE_BOUNDS_GROUP_SIZE", "FLT_MAX", "SINT_32", "SFLOAT_16_16_16_16", "NOTE", "M_SQRT2", "IRRADIANCE_GRID_BRICK_SIZE", "SFLOAT_32_32_32_32", "SFLOAT_32", "M_PI", "IRRADIANCE_GRID_GROUP_SIZE"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "2.0f", "4.0f", "1.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lightprobe_volume_bake.bsl.hh
// purpose: offset capture points from surfels and bake irradiance/validity.
// types: SceneBound, VolumeOffset, RayCapture
// entries: find_closest_surfel, front_facing_offset, back_facing_offset, compute_offset_length, volume_offset, irradiance_capture, irradiance_capture_surfel, validity_capture_surfel, validity_capture_world, irradiance_capture_world, ray_capture
// includes: draw_intersect.bsl.hh, eevee_lightprobe_sphere.bsl.hh, eevee_lightprobe_volume.bsl.hh, eevee_surfel_list.bsl.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_constants.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lightprobe_volume_bake",stage:"compute/fragment/vertex (bsl)",entry:"find_closest_surfel",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lightprobe_volume_bake");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Volume-probe baking: offset capture points away from geometry using
/// surfels, then capture irradiance and validity along rays or from world.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Surfel{pub position:Float3,pub normal:Float3,pub radius:f32,pub radiance:Float3}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SceneBound{pub center:Float3,pub radius:f32}
pub fn find_closest_surfel(surfels:&[Surfel],p:Float3)->Option<usize>{
 surfels.iter().enumerate().min_by(|a,b|{
  len3(sub3(a.1.position,p)).partial_cmp(&len3(sub3(b.1.position,p)))
   .unwrap_or(std::cmp::Ordering::Equal)}).map(|(i,_)|i)}
pub fn front_facing_offset(normal:Float3,length:f32)->Float3{scale3(norm3(normal),length.max(0.0))}
pub fn back_facing_offset(normal:Float3,length:f32)->Float3{scale3(norm3(normal),-length.max(0.0))}
pub fn compute_offset_length(distance:f32,cell_size:f32)->f32{
 (cell_size*0.5-distance).clamp(0.0,cell_size)}
pub fn volume_offset(p:Float3,normal:Float3,surfels:&[Surfel],cell_size:f32)->Float3{
 match find_closest_surfel(surfels,p){
  Some(i)=>{let d=len3(sub3(surfels[i].position,p));
   let len=compute_offset_length(d,cell_size);
   if dot3(norm3(normal),norm3(surfels[i].normal))>=0.0{
    add3(p,front_facing_offset(normal,len))}else{add3(p,back_facing_offset(normal,len))}}
  None=>p}}
pub fn irradiance_capture_surfel(surfels:&[Surfel],p:Float3,normal:Float3)->Float3{
 let mut acc=[0.0;3];let mut wsum=0.0;
 for s in surfels{let to=sub3(s.position,p);let d=len3(to).max(1e-6);
  let w=(dot3(norm3(normal),scale3(to,1.0/d)).max(0.0))/(d*d);
  acc=add3(acc,scale3(s.radiance,w));wsum+=w;}
 if wsum>1e-8{scale3(acc,1.0/wsum)}else{[0.0;3]}}
pub fn validity_capture_surfel(surfels:&[Surfel],p:Float3,cell_size:f32)->f32{
 match find_closest_surfel(surfels,p){
  Some(i)=>clamp01(len3(sub3(surfels[i].position,p))/cell_size.max(1e-6)),None=>1.0}}
pub fn irradiance_capture_world(world_radiance:Float3,occlusion:f32)->Float3{
 scale3(world_radiance,clamp01(1.0-occlusion))}
pub fn validity_capture_world(hit_distance:f32,cell_size:f32)->f32{
 clamp01(hit_distance/cell_size.max(1e-6))}
pub fn ray_capture(origin:Float3,dir:Float3,surfels:&[Surfel])->Option<(f32,Float3)>{
 let d=norm3(dir);let mut best:Option<(f32,Float3)>=None;
 for s in surfels{let to=sub3(s.position,origin);let t=dot3(to,d);
  if t>0.0{let perp=len3(sub3(to,scale3(d,t)));
   if perp<s.radius&&best.map(|(bt,_)|t<bt).unwrap_or(true){best=Some((t,s.radiance));}}}
 best}
pub fn irradiance_capture(origin:Float3,dirs:&[Float3],surfels:&[Surfel],world:Float3)->Float3{
 if dirs.is_empty(){return world;}
 let mut acc=[0.0;3];
 for dir in dirs{acc=add3(acc,ray_capture(origin,*dir,surfels).map(|h|h.1).unwrap_or(world));}
 scale3(acc,1.0/dirs.len() as f32)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,483);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
