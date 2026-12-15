//! OSLThreadData construction, destruction and move semantics.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/globals.cpp`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/globals.cpp";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: OSL per-thread info/context creation replaced by flags; lifecycle semantics kept";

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

#[derive(Clone,Debug,Default)]
pub struct OslGlobals{pub use_shading:bool,pub use_camera:bool,
    pub has_shading_system:bool}
#[derive(Clone,Debug)]
pub struct OslThreadData{pub has_globals:bool,pub has_shading_system:bool,
    pub thread_index:i32,pub shader_globals_zeroed:bool,
    pub tracedata_linked:bool,pub has_thread_info:bool,
    pub has_context:bool}
impl OslThreadData{
    /// No globals, or neither shading nor camera: empty thread data.
    /// Otherwise zero shader globals, link tracedata, create thread
    /// info and a context with dummy texture thread info.
    pub fn new(globals:Option<&OslGlobals>,thread_index:i32)->Self{
        let mut s=Self{has_globals:globals.is_some(),
            has_shading_system:false,thread_index,
            shader_globals_zeroed:true,tracedata_linked:false,
            has_thread_info:false,has_context:false};
        let Some(g)=globals else{return s;};
        if !(g.use_shading||g.use_camera){return s;}
        s.has_shading_system=g.has_shading_system;
        s.tracedata_linked=true;
        if g.has_shading_system{
            s.has_thread_info=true;s.has_context=true;}
        s}
    /// Destructor: release context, then destroy thread info.
    pub fn release(&mut self){
        self.has_context=false;self.has_thread_info=false;}
    /// Move: destination takes everything and re-links tracedata;
    /// source is zeroed with thread_index -1 and null handles.
    pub fn move_from(other:&mut Self)->Self{
        let moved=Self{has_globals:other.has_globals,
            has_shading_system:other.has_shading_system,
            thread_index:other.thread_index,
            shader_globals_zeroed:other.shader_globals_zeroed,
            tracedata_linked:true,
            has_thread_info:other.has_thread_info,
            has_context:other.has_context};
        other.thread_index=-1;other.has_context=false;
        other.has_thread_info=false;other.tracedata_linked=false;
        other.shader_globals_zeroed=true;
        moved}}
pub const DUMMY_TEXTURE_THREAD_INFO:usize=1; // reinterpret_cast<...>(1)
#[cfg(test)]mod tests{use super::*;
 #[test]fn inactive(){let g=OslGlobals::default();
   let t=OslThreadData::new(Some(&g),3);
   assert!(!t.has_context&&t.thread_index==3);
   assert!(!OslThreadData::new(None,0).has_globals);}
 #[test]fn active_and_move(){let g=OslGlobals{use_shading:true,
     use_camera:false,has_shading_system:true};
   let mut t=OslThreadData::new(Some(&g),2);
   assert!(t.has_context&&t.tracedata_linked);
   let mut m=OslThreadData::move_from(&mut t);
   assert_eq!(t.thread_index,-1);assert!(!t.has_context);
   assert_eq!(m.thread_index,2);m.release();assert!(!m.has_thread_info);}}
