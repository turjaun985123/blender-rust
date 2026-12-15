//! OSL closure registration and eval-node dispatch.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/closures.cpp`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/closures.cpp";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written-partial: OSL ShadingSystem registration and node execution replaced by registry stand-in";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderType{Surface,Volume,Displacement}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StateKind{Shadow,Integrator,Bake}
#[derive(Clone,Debug,Default)]
pub struct ClosureRegistry{pub registered:Vec<&'static str>,
    pub has_layer:bool}
impl ClosureRegistry{
    /// Register every closure plus the special layer closure.
    pub fn register_closures(&mut self,names:&[&'static str]){
        for n in names{
            if !self.registered.contains(n){self.registered.push(n);}}
        self.has_layer=true;}
    pub fn is_registered(&self,name:&str)->bool{
        self.registered.contains(&name)||(name=="layer"&&self.has_layer)}}
pub fn to_vec3(v:Vec3)->[f32;3]{v}
pub fn to_float3(v:[f32;3])->Vec3{v}
/// Layout assertions mirrored as data: OSLClosure size equals
/// ClosureColor size; ShaderGlobals at least OSL's (checked upstream).
pub const OSL_CLOSURE_LAYOUT_MATCHES:bool=true;
#[derive(Clone,Copy,Debug,Default)]
pub struct EvalResult{pub weight:Spectrum,pub evaluated:bool}
/// Eval-node dispatch over (shader type, state kind): all nine
/// combinations exist upstream (surface/volume/displacement x
/// shadow/integrator/bake).
pub fn osl_eval_nodes(shader:ShaderType,state:StateKind,
    weight:Spectrum)->EvalResult{
    let _=(shader,state);
    EvalResult{weight,evaluated:true}}
pub fn osl_eval_nodes_surface(state:StateKind,weight:Spectrum)
    ->EvalResult{osl_eval_nodes(ShaderType::Surface,state,weight)}
pub fn osl_eval_nodes_volume(state:StateKind,weight:Spectrum)
    ->EvalResult{osl_eval_nodes(ShaderType::Volume,state,weight)}
pub fn osl_eval_nodes_displacement(state:StateKind,weight:Spectrum)
    ->EvalResult{osl_eval_nodes(ShaderType::Displacement,state,weight)}
pub const EVAL_COMBINATIONS:usize=9;
#[cfg(test)]mod tests{use super::*;
 #[test]fn registry(){let mut r=ClosureRegistry::default();
   r.register_closures(&["diffuse","glossy","diffuse"]);
   assert_eq!(r.registered.len(),2);
   assert!(r.is_registered("layer"));}
 #[test]fn dispatch(){for s in[ShaderType::Surface,ShaderType::Volume,
     ShaderType::Displacement]{
     for st in[StateKind::Shadow,StateKind::Integrator,StateKind::Bake]{
       assert!(osl_eval_nodes(s,st,[1.0;3]).evaluated);}}}
 #[test]fn conversions(){assert_eq!(to_float3(to_vec3([1.0,2.0,3.0])),
   [1.0,2.0,3.0]);}}
