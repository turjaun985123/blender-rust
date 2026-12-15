//! Light sample/eval records and sampling utilities.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/common.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/common.h";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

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
pub enum LightType{Point,Distant,Background,Area,Spot,Sun,Triangle}
#[derive(Clone,Copy,Debug)]
pub struct LightSample{pub p:Vec3,pub ng:Vec3,pub t:f32,pub d:Vec3,
    pub pdf:f32,pub pdf_selection:f32,pub eval_fac:f32,pub object:i32,
    pub prim:i32,pub shader:i32,pub group:i32,pub kind:LightType,
    pub emitter_id:i32}
impl Default for LightSample{fn default()->Self{Self{p:[0.0;3],
    ng:[0.0,0.0,1.0],t:f32::MAX,d:[0.0,0.0,1.0],pdf:0.0,pdf_selection:0.0,
    eval_fac:0.0,object:-1,prim:-1,shader:-1,group:0,
    kind:LightType::Point,emitter_id:-1}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightEval{pub eval_fac:f32,pub pdf:f32}

pub fn ellipse_sample(ru:Vec3,rv:Vec3,rand:Vec2)->Vec3{
    let uv=sample_uniform_disk(rand);
    add(scale(ru,uv[0]),scale(rv,uv[1]))}
pub fn rectangle_sample(ru:Vec3,rv:Vec3,rand:Vec2)->Vec3{
    add(scale(ru,2.0*rand[0]-1.0),scale(rv,2.0*rand[1]-1.0))}
pub fn disk_light_sample(n:Vec3,rand:Vec2)->Vec3{
    let(ru,rv)=orthonormals(n);ellipse_sample(ru,rv,rand)}
/// Area-to-solid-angle pdf factor t^2/cos, zero when back-facing.
pub fn light_pdf_area_to_solid_angle(ng:Vec3,i:Vec3,t:f32)->f32{
    let cos_pi=dot(ng,i);
    if cos_pi<=0.0{0.0}else{t*t/cos_pi}}
pub const SHADER_EXCLUDE_DIFFUSE:u32=1;pub const SHADER_EXCLUDE_GLOSSY:u32=2;
pub const SHADER_EXCLUDE_TRANSMIT:u32=4;pub const SHADER_EXCLUDE_CAMERA:u32=8;
pub const SHADER_EXCLUDE_SCATTER:u32=16;
pub const SHADER_EXCLUDE_ANY:u32=31;
pub const VIS_DIFFUSE:u32=1;pub const VIS_GLOSSY:u32=2;
pub const VIS_TRANSMIT:u32=4;pub const VIS_CAMERA:u32=8;
pub const VIS_VOLUME_SCATTER:u32=16;pub const PATH_RAY_REFLECT:u32=1;
/// Visibility of a light shader to a path: glossy exclusion only bites
/// on reflected rays (verified condition structure).
pub fn is_light_shader_visible_to_path(shader_flags:u32,visibility:u32,
                                       path_flag:u32)->bool{
    if shader_flags&SHADER_EXCLUDE_ANY==0{return true;}
    if (shader_flags&SHADER_EXCLUDE_DIFFUSE!=0&&visibility&VIS_DIFFUSE!=0)
        ||(shader_flags&SHADER_EXCLUDE_GLOSSY!=0
            &&visibility&VIS_GLOSSY!=0&&path_flag&PATH_RAY_REFLECT!=0)
        ||(shader_flags&SHADER_EXCLUDE_TRANSMIT!=0&&visibility&VIS_TRANSMIT!=0)
        ||(shader_flags&SHADER_EXCLUDE_CAMERA!=0&&visibility&VIS_CAMERA!=0)
        ||(shader_flags&SHADER_EXCLUDE_SCATTER!=0
            &&visibility&VIS_VOLUME_SCATTER!=0){return false;}
    true}
#[cfg(test)]mod tests{use super::*;
 #[test]fn rect_corners(){assert_eq!(rectangle_sample([1.0,0.0,0.0],
   [0.0,1.0,0.0],[0.0,1.0]),[-1.0,1.0,0.0]);}
 #[test]fn pdf_factor(){assert_eq!(light_pdf_area_to_solid_angle(
   [0.0,0.0,1.0],[0.0,0.0,1.0],2.0),4.0);
   assert_eq!(light_pdf_area_to_solid_angle([0.0,0.0,1.0],
   [0.0,0.0,-1.0],2.0),0.0);}
 #[test]fn visibility(){assert!(is_light_shader_visible_to_path(0,31,1));
   assert!(!is_light_shader_visible_to_path(SHADER_EXCLUDE_GLOSSY,
     VIS_GLOSSY,PATH_RAY_REFLECT));
   assert!(is_light_shader_visible_to_path(SHADER_EXCLUDE_GLOSSY,
     VIS_GLOSSY,0));}}
