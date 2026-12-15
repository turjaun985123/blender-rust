//! OSL closure setup: mapping OSL closures to Cycles closure descriptors.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/closures_setup.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/closures_setup.h";
pub const ORIGINAL_LINES: u32 = 1406;
pub const STATUS: &str = "written-partial: per-closure Cycles closure allocation replaced by generic setup descriptor per closure kind";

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
pub enum SetupCategory{Bsdf,Bssrdf,Emission,Background,Holdout,
    Volume,Hair,Transparent}
#[derive(Clone,Copy,Debug)]
pub struct ClosureSetup{pub lower:&'static str,pub category:SetupCategory,
    pub label:&'static str}
/// One setup entry per osl_closure_*_setup function, in original order.
pub const SETUPS:&[ClosureSetup]=&[
    ClosureSetup{lower:"diffuse",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"oren_nayar",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"oren_nayar_diffuse_bsdf",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"burley_diffuse_bsdf",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"translucent",category:SetupCategory::Bsdf,label:"translucent"},
    ClosureSetup{lower:"translucent_bsdf",category:SetupCategory::Bsdf,label:"translucent"},
    ClosureSetup{lower:"reflection",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"refraction",category:SetupCategory::Bsdf,label:"transmission"},
    ClosureSetup{lower:"transparent",category:SetupCategory::Transparent,label:"transparent"},
    ClosureSetup{lower:"transparent_bsdf",category:SetupCategory::Transparent,label:"transparent"},
    ClosureSetup{lower:"ray_portal_bsdf",category:SetupCategory::Transparent,label:"transparent"},
    ClosureSetup{lower:"coat_bsdf",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"dielectric_bsdf",category:SetupCategory::Bsdf,label:"glass"},
    ClosureSetup{lower:"conductor_bsdf",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"generalized_schlick_bsdf",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"thin_glass",category:SetupCategory::Bsdf,label:"glass"},
    ClosureSetup{lower:"thin_subsurface",category:SetupCategory::Bssrdf,label:"diffuse"},
    ClosureSetup{lower:"microfacet",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"microfacet_f82_tint",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"microfacet_multi_ggx_glass",category:SetupCategory::Bsdf,label:"glass"},
    ClosureSetup{lower:"microfacet_multi_ggx_aniso",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"ashikhmin_velvet",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"sheen_bsdf",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"diffuse_toon",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"glossy_toon",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"emission",category:SetupCategory::Emission,label:"emission"},
    ClosureSetup{lower:"background",category:SetupCategory::Background,label:"background"},
    ClosureSetup{lower:"uniform_edf",category:SetupCategory::Emission,label:"emission"},
    ClosureSetup{lower:"holdout",category:SetupCategory::Holdout,label:"holdout"},
    ClosureSetup{lower:"diffuse_ramp",category:SetupCategory::Bsdf,label:"diffuse"},
    ClosureSetup{lower:"phong_ramp",category:SetupCategory::Bsdf,label:"glossy"},
    ClosureSetup{lower:"bssrdf",category:SetupCategory::Bssrdf,label:"diffuse"},
    ClosureSetup{lower:"subsurface_bssrdf",category:SetupCategory::Bssrdf,label:"diffuse"},
    ClosureSetup{lower:"hair_reflection",category:SetupCategory::Hair,label:"glossy"},
    ClosureSetup{lower:"hair_transmission",category:SetupCategory::Hair,label:"transmission"},
    ClosureSetup{lower:"hair_chiang",category:SetupCategory::Hair,label:"glossy"},
    ClosureSetup{lower:"hair_huang",category:SetupCategory::Hair,label:"glossy"},
    ClosureSetup{lower:"absorption",category:SetupCategory::Volume,label:"volume"},
    ClosureSetup{lower:"henyey_greenstein",category:SetupCategory::Volume,label:"volume_scatter"},
    ClosureSetup{lower:"fournier_forand",category:SetupCategory::Volume,label:"volume_scatter"},
    ClosureSetup{lower:"draine",category:SetupCategory::Volume,label:"volume_scatter"},
    ClosureSetup{lower:"rayleigh",category:SetupCategory::Volume,label:"volume_scatter"},
    ClosureSetup{lower:"anisotropic_vdf",category:SetupCategory::Volume,label:"volume_scatter"},
];
pub fn find_setup(lower:&str)->Option<&'static ClosureSetup>{
    SETUPS.iter().find(|s|s.lower==lower)}
#[derive(Clone,Copy,Debug)]
pub struct SetupInput{pub weight:Spectrum,pub n:Vec3,pub roughness:f32,
    pub ior:f32,pub alpha:f32}
#[derive(Clone,Copy,Debug)]
pub struct SetupOutput{pub category:SetupCategory,pub weight:Spectrum,
    pub n:Vec3,pub roughness:f32,pub ior:f32,pub singular:bool,
    pub skipped:bool}
/// Skip rule: zero weight or excluded category skips setup; layer albedo
/// starts at zero and accumulates (osl_zero_albedo / skip helpers).
pub fn osl_closure_skip(weight:Spectrum,excluded:bool)->bool{
    excluded||length(weight)==0.0}
pub fn osl_zero_albedo()->Vec3{[0.0;3]}
/// Generic setup: sanitise roughness/ior/alpha into kernel ranges;
/// near-zero alpha marks the closure singular (LABEL_SINGULAR rule).
pub fn osl_closure_setup(lower:&str,input:SetupInput,excluded:bool)
    ->Option<SetupOutput>{
    let setup=find_setup(lower)?;
    if osl_closure_skip(input.weight,excluded){
        return Some(SetupOutput{category:setup.category,
            weight:[0.0;3],n:input.n,roughness:0.0,ior:1.0,
            singular:false,skipped:true});}
    Some(SetupOutput{category:setup.category,weight:input.weight,
        n:normalize(input.n),
        roughness:input.roughness.clamp(0.0,1.0),
        ior:input.ior.max(1.0),
        singular:input.alpha<1e-4,skipped:false})}
pub fn alpha_is_almost_specular(alpha_x:f32,alpha_y:f32)->bool{
    alpha_x<1e-4&&alpha_y<1e-4}
#[cfg(test)]mod tests{use super::*;
 #[test]fn table(){assert_eq!(SETUPS.len(),43);
   assert_eq!(find_setup("bssrdf").unwrap().category,
     SetupCategory::Bssrdf);}
 #[test]fn setup_sanitises(){let out=osl_closure_setup("microfacet",
   SetupInput{weight:[1.0;3],n:[0.0,0.0,2.0],roughness:2.0,ior:0.5,
     alpha:0.0},false).unwrap();
   assert_eq!(out.roughness,1.0);assert_eq!(out.ior,1.0);
   assert!(out.singular&&!out.skipped);}
 #[test]fn skip(){assert!(osl_closure_skip([0.0;3],false));
   assert_eq!(osl_zero_albedo(),[0.0;3]);}}
