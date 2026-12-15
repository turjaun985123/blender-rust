//! Disk-importance-sampled BSSRDF step.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/subsurface_disk.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/subsurface_disk.h";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial: BVH same-object intersection, integrator-state and guiding plumbing replaced by hit-list stand-in";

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

/// Burley-style profile stand-in: exponential falloff with mean free path
/// `radius` (per channel), normalised so the disk integral is finite.
pub fn bssrdf_eval(radius:Spectrum,r:f32)->Spectrum{
    let mut out=[0.0;3];for i in 0..3{let d=radius[i].max(1e-16);
        out[i]=(-r/d).exp()/(TAU*d*d);}out}
pub fn bssrdf_pdf(radius:Spectrum,disk_r:f32)->f32{
    // Channel-averaged radial pdf of the sampled disk radius.
    let d=(radius[0]+radius[1]+radius[2])/3.0;let d=d.max(1e-16);
    disk_r*(-disk_r/d).exp()/(d*d)}
/// eval/pdf guard exactly as upstream: zero when pdf is not positive.
pub fn subsurface_disk_eval(radius:Spectrum,disk_r:f32,r:f32)->Spectrum{
    let pdf=bssrdf_pdf(radius,disk_r);
    if pdf>0.0{scale(bssrdf_eval(radius,r),1.0/pdf)}else{[0.0;3]}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DiskFrame{pub n:Vec3,pub t:Vec3,pub b:Vec3,
    pub pick_pdf_n:f32,pub pick_pdf_t:f32,pub pick_pdf_b:f32,pub rand_y:f32}
/// Axis choice: normal with prob 1/2, each tangent with prob 1/4; the
/// second random number is remapped into the chosen branch (verified).
pub fn pick_disk_frame(ng:Vec3,rand_y:f32)->DiskFrame{
    let(t,b)=orthonormals(ng);
    if rand_y<0.5{DiskFrame{n:ng,t,b,pick_pdf_n:0.5,pick_pdf_t:0.25,pick_pdf_b:0.25,rand_y:rand_y*2.0}}
    else if rand_y<0.75{DiskFrame{n:t,t:ng,b,pick_pdf_n:0.25,pick_pdf_t:0.5,pick_pdf_b:0.25,rand_y:(rand_y-0.5)*4.0}}
    else{DiskFrame{n:b,t,b:ng,pick_pdf_n:0.25,pick_pdf_t:0.25,pick_pdf_b:0.5,rand_y:(rand_y-0.75)*4.0}}}
/// Sample (disk radius, disk height) from the profile by inversion on the
/// mean radius; height spans the profile extent above the surface.
pub fn bssrdf_sample(radius:Spectrum,u:f32)->(f32,f32){
    let d=((radius[0]+radius[1]+radius[2])/3.0).max(1e-16);
    let r=-d*(1.0-u.clamp(0.0,0.999999)).ln();
    (r,(d*d+r*r).sqrt())}
#[derive(Clone,Copy,Debug)]
pub struct DiskRay{pub origin:Vec3,pub dir:Vec3,pub tmin:f32,pub tmax:f32}
pub fn subsurface_disk_ray(p:Vec3,ng:Vec3,radius:Spectrum,rand:Vec2)->(DiskRay,DiskFrame,f32){
    let f=pick_disk_frame(ng,rand[1]);
    let phi=TAU*f.rand_y;let(disk_r,disk_h)=bssrdf_sample(radius,rand[0]);
    let in_plane=add(scale(f.t,disk_r*phi.cos()),scale(f.b,disk_r*phi.sin()));
    let origin=add(add(p,scale(f.n,disk_h)),in_plane);
    (DiskRay{origin,dir:neg(f.n),tmin:0.0,tmax:2.0*disk_h},f,disk_r)}
/// MIS-style weight of one hit among the three axis pdfs:
/// w = pdf_N / (pdf_N^2+pdf_T^2+pdf_B^2) shape used upstream per hit,
/// here over the three profile pdfs evaluated at the hit distance.
pub fn hit_weight(radius:Spectrum,r:f32)->f32{
    let p=[bssrdf_pdf([radius[0];3],r),bssrdf_pdf([radius[1];3],r),bssrdf_pdf([radius[2];3],r)];
    let denom=p[0]*p[0]+p[1]*p[1]+p[2]*p[2];
    if denom>0.0{p[0]/denom}else{0.0}}
/// Reservoir-pick one hit proportional to weight; `None` if total is zero
/// (upstream terminates the bounce in that case).
pub fn pick_hit(weights:&[f32],u:f32)->Option<usize>{
    let total:f32=weights.iter().sum();if total==0.0{return None;}
    let mut acc=0.0;let target=u*total;
    for(i,w)in weights.iter().enumerate(){acc+=w;if target<acc{return Some(i);}}
    Some(weights.len()-1)}
pub const LCG_SEED_XOR:u32=0x68bc_21eb; // verified hit-subset seed constant
#[cfg(test)]mod tests{use super::*;
 #[test]fn axis_probs(){let f=pick_disk_frame([0.0,0.0,1.0],0.6);
   assert_eq!((f.pick_pdf_n,f.pick_pdf_t,f.pick_pdf_b),(0.25,0.5,0.25));
   assert!((f.rand_y-0.4).abs()<1e-6);}
 #[test]fn eval_finite(){let e=subsurface_disk_eval([0.1;3],0.05,0.05);
   assert!(e[0]>0.0&&e[0].is_finite());}
 #[test]fn pick(){assert_eq!(pick_hit(&[0.0,0.0],0.5),None);
   assert_eq!(pick_hit(&[1.0,3.0],0.9),Some(1));}}
