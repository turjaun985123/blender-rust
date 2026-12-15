//! OSL camera globals setup and output unpacking.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/camera.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/camera.h";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written-partial: OSL/OptiX camera shader execution replaced by output-array unpacking stand-in";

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

#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderGlobals{pub p:Vec3,pub dpdx:Vec3,pub dpdy:Vec3,
    pub n:Vec3,pub raytype:u32,pub has_sd:bool}
pub const PATH_RAY_VISIBILITY_CAMERA:u32=1;
pub const PATH_RAY_FLAG_NONE:u32=0;
pub fn osl_raytype_pack(visibility:u32,flag:u32)->u32{
    visibility|(flag<<16)}
/// Camera globals: P=sensor, dPdx/dPdy from sensor differentials,
/// N packs the lens randoms, raytype = camera visibility (verified).
pub fn cameradata_to_shaderglobals(sensor:Vec3,dsdx:Vec3,dsdy:Vec3,
    rand_lens:Vec2)->ShaderGlobals{
    ShaderGlobals{p:sensor,dpdx:dsdx,dpdy:dsdy,
        n:[rand_lens[0],rand_lens[1],0.0],
        raytype:osl_raytype_pack(PATH_RAY_VISIBILITY_CAMERA,
                                 PATH_RAY_FLAG_NONE),
        has_sd:true}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct CameraOutput{pub p:Vec3,pub dpdx:Vec3,pub dpdy:Vec3,
    pub d:Vec3,pub dddx:Vec3,pub dddy:Vec3,pub weight:Vec3}
/// Unpack the 21-float output array in upstream order:
/// P, dPdx, dPdy, D, dDdx, dDdy, weight (verified indices).
pub fn unpack_camera_output(output:[f32;21])->CameraOutput{
    let v=|i:usize|[output[i],output[i+1],output[i+2]];
    CameraOutput{p:v(0),dpdx:v(3),dpdy:v(6),d:v(9),dddx:v(12),
        dddy:v(15),weight:v(18)}}
pub fn pack_camera_output(o:&CameraOutput)->[f32;21]{
    let mut out=[0.0;21];
    for(i,vec)in[o.p,o.dpdx,o.dpdy,o.d,o.dddx,o.dddy,o.weight]
        .iter().enumerate(){
        out[i*3]=vec[0];out[i*3+1]=vec[1];out[i*3+2]=vec[2];}
    out}
/// Stand-in evaluation: identity camera (sensor point, -z direction).
pub fn osl_eval_camera(sensor:Vec3,dsdx:Vec3,dsdy:Vec3,rand_lens:Vec2)
    ->CameraOutput{
    let _g=cameradata_to_shaderglobals(sensor,dsdx,dsdy,rand_lens);
    CameraOutput{p:sensor,dpdx:dsdx,dpdy:dsdy,d:[0.0,0.0,-1.0],
        dddx:[0.0;3],dddy:[0.0;3],weight:[1.0;3]}}
pub const NUM_CALLABLE_PROGRAM_GROUPS:u32=2; // OptiX direct-call index base
#[cfg(test)]mod tests{use super::*;
 #[test]fn globals(){let g=cameradata_to_shaderglobals([1.0,2.0,3.0],
   [0.1,0.0,0.0],[0.0,0.1,0.0],[0.25,0.75]);
   assert_eq!(g.n,[0.25,0.75,0.0]);
   assert_eq!(g.raytype,PATH_RAY_VISIBILITY_CAMERA);}
 #[test]fn pack_roundtrip(){let o=osl_eval_camera([0.0;3],[1.0,0.0,0.0],
   [0.0,1.0,0.0],[0.5,0.5]);
   assert_eq!(unpack_camera_output(pack_camera_output(&o)),o);}}
