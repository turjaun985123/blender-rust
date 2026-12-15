//! Volume phase closures: merge, eval/sample MIS, entry evaluation.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/volume_shader.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/volume_shader.h";
pub const ORIGINAL_LINES: u32 = 546;
pub const STATUS: &str = "written-partial: SVM/OSL volume node evaluation, motion-blur attribute fetch and guiding replaced by phase-list stand-in";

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
pub enum PhaseKind{Absorption,HenyeyGreenstein,FournierForand,Draine,
    Rayleigh,Anisotropic}
#[derive(Clone,Copy,Debug)]
pub struct PhaseClosure{pub kind:PhaseKind,pub weight:Spectrum,
    pub g:f32,pub alpha:f32,pub sample_weight:f32}
impl PhaseClosure{pub fn new(kind:PhaseKind,weight:Spectrum,g:f32)->Self{
    let sw=(weight[0]+weight[1]+weight[2])/3.0;
    Self{kind,weight,g,alpha:0.0,sample_weight:sw.abs()}}}
pub const MAX_VOLUME_CLOSURE:usize=8;
#[derive(Clone,Debug,Default)]
pub struct VolumeShader{pub phases:Vec<PhaseClosure>,
    pub absorption:Spectrum,pub emission:Spectrum}
/// Merge duplicate scatter closures (same kind+g) and cap the count,
/// mirroring merge-closures + MAX_VOLUME_CLOSURE guard.
pub fn volume_shader_merge_closures(v:&mut VolumeShader){
    let mut out:Vec<PhaseClosure>=Vec::new();
    for p in v.phases.drain(..){
        if p.kind==PhaseKind::Absorption{
            v.absorption=add(v.absorption,p.weight);continue;}
        if let Some(q)=out.iter_mut().find(|q|q.kind==p.kind
            &&(q.g-p.g).abs()<1e-6){
            q.weight=add(q.weight,p.weight);
            q.sample_weight+=p.sample_weight;}
        else if out.len()<MAX_VOLUME_CLOSURE{out.push(p);}}
    v.phases=out;}
pub fn phase_pdf(p:&PhaseClosure,cos_theta:f32)->f32{
    match p.kind{
        PhaseKind::HenyeyGreenstein|PhaseKind::Anisotropic=>{
            let g=p.g.clamp(-0.999,0.999);
            let d=1.0+g*g-2.0*g*cos_theta;
            (1.0-g*g)/(4.0*PI*d*d.sqrt())},
        PhaseKind::Rayleigh=>3.0*(1.0+cos_theta*cos_theta)/(16.0*PI),
        PhaseKind::Draine=>{
            let g=p.g.clamp(-0.999,0.999);let a=p.alpha;
            let d=1.0+g*g-2.0*g*cos_theta;
            (1.0-g*g)*(1.0+a*cos_theta*cos_theta)
                /(4.0*PI*(1.0+a*(1.0+2.0*g*g)/3.0)*d*d.sqrt())},
        PhaseKind::FournierForand=>{
            // Forward-peaked stand-in with same normalisation shape.
            let g=p.g.clamp(0.0,0.999);let d=1.0+g*g-2.0*g*cos_theta;
            (1.0-g*g)/(4.0*PI*d*d.sqrt())},
        PhaseKind::Absorption=>0.0}}
/// Phase eval + MIS pdf over all scatter closures.
pub fn volume_shader_phase_eval(v:&VolumeShader,wo:Vec3,wi:Vec3,
    use_mis:bool)->(Spectrum,f32){
    let cos_theta=dot(wo,wi).clamp(-1.0,1.0);
    let mut eval=[0.0;3];let mut pdf=0.0;let mut wsum=0.0;
    for p in &v.phases{let pp=phase_pdf(p,cos_theta);
        eval=add(eval,scale(p.weight,pp));
        if use_mis{pdf+=p.sample_weight*pp;wsum+=p.sample_weight;}}
    if wsum>0.0{pdf/=wsum;}
    (eval,pdf)}
/// Sample a phase closure and direction (HG inversion; Rayleigh via
/// rejection-free cubic stand-in using cosine remap).
pub fn volume_shader_phase_sample(v:&VolumeShader,wo:Vec3,rand:Vec2,
    rand_closure:f32)->Option<(usize,Vec3,f32,Spectrum)>{
    let total:f32=v.phases.iter().map(|p|p.sample_weight).sum();
    if total<=0.0{return None;}
    let mut acc=0.0;let mut idx=v.phases.len()-1;
    for(i,p)in v.phases.iter().enumerate(){
        acc+=p.sample_weight/total;
        if rand_closure<acc{idx=i;break;}}
    let p=&v.phases[idx];
    let cos_theta=match p.kind{
        PhaseKind::Rayleigh=>{let u=2.0*rand[0]-1.0;
            // Invert CDF of 3(1+c^2)/16pi approximately via Cardano form.
            let q=2.0*u;let disc=(q*q+1.0).sqrt();
            ((q+disc).cbrt()+(q-disc).cbrt()).clamp(-1.0,1.0)},
        _=>{let g=p.g.clamp(-0.999,0.999);
            if g.abs()<1e-3{1.0-2.0*rand[0]}
            else{let s=(1.0-g*g)/(1.0-g+2.0*g*rand[0]);
                ((1.0+g*g-s*s)/(2.0*g)).clamp(-1.0,1.0)}}};
    let sin_theta=(1.0-cos_theta*cos_theta).max(0.0).sqrt();
    let phi=TAU*rand[1];let(t,b)=orthonormals(wo);
    let wi=to_global([sin_theta*phi.cos(),sin_theta*phi.sin(),cos_theta],t,b,wo);
    let pdf=phase_pdf(p,cos_theta);
    Some((idx,wi,pdf,scale(p.weight,pdf)))}
/// Extinction = absorption + total scatter weight.
pub fn volume_extinction(v:&VolumeShader)->Spectrum{
    let mut e=v.absorption;
    for p in &v.phases{e=add(e,p.weight);}e}
/// Entry evaluation succeeds when the stack entry has a shader and the
/// evaluated extinction/emission is non-trivial.
pub fn volume_shader_eval_entry(v:&VolumeShader,shader:i32)->bool{
    shader>=0&&(length(volume_extinction(v))>0.0||length(v.emission)>0.0)}
/// Motion-blur offset: position shifted by velocity * (time-0.5).
pub fn volume_motion_offset(p:Vec3,velocity:Vec3,time:f32)->Vec3{
    add(p,scale(velocity,time-0.5))}
#[cfg(test)]mod tests{use super::*;
 fn v()->VolumeShader{let mut s=VolumeShader::default();
   s.phases=vec![PhaseClosure::new(PhaseKind::HenyeyGreenstein,[0.5;3],0.0),
     PhaseClosure::new(PhaseKind::Absorption,[0.1;3],0.0)];
   volume_shader_merge_closures(&mut s);s}
 #[test]fn isotropic_pdf(){let(e,p)=volume_shader_phase_eval(&v(),
   [0.0,0.0,1.0],[0.0,0.0,1.0],true);
   assert!((p-1.0/(4.0*PI)).abs()<1e-6&&e[0]>0.0);}
 #[test]fn sample(){let s=volume_shader_phase_sample(&v(),
   [0.0,0.0,1.0],[0.5,0.5],0.5).unwrap();
   assert!((length(s.1)-1.0).abs()<1e-5);}
 #[test]fn extinction(){assert!((volume_extinction(&v())[0]-0.6).abs()<1e-6);}}
