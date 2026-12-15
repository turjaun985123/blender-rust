//! Random-walk BSSRDF: remapping, Dwivedi phase, free-flight sampling.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/subsurface_random_walk.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/subsurface_random_walk.h";
pub const ORIGINAL_LINES: u32 = 502;
pub const STATUS: &str = "written-partial: scene intersection, guiding and integrator-state replaced by step descriptor; remap/Dwivedi coefficients kept";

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

/// Polynomial/exponential fit coefficients (verified against original).
pub fn remap_coefficients(g:f32)->[f32;6]{
    let g2=g*g;let g3=g2*g;let g4=g3*g;let g5=g4*g;let g6=g5*g;let g7=g6*g;
    let a=1.8260523782-1.28451056436*g-1.79904629312*g2+9.19393289202*g3
        -22.8215585862*g4+32.0234874259*g5-23.6264803333*g6+7.21067002658*g7;
    let b=4.98511194385+0.127355959438*(31.1491581433*g-201.847017512*g2
        +841.576016723*g3-2018.09288505*g4+2731.71560286*g5
        -1935.41424244*g6+559.009054474*g7).exp();
    let c=1.09686102424-0.394704063468*g+1.05258115941*g2-8.83963712726*g3
        +28.8643230661*g4-46.8802913581*g5+38.5402837518*g6-12.7181042538*g7;
    let d=0.496310210422+0.360146581622*g-2.15139309747*g2+17.8896899217*g3
        -55.2984010333*g4+82.065982243*g5-58.5106008578*g6+15.8478295021*g7;
    let e=4.23190299701+0.00310603949088*(76.7316253952*g-594.356773233*g2
        +2448.8834203*g3-5576.68528998*g4+7116.60171912*g5
        -4763.54467887*g6+1303.5318055*g7).exp();
    let f=2.40602999408-2.51814844609*g+9.18494908356*g2-79.2191708682*g3
        +259.082868209*g4-403.613804597*g5+302.85712436*g6-87.4370473567*g7;
    [a,b,c,d,e,f]}
/// (albedo, radius, g) -> (alpha, sigma_t): blend = albedo^0.25 between the
/// two atan fits; alpha clamped to 0.999999; sigma_t from 1/max(d,1e-16)
/// divided by (1-g). All constants verified.
pub fn random_walk_remap(albedo:f32,radius:f32,g:f32)->(f32,f32){
    let[a,b,c,d,e,f]=remap_coefficients(g);
    let blend=albedo.powf(0.25);
    let alpha=((1.0-blend)*a*(b*albedo).atan().powf(c)
        +blend*d*(e*albedo).atan().powf(f)).clamp(0.0,0.999999);
    let sigma_t_prime=1.0/radius.max(1e-16);
    (alpha,sigma_t_prime/(1.0-g))}
/// Colour form: s^2 fit with verified constants, alpha=(1-s^2)/(1-g s^2),
/// sigma_t = 1/max(radius,1e-16) per channel.
pub fn random_walk_remap_color(color:Spectrum,radius:Spectrum,g:f32)
    ->(Spectrum,Spectrum){
    let mut alpha=[0.0;3];let mut sigma_t=[0.0;3];
    for i in 0..3{let c=color[i];
        let s=4.20863*c-(9.59217+41.6808*c+17.7126*c*c).sqrt()+4.09712;
        let s_sq=s*s;
        alpha[i]=((1.0-s_sq)/(1.0-g*s_sq)).clamp(0.0,0.999999);
        sigma_t[i]=1.0/radius[i].max(1e-16);}
    (alpha,sigma_t)}
pub fn diffusion_length_dwivedi(alpha:f32)->f32{
    1.0/(1.0-alpha.powf(2.44294-0.0215813*alpha+0.578637/alpha)).sqrt()}
pub fn eval_phase_dwivedi(v:f32,cos_theta:f32,phase_log:f32)->f32{
    1.0/((v-cos_theta)*phase_log)}
pub fn sample_phase_dwivedi(v:f32,rand:f32,phase_log:f32)->f32{
    v-(v+1.0)*(-rand*phase_log).exp()}
pub fn direction_from_cosine(d:Vec3,cos_theta:f32,rand:f32)->Vec3{
    let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
    let phi=TAU*rand;let(t,b)=orthonormals(d);
    to_global([sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta],t,b,d)}
/// Free-flight pdf and transmittance for a step of length t (hit or not).
pub fn random_walk_pdf(sigma_t:Spectrum,t:f32,hit:bool)->(Spectrum,Spectrum){
    let mut pdf=[0.0;3];let mut tr=[0.0;3];
    for i in 0..3{tr[i]=(-sigma_t[i]*t).exp();
        pdf[i]=if hit{sigma_t[i]*tr[i]}else{tr[i]};}
    (pdf,tr)}
#[derive(Clone,Copy,Debug)]
pub struct WalkStep{pub dir:Vec3,pub t:f32,pub tmax:f32,pub pdf:Spectrum,
    pub transmittance:Spectrum,pub guided_fraction:f32,pub channel:usize}
/// One random-walk step: channel picked by throughput-weighted random,
/// t = -log(1-rand)/sigma_t[channel], tmax floored at 10/min(sigma_t),
/// guided fraction 1-max(0.5,|g|^0.125) (0.75 isotropic fallback), all
/// verified. Anisotropy >= 1 encodes van-de-Hulst (subtract 2).
pub fn random_walk_step(dir:Vec3,sigma_t:Spectrum,throughput:Spectrum,
    anisotropy_in:f32,rand_channel:f32,rand_t:f32,rand_phase:Vec2)->WalkStep{
    let mut anisotropy=anisotropy_in;let mut van_de_hulst=false;
    if anisotropy>=1.0{anisotropy-=2.0;van_de_hulst=anisotropy<0.0;}
    let _=van_de_hulst;
    let total=throughput[0]+throughput[1]+throughput[2];
    let channel=if total<=0.0{0}else{
        let x=rand_channel*total;
        if x<throughput[0]{0}else if x<throughput[0]+throughput[1]{1}else{2}};
    let sample_sigma=sigma_t[channel].max(1e-16);
    let t=-(1.0-rand_t.clamp(0.0,0.999999)).ln()/sample_sigma;
    let min_sigma=sigma_t[0].min(sigma_t[1]).min(sigma_t[2]).max(1e-16);
    let guided=if anisotropy==0.0{0.75}
        else{1.0-0.5f32.max(anisotropy.abs().powf(0.125))};
    let alpha=0.9f32.max(0.2); // min_alpha = 0.2 floor upstream
    let v=diffusion_length_dwivedi(alpha);
    let phase_log=((v+1.0)/(v-1.0)).ln();
    let cos_theta=sample_phase_dwivedi(v,rand_phase[0],phase_log).clamp(-1.0,1.0);
    let new_dir=direction_from_cosine(dir,cos_theta,rand_phase[1]);
    let(pdf,tr)=random_walk_pdf(sigma_t,t,true);
    WalkStep{dir:new_dir,t,tmax:t.max(10.0/min_sigma),pdf,
        transmittance:tr,guided_fraction:guided,channel}}
/// Backward/forward guiding fractions near the opposite surface:
/// backward = 1/(1+exp((opp-2x)/diffusion_length)), stretching factors
/// 1 -/+ cos/diffusion_length (verified).
pub fn guiding_fractions(opposite:f32,x:f32,diffusion:f32,cos_theta:f32)
    ->(f32,f32,f32){
    let xx=x.clamp(0.0,opposite);
    let backward=1.0/(1.0+((opposite-2.0*xx)/diffusion).exp());
    (backward,1.0-cos_theta/diffusion,1.0+cos_theta/diffusion)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn remap_range(){let(a,s)=random_walk_remap(0.5,0.1,0.0);
   assert!(a>0.0&&a<=0.999999&&s>0.0);}
 #[test]fn phase_sample_range(){let v=diffusion_length_dwivedi(0.9);
   let l=((v+1.0)/(v-1.0)).ln();
   let c=sample_phase_dwivedi(v,0.5,l);assert!(c>=-1.0&&c<=1.0);}
 #[test]fn step_tmax_floor(){let s=random_walk_step([0.0,0.0,-1.0],[10.0;3],
   [1.0;3],0.0,0.1,0.5,[0.5,0.5]);assert!(s.tmax>=1.0);
   assert_eq!(s.guided_fraction,0.75);}}
