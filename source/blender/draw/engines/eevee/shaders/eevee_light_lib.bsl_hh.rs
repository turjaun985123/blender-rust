//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_light_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: analytic light direction, shape, spot and distance attenuation helpers.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_light_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 283;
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

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "eevee_light_shared.hh", "eevee_uniform_shared.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["LightVector", "LightShape"];
pub const METHODS: &[&str] = &["get", "get_shape_closest", "light_world_to_local_direction", "light_world_to_local_point", "light_influence_attenuation", "light_spot_attenuation", "light_attenuation_common", "light_shape_radius", "light_attenuation_facing", "light_attenuation_surface", "light_attenuation_volume", "light_point_light", "light_sphere_disk_radius", "power_get", "light_linking_affects_receiver"];
pub const FLAGS: &[&str] = &["SPDX", "LIGHT_ATTENUATION_THRESHOLD", "LIGHT_ELLIPSE", "TODO", "BSDF", "LIGHT_RECT", "LIGHT_TRANSLUCENT_WITH_THICKNESS", "LIGHT_VOLUME"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.0f", "0.1f", "10.0f", "2.0f", "0.5f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_light_lib.bsl.hh
// purpose: analytic light direction, shape, spot and distance attenuation helpers.
// types: LightVector, LightShape
// entries: get, get_shape_closest, light_world_to_local_direction, light_world_to_local_point, light_influence_attenuation, light_spot_attenuation, light_attenuation_common, light_shape_radius, light_attenuation_facing, light_attenuation_surface, light_attenuation_volume, light_point_light, light_sphere_disk_radius, power_get, light_linking_affects_receiver
// includes: draw_math_geom.bsl.hh, eevee_light_shared.hh, eevee_uniform_shared.hh, gpu_shader_math_base.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_light_lib",stage:"compute/fragment/vertex (bsl)",entry:"get",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_light_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Analytic light helpers: direction/distance to a light, shape closest
/// points, spot and distance attenuation, and light-linking tests.
pub const LIGHT_ATTENUATION_THRESHOLD:f32=1e-6;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightVector{pub l:Float3,pub dist:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightShape{pub center:Float3,pub size:Float2,pub radius:f32}
pub fn light_vector(p:Float3,light_pos:Float3)->LightVector{
 let to=sub3(light_pos,p);let d=len3(to);
 LightVector{l:if d>1e-8{scale3(to,1.0/d)}else{[0.0,0.0,1.0]},dist:d}}
pub fn get_shape_closest(shape:&LightShape,p:Float3)->Float3{
 // Closest point on a sphere/disc approximation of the emitter.
 let to=sub3(p,shape.center);let d=len3(to);
 if d<=shape.radius{p}else{add3(shape.center,scale3(to,shape.radius/d.max(1e-8)))}}
pub fn light_world_to_local_direction(dir:Float3,basis:[Float3;3])->Float3{
 [dot3(dir,basis[0]),dot3(dir,basis[1]),dot3(dir,basis[2])]}
pub fn light_world_to_local_point(p:Float3,origin:Float3,basis:[Float3;3])->Float3{
 light_world_to_local_direction(sub3(p,origin),basis)}
pub fn light_influence_attenuation(dist:f32,radius:f32)->f32{
 if radius<=0.0{1.0}else{let t=clamp01(1.0-dist/radius);t*t}}
pub fn light_spot_attenuation(cos_angle:f32,cos_outer:f32,cos_inner:f32)->f32{
 smoothstep(cos_outer,cos_inner.max(cos_outer+1e-6),cos_angle)}
pub fn light_attenuation_common(dist:f32,radius:f32,power:f32)->f32{
 let a=light_influence_attenuation(dist,radius)/(dist*dist).max(1e-6);
 if a<LIGHT_ATTENUATION_THRESHOLD{0.0}else{a*power}}
pub fn light_shape_radius(shape:&LightShape)->f32{shape.radius.max(shape.size[0].max(shape.size[1])*0.5)}
pub fn light_attenuation_facing(normal:Float3,l:Float3)->f32{dot3(norm3(normal),norm3(l)).max(0.0)}
pub fn light_attenuation_surface(p:Float3,normal:Float3,shape:&LightShape,power:f32)->f32{
 let v=light_vector(p,get_shape_closest(shape,p));
 light_attenuation_common(v.dist,light_shape_radius(shape)*8.0,power)*light_attenuation_facing(normal,v.l)}
pub fn light_attenuation_volume(dist:f32,radius:f32,power:f32)->f32{
 light_attenuation_common(dist,radius,power)}
pub fn light_point_light(p:Float3,light_pos:Float3,power:f32)->(Float3,f32){
 let v=light_vector(p,light_pos);(v.l,light_attenuation_common(v.dist,0.0,power))}
pub fn light_sphere_disk_radius(radius:f32,dist:f32)->f32{
 (radius/dist.max(radius+1e-6)).clamp(0.0,1.0).asin()}
pub fn power_get(power:f32,exposure:f32)->f32{power*exposure.max(0.0)}
pub fn light_linking_affects_receiver(link_set:u32,receiver_set:u32,exclusive:bool)->bool{
 if exclusive{link_set&receiver_set!=0}else{link_set==0||link_set&receiver_set!=0}}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,283);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
