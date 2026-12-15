//! Subsurface entry bounce and bounce setup.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/subsurface.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/subsurface.h";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: integrator-state, volume-stack update and path-next plumbing replaced by bounce descriptor";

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
pub enum BssrdfKind{Burley,RandomWalk,RandomWalkSkin}
#[derive(Clone,Copy,Debug)]
pub struct Bssrdf{pub kind:BssrdfKind,pub n:Vec3,pub alpha:f32,pub ior:f32,
    pub radius:Spectrum,pub albedo:Spectrum,pub anisotropy:f32}
/// GGX VNDF sample (Heitz) in local space, alpha_x = alpha_y = alpha.
pub fn ggx_sample_vndf(wi:Vec3,alpha:f32,rand:Vec2)->Vec3{
    let v=normalize([alpha*wi[0],alpha*wi[1],wi[2]]);
    let lensq=v[0]*v[0]+v[1]*v[1];
    let t1=if lensq>0.0{scale([-v[1],v[0],0.0],1.0/lensq.sqrt())}else{[1.0,0.0,0.0]};
    let t2=cross(v,t1);
    let r=rand[0].max(0.0).sqrt();let phi=TAU*rand[1];
    let mut p1=r*phi.cos();let mut p2=r*phi.sin();
    let s=0.5*(1.0+v[2]);p2=(1.0-s)*(1.0-p1*p1).max(0.0).sqrt()+s*p2;
    let nh=add(add(scale(t1,p1),scale(t2,p2)),
               scale(v,(1.0-p1*p1-p2*p2).max(0.0).sqrt()));
    normalize([alpha*nh[0],alpha*nh[1],nh[2].max(0.0)])}
/// Entry direction into the material. Skin random walk takes a diffuse
/// entry with probability 1/2 (rand remapped x2 / 2(x-1/2), verified);
/// otherwise refract through a GGX microfacet with neta = 1/ior and the
/// 1e-7 floor on the refracted cosine term.
pub fn subsurface_entry_bounce(b:&Bssrdf,wi:Vec3,mut rand:Vec2)->Option<Vec3>{
    if b.kind==BssrdfKind::RandomWalkSkin{
        if rand[0]<0.5{rand[0]*=2.0;
            return Some(sample_cos_hemisphere(neg(b.n),rand).0);}
        rand[0]=2.0*(rand[0]-0.5);}
    let cos_ni=dot(b.n,wi);if cos_ni<=0.0{return None;}
    let(x,y)=orthonormals(b.n);
    let local_i=[dot(x,wi),dot(y,wi),cos_ni];
    let local_h=ggx_sample_vndf(local_i,b.alpha,rand);
    let h=to_global(local_h,x,y,b.n);
    let cos_hi=dot(h,wi);let neta=1.0/b.ior;
    let arg=1.0-neta*neta*(1.0-cos_hi*cos_hi);
    let dnp=arg.max(0.0).sqrt().max(1e-7);
    let nk=neta*cos_hi-dnp;
    Some(add(scale(wi,-neta),scale(h,nk)))}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BounceLabel{None,Disk,RandomWalk}
#[derive(Clone,Copy,Debug)]
pub struct BounceSetup{pub label:BounceLabel,pub ray_dir:Vec3,pub normal:Vec3,
    pub tmin:f32,pub tmax:f32,pub weight:Spectrum,pub backfacing:bool,
    pub anisotropy:f32}
/// Bounce classification: Burley goes to the disk kernel with the geometric
/// normal; random walk refracts in (failure or exiting direction gives
/// LABEL_NONE) and stores anisotropy + 2 encoding used upstream for the
/// van-de-Hulst flag when anisotropy was shifted.
pub fn subsurface_bounce(b:&Bssrdf,wi:Vec3,ng:Vec3,rand:Vec2,
                         weight:Spectrum,backfacing:bool)->BounceSetup{
    let base=BounceSetup{label:BounceLabel::None,ray_dir:neg(wi),normal:b.n,
        tmin:0.0,tmax:f32::MAX,weight,backfacing,anisotropy:b.anisotropy};
    match b.kind{
        BssrdfKind::Burley=>BounceSetup{label:BounceLabel::Disk,normal:ng,..base},
        _=>match subsurface_entry_bounce(b,wi,rand){
            Some(wo)if dot(ng,wo)<0.0=>BounceSetup{
                label:BounceLabel::RandomWalk,ray_dir:wo,
                anisotropy:b.anisotropy+2.0,..base},
            _=>base}}}
/// After a random-walk exit the ray origin is pushed past the surface by
/// twice the travelled distance along the exit direction (verified 2x).
pub fn exit_ray_origin(p:Vec3,d:Vec3,tmax:f32)->Vec3{add(p,scale(d,tmax*2.0))}
#[cfg(test)]mod tests{use super::*;
 fn b(kind:BssrdfKind)->Bssrdf{Bssrdf{kind,n:[0.0,0.0,1.0],alpha:0.1,ior:1.4,
   radius:[0.1;3],albedo:[0.8;3],anisotropy:0.0}}
 #[test]fn refracts_inward(){let wo=subsurface_entry_bounce(&b(BssrdfKind::RandomWalk),
   [0.0,0.0,1.0],[0.5,0.5]).unwrap();assert!(wo[2]<0.0);}
 #[test]fn backface_none(){assert!(subsurface_entry_bounce(&b(BssrdfKind::RandomWalk),
   [0.0,0.0,-1.0],[0.5,0.5]).is_none());}
 #[test]fn burley_disk(){let s=subsurface_bounce(&b(BssrdfKind::Burley),
   [0.0,0.0,1.0],[0.0,0.0,1.0],[0.5,0.5],[1.0;3],false);
   assert_eq!(s.label,BounceLabel::Disk);}}
