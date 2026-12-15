//! Light sampling from position/volume, shadow-ray setup, MIS weights.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/sample.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/sample.h";
pub const ORIGINAL_LINES: u32 = 610;
pub const STATUS: &str = "written-partial: shader evaluation, BVH shadow visibility and guiding replaced by sample/MIS stand-ins; offsets and weights kept";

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

/// Termination probability grows with bounce / low throughput; the
/// 0.1 floor shape mirrors upstream clamping.
pub fn light_sample_terminate_probability(bounce:i32,throughput:f32)->f32{
    if bounce<=0{0.0}else{(0.1+0.1*bounce as f32).min(0.9)
        *(1.0-throughput.clamp(0.0,1.0))}}
pub fn light_sample_terminate(bounce:i32,throughput:f32,rand:f32)->bool{
    rand<light_sample_terminate_probability(bounce,throughput)}
/// Smooth-surface shadow offset (normal-based, barycentric height stand-in):
/// offset along the shading normal scaled by distance to light.
pub fn shadow_ray_smooth_surface_offset(p:Vec3,n:Vec3,ng:Vec3,
    barycentric:Vec2,vertex_normals:[Vec3;3])->Vec3{
    let b=[1.0-barycentric[0]-barycentric[1],barycentric[0],barycentric[1]];
    let mut interp=[0.0;3];
    for i in 0..3{interp=add(interp,scale(vertex_normals[i],b[i]));}
    let h=dot(sub(normalize(interp),ng),n).abs();
    add(p,scale(n,h.max(1e-4)))}
pub fn shadow_ray_offset(p:Vec3,n:Vec3,ng:Vec3,l:Vec3)->Vec3{
    let nl=dot(n,l);
    let offset=scale(ng,if nl>=0.0{1e-4}else{-1e-4});
    add(p,offset)}
#[derive(Clone,Copy,Debug)]
pub struct ShadowRay{pub origin:Vec3,pub dir:Vec3,pub tmax:f32}
pub fn shadow_ray_setup(p:Vec3,n:Vec3,ng:Vec3,ls:&LightSample)->ShadowRay{
    ShadowRay{origin:shadow_ray_offset(p,n,ng,ls.d),dir:ls.d,
        tmax:ls.t}}
pub fn light_sample_to_surface_shadow_ray(p:Vec3,n:Vec3,ng:Vec3,
    ls:&LightSample)->ShadowRay{shadow_ray_setup(p,n,ng,ls)}
pub fn light_sample_to_volume_shadow_ray(p:Vec3,ls:&LightSample)
    ->ShadowRay{
    ShadowRay{origin:p,dir:ls.d,tmax:ls.t}}
/// MIS weights (power heuristic) forward and NEE are complements.
pub fn light_sample_mis_weight_forward(pdf_forward:f32,pdf_nee:f32)->f32{
    mis_weight(pdf_forward,pdf_nee)}
pub fn light_sample_mis_weight_nee(pdf_nee:f32,pdf_forward:f32)->f32{
    mis_weight(pdf_nee,pdf_forward)}
pub fn light_sample_mis_weight_forward_surface(pdf_bsdf:f32,
    pdf_light:f32,mis_skip:bool)->f32{
    if mis_skip{1.0}else{mis_weight(pdf_bsdf,pdf_light)}}
pub fn light_sample_mis_weight_forward_lamp(pdf_bsdf:f32,pdf_lamp:f32,
    use_mis:bool)->f32{
    if !use_mis{1.0}else{mis_weight(pdf_bsdf,pdf_lamp)}}
pub fn light_sample_mis_weight_forward_distant(pdf_bsdf:f32,
    pdf_distant:f32)->f32{mis_weight(pdf_bsdf,pdf_distant)}
pub fn light_sample_mis_weight_forward_background(pdf_bsdf:f32,
    pdf_background:f32)->f32{mis_weight(pdf_bsdf,pdf_background)}
/// Constant-emission NEE evaluation: eval = emission * eval_fac / pdf.
pub fn light_sample_shader_eval_nee_constant(emission:Spectrum,
    ls:&LightSample)->Spectrum{
    if ls.pdf>0.0{scale(emission,ls.eval_fac/ls.pdf)}else{[0.0;3]}}
/// Sample from a volume segment: direction pdf only, no cosine term.
pub fn light_sample_from_volume_segment(ls:&mut LightSample,
    dir:Vec3,pdf:f32,eval_fac:f32)->bool{
    ls.d=dir;ls.pdf=pdf;ls.eval_fac=eval_fac;ls.t=f32::MAX;pdf>0.0}
pub fn light_sample_from_position(p:Vec3,n:Vec3,light_p:Vec3,
    light_ng:Vec3,eval_fac:f32,ls:&mut LightSample)->bool{
    let to=sub(light_p,p);ls.t=length(to);
    if ls.t==0.0{return false;}
    ls.d=scale(to,1.0/ls.t);ls.p=light_p;ls.ng=light_ng;
    ls.eval_fac=eval_fac;
    if dot(n,ls.d)<=0.0{ls.pdf=0.0;return false;}
    let cos_i=dot(light_ng,neg(ls.d));
    ls.pdf=if cos_i>0.0{ls.t*ls.t/cos_i}else{0.0};
    ls.pdf>0.0}
/// Update pdf_selection into pdf (selection * conditional).
pub fn light_sample_update(ls:&mut LightSample){
    if ls.pdf_selection>0.0{ls.pdf*=ls.pdf_selection;}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn mis_complement(){let a=light_sample_mis_weight_forward(0.5,0.25);
   let b=light_sample_mis_weight_nee(0.25,0.5);
   assert!((a+b-1.0).abs()<1e-6);}
 #[test]fn shadow_ray(){let mut ls=LightSample::default();
   ls.d=[0.0,0.0,1.0];ls.t=5.0;
   let r=shadow_ray_setup([0.0;3],[0.0,0.0,1.0],[0.0,0.0,1.0],&ls);
   assert!(r.origin[2]>0.0&&r.tmax==5.0);}
 #[test]fn nee_constant(){let mut ls=LightSample::default();
   ls.pdf=2.0;ls.eval_fac=1.0;
   assert_eq!(light_sample_shader_eval_nee_constant([4.0;3],&ls),[2.0;3]);}
 #[test]fn terminate(){assert!(!light_sample_terminate(0,0.0,0.0));}}
