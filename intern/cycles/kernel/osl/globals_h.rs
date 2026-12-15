//! OSL globals, trace data and per-thread data declarations.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/globals.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/globals.h";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: OSL ShadingSystem/ShaderGroupRef handles replaced by name/id stand-ins";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Spectrum=[f32;3];
pub const PI:f32=std::f32::consts::PI; pub const TAU:f32=std::f32::consts::TAU;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn length(a:Vec3)->f32{len2(a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{a}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn smoothstep(x:f32)->f32{let t=saturate(x);t*t*(3.0-2.0*t)}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let t=normalize(cross(a,n));(t,cross(n,t))}
pub fn to_global(local:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,local[0]),scale(y,local[1])),scale(z,local[2]))}
pub fn sample_uniform_disk(r:Vec2)->Vec2{let rad=r[0].max(0.0).sqrt();let phi=TAU*r[1];[rad*phi.cos(),rad*phi.sin()]}
pub fn sample_cos_hemisphere(n:Vec3,r:Vec2)->(Vec3,f32){let d=sample_uniform_disk(r);let z=(1.0-d[0]*d[0]-d[1]*d[1]).max(0.0).sqrt();let(t,b)=orthonormals(n);(to_global([d[0],d[1],z],t,b,n),z/PI)}
pub fn sample_uniform_sphere(r:Vec2)->Vec3{let z=1.0-2.0*r[0];let phi=TAU*r[1];let s=(1.0-z*z).max(0.0).sqrt();[s*phi.cos(),s*phi.sin(),z]}
pub fn sample_uniform_cone(axis:Vec3,one_minus_cos:f32,r:Vec2)->(Vec3,f32,f32){
 let cos_t=1.0-r[0]*one_minus_cos;let sin_t=(1.0-cos_t*cos_t).max(0.0).sqrt();let phi=TAU*r[1];
 let(t,b)=orthonormals(axis);let d=to_global([sin_t*phi.cos(),sin_t*phi.sin(),cos_t],t,b,axis);
 let pdf=if one_minus_cos>0.0{1.0/(TAU*one_minus_cos)}else{0.0};(d,cos_t,pdf)}
pub fn sin_sqr_to_one_minus_cos(s:f32)->f32{1.0-(1.0-s.clamp(0.0,1.0)).sqrt()}
pub fn pdf_cos_hemisphere(n:Vec3,d:Vec3)->f32{dot(n,d).max(0.0)/PI}
pub fn mis_weight(pdf_a:f32,pdf_b:f32)->f32{let a=pdf_a*pdf_a;let b=pdf_b*pdf_b;if a+b>0.0{a/(a+b)}else{0.0}}

use std::collections::HashMap;
#[derive(Clone,Debug,Default)]
pub struct OslGlobals{pub use_shading:bool,pub use_camera:bool,
    pub has_shading_system:bool,pub has_services:bool,
    pub surface_state:Vec<String>,pub volume_state:Vec<String>,
    pub displacement_state:Vec<String>,pub bump_state:Vec<String>,
    pub background_state:Option<String>,pub camera_state:Option<String>,
    pub object_name_map:HashMap<u64,i32>,pub object_names:Vec<String>}
impl OslGlobals{
    pub fn new()->Self{Self::default()}
    pub fn register_object(&mut self,name:&str,hash:u64)->i32{
        if let Some(&id)=self.object_name_map.get(&hash){return id;}
        let id=self.object_names.len() as i32;
        self.object_names.push(name.to_string());
        self.object_name_map.insert(hash,id);id}
    pub fn object_id(&self,hash:u64)->Option<i32>{
        self.object_name_map.get(&hash).copied()}}
#[derive(Clone,Copy,Debug,Default)]
pub struct TraceRay{pub origin:Vec3,pub dir:Vec3,pub tmin:f32,pub tmax:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct OslTraceData{pub ray:TraceRay,pub hit_t:f32,pub hit_prim:i32,
    pub setup:bool,pub init:bool,pub hit:bool,pub self_hit:bool}
#[derive(Clone,Debug)]
pub struct OslThreadData{pub has_globals:bool,pub has_shading_system:bool,
    pub thread_index:i32,pub shader_globals_zeroed:bool,
    pub tracedata:OslTraceData,pub has_thread_info:bool,
    pub has_context:bool}
impl Default for OslThreadData{fn default()->Self{Self{
    has_globals:false,has_shading_system:false,thread_index:-1,
    shader_globals_zeroed:true,tracedata:OslTraceData::default(),
    has_thread_info:false,has_context:false}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn objects(){let mut g=OslGlobals::new();
   assert!(!g.use_shading&&!g.use_camera);
   assert_eq!(g.register_object("Cube",42),0);
   assert_eq!(g.register_object("Cube",42),0);
   assert_eq!(g.object_id(42),Some(0));}
 #[test]fn thread_default(){let t=OslThreadData::default();
   assert_eq!(t.thread_index,-1);assert!(!t.has_context);}}
