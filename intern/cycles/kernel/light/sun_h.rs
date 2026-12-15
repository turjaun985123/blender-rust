//! Sun light sample, intersect, eval, uv, tree parameters.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/sun.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/sun.h";
pub const ORIGINAL_LINES: u32 = 122;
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

#[derive(Clone,Copy,Debug)]
pub struct SunLight{pub co:Vec3, // direction toward the sun (normalised)
    pub angle:f32,pub one_minus_cosangle:f32,pub eval_fac:f32,pub pdf:f32,
    pub half_inv_sin_half_angle:f32}
/// Barycentric uv: fac = half_inv_sin_half_angle / len(D-co), projected
/// on inverse-transform axes, returned (v+0.5, -u-v) (verified).
pub fn sun_light_uv(sun:&SunLight,d:Vec3,axis_x:Vec3,axis_y:Vec3)->Vec2{
    let fac=sun.half_inv_sin_half_angle/length(sub(d,sun.co)).max(1e-16);
    let u=dot(d,axis_x)*fac;let v=dot(d,axis_y)*fac;
    [v+0.5,-u-v]}
pub fn sun_light_sample(sun:&SunLight,rand:Vec2,ls:&mut LightSample)->bool{
    let(ng,_,pdf)=sample_uniform_cone(sun.co,sun.one_minus_cosangle,rand);
    ls.ng=ng;ls.p=ng;ls.d=neg(ng);ls.t=f32::MAX;
    ls.eval_fac=sun.eval_fac;ls.pdf=pdf;ls.kind=LightType::Sun;true}
pub fn vector_angle(a:Vec3,b:Vec3)->f32{
    dot(normalize(a),normalize(b)).clamp(-1.0,1.0).acos()}
/// Zero-angle sun never intersects; otherwise ray must lie within the
/// sun disc angle of -co, t = FLT_MAX (verified).
pub fn sun_light_intersect(sun:&SunLight,ray_d:Vec3)->Option<f32>{
    if sun.angle==0.0{return None;}
    if vector_angle(neg(sun.co),ray_d)>sun.angle{return None;}
    Some(f32::MAX)}
pub fn sun_light_eval_from_intersection(sun:&SunLight,ray_d:Vec3)->LightEval{
    if sun.angle==0.0{return LightEval::default();}
    if vector_angle(neg(sun.co),ray_d)>sun.angle{
        return LightEval::default();}
    LightEval{eval_fac:sun.eval_fac,pdf:sun.pdf}}
/// Tree parameters: disk 1 unit away; cos_theta_u=cos(theta_e),
/// distance=(1/cos,1); in volume segments theta_d = t or 1 for distant.
pub fn sun_light_tree_parameters(centroid:Vec3,theta_e:f32,t:f32,
    in_volume_segment:bool)->(f32,Vec2,Vec3,f32){
    let theta_d=if in_volume_segment{
        if t==f32::MAX{1.0}else{t}}else{0.0};
    let cos_u=theta_e.cos();
    (cos_u,[1.0/cos_u,1.0],neg(centroid),theta_d)}
#[cfg(test)]mod tests{use super::*;
 fn sun()->SunLight{SunLight{co:[0.0,0.0,1.0],angle:0.1,
   one_minus_cosangle:1.0-0.1f32.cos(),eval_fac:3.0,pdf:100.0,
   half_inv_sin_half_angle:0.5/(0.05f32).sin()}}
 #[test]fn sample_distant(){let mut ls=LightSample::default();
   assert!(sun_light_sample(&sun(),[0.5,0.5],&mut ls));
   assert_eq!(ls.t,f32::MAX);assert!(ls.pdf>0.0);}
 #[test]fn intersect(){assert_eq!(sun_light_intersect(&sun(),
   [0.0,0.0,-1.0]),Some(f32::MAX));
   assert_eq!(sun_light_intersect(&sun(),[0.0,0.0,1.0]),None);}
 #[test]fn tree(){let(_,dist,_,td)=sun_light_tree_parameters(
   [0.0,0.0,1.0],0.1,f32::MAX,true);
   assert_eq!(td,1.0);assert!(dist[0]>=1.0);}}
