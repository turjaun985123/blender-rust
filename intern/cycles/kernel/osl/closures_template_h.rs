//! OSL closure struct template as a declaration table.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/closures_template.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/closures_template.h";
pub const ORIGINAL_LINES: u32 = 320;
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ClosureDef{pub upper:&'static str,pub lower:&'static str,
    pub members:&'static [(&'static str,&'static str)]}
/// Every closure struct declared by the template, in declaration order,
/// with (OSL type, member name) pairs.
pub const CLOSURES:&[ClosureDef]=&[
    ClosureDef{upper:"Diffuse",lower:"diffuse",members:&[("VECTOR","N")]},
    ClosureDef{upper:"OrenNayar",lower:"oren_nayar",members:&[("VECTOR","N"), ("FLOAT","roughness")]},
    ClosureDef{upper:"OrenNayarDiffuseBSDF",lower:"oren_nayar_diffuse_bsdf",members:&[("VECTOR","N"), ("VECTOR","albedo"), ("FLOAT","roughness")]},
    ClosureDef{upper:"BurleyDiffuseBSDF",lower:"burley_diffuse_bsdf",members:&[("VECTOR","N"), ("VECTOR","albedo"), ("FLOAT","roughness")]},
    ClosureDef{upper:"Translucent",lower:"translucent",members:&[("VECTOR","N")]},
    ClosureDef{upper:"TranslucentBSDF",lower:"translucent_bsdf",members:&[("VECTOR","N"), ("VECTOR","albedo")]},
    ClosureDef{upper:"Reflection",lower:"reflection",members:&[("VECTOR","N"), ("FLOAT","eta")]},
    ClosureDef{upper:"Refraction",lower:"refraction",members:&[("VECTOR","N"), ("FLOAT","ior")]},
    ClosureDef{upper:"Transparent",lower:"transparent",members:&[]},
    ClosureDef{upper:"TransparentBSDF",lower:"transparent_bsdf",members:&[]},
    ClosureDef{upper:"RayPortalBSDF",lower:"ray_portal_bsdf",members:&[("VECTOR","position"), ("VECTOR","direction")]},
    ClosureDef{upper:"DielectricBSDF",lower:"dielectric_bsdf",members:&[("VECTOR","N"), ("VECTOR","T"), ("VECTOR","reflection_tint"), ("VECTOR","transmission_tint"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("FLOAT","ior"), ("STRING","distribution"), ("FLOAT","thinfilm_thickness"), ("FLOAT","thinfilm_ior"), ("FLOAT","inv_abbe")]},
    ClosureDef{upper:"ConductorBSDF",lower:"conductor_bsdf",members:&[("VECTOR","N"), ("VECTOR","T"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("VECTOR","ior"), ("VECTOR","extinction"), ("STRING","distribution"), ("FLOAT","thinfilm_thickness"), ("FLOAT","thinfilm_ior")]},
    ClosureDef{upper:"GeneralizedSchlickBSDF",lower:"generalized_schlick_bsdf",members:&[("VECTOR","N"), ("VECTOR","T"), ("VECTOR","reflection_tint"), ("VECTOR","transmission_tint"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("VECTOR","f0"), ("VECTOR","f90"), ("FLOAT","exponent"), ("STRING","distribution"), ("FLOAT","thinfilm_thickness"), ("FLOAT","thinfilm_ior"), ("FLOAT","inv_abbe")]},
    ClosureDef{upper:"ThinGlass",lower:"thin_glass",members:&[("VECTOR","N"), ("VECTOR","reflection_tint"), ("VECTOR","transmission_tint"), ("FLOAT","ior"), ("FLOAT","alpha"), ("FLOAT","thinfilm_thickness"), ("FLOAT","thinfilm_ior"), ("INT","dielectric_tint")]},
    ClosureDef{upper:"ThinSubsurface",lower:"thin_subsurface",members:&[("VECTOR","N"), ("VECTOR","T"), ("COLOR","color"), ("FLOAT","anisotropy"), ("FLOAT","roughness")]},
    ClosureDef{upper:"Microfacet",lower:"microfacet",members:&[("STRING","distribution"), ("VECTOR","N"), ("VECTOR","T"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("FLOAT","ior"), ("INT","refract")]},
    ClosureDef{upper:"MicrofacetF82Tint",lower:"microfacet_f82_tint",members:&[("STRING","distribution"), ("VECTOR","N"), ("VECTOR","T"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("VECTOR","f0"), ("VECTOR","f82"), ("FLOAT","thinfilm_thickness"), ("FLOAT","thinfilm_ior")]},
    ClosureDef{upper:"MicrofacetMultiGGXGlass",lower:"microfacet_multi_ggx_glass",members:&[("VECTOR","N"), ("FLOAT","alpha_x"), ("FLOAT","ior"), ("VECTOR","color")]},
    ClosureDef{upper:"MicrofacetMultiGGX",lower:"microfacet_multi_ggx_aniso",members:&[("VECTOR","N"), ("VECTOR","T"), ("FLOAT","alpha_x"), ("FLOAT","alpha_y"), ("VECTOR","color")]},
    ClosureDef{upper:"AshikhminVelvet",lower:"ashikhmin_velvet",members:&[("VECTOR","N"), ("FLOAT","sigma")]},
    ClosureDef{upper:"SheenBSDF",lower:"sheen_bsdf",members:&[("VECTOR","N"), ("VECTOR","albedo"), ("FLOAT","roughness")]},
    ClosureDef{upper:"DiffuseToon",lower:"diffuse_toon",members:&[("VECTOR","N"), ("FLOAT","size"), ("FLOAT","smooth")]},
    ClosureDef{upper:"GlossyToon",lower:"glossy_toon",members:&[("VECTOR","N"), ("FLOAT","size"), ("FLOAT","smooth")]},
    ClosureDef{upper:"GenericEmissive",lower:"emission",members:&[]},
    ClosureDef{upper:"GenericBackground",lower:"background",members:&[]},
    ClosureDef{upper:"UniformEDF",lower:"uniform_edf",members:&[("COLOR","emittance")]},
    ClosureDef{upper:"Holdout",lower:"holdout",members:&[]},
    ClosureDef{upper:"DiffuseRamp",lower:"diffuse_ramp",members:&[("VECTOR","N"), ("COLOR","colors")]},
    ClosureDef{upper:"PhongRamp",lower:"phong_ramp",members:&[("VECTOR","N"), ("FLOAT","exponent"), ("COLOR","colors")]},
    ClosureDef{upper:"BSSRDF",lower:"bssrdf",members:&[("STRING","method"), ("VECTOR","N"), ("VECTOR","radius"), ("VECTOR","albedo"), ("FLOAT","roughness"), ("FLOAT","ior"), ("FLOAT","anisotropy")]},
    ClosureDef{upper:"SubsurfaceBSSRDF",lower:"subsurface_bssrdf",members:&[("VECTOR","N"), ("VECTOR","albedo"), ("VECTOR","radius"), ("FLOAT","transmission_depth"), ("VECTOR","transmission_color"), ("FLOAT","anisotropy")]},
    ClosureDef{upper:"HairReflection",lower:"hair_reflection",members:&[("VECTOR","N"), ("FLOAT","roughness1"), ("FLOAT","roughness2"), ("VECTOR","T"), ("FLOAT","offset")]},
    ClosureDef{upper:"HairTransmission",lower:"hair_transmission",members:&[("VECTOR","N"), ("FLOAT","roughness1"), ("FLOAT","roughness2"), ("VECTOR","T"), ("FLOAT","offset")]},
    ClosureDef{upper:"ChiangHair",lower:"hair_chiang",members:&[("VECTOR","N"), ("VECTOR","sigma"), ("FLOAT","v"), ("FLOAT","s"), ("FLOAT","m0_roughness"), ("FLOAT","alpha"), ("FLOAT","eta")]},
    ClosureDef{upper:"HuangHair",lower:"hair_huang",members:&[("VECTOR","N"), ("VECTOR","sigma"), ("FLOAT","roughness"), ("FLOAT","tilt"), ("FLOAT","eta"), ("FLOAT","aspect_ratio"), ("FLOAT","r_lobe"), ("FLOAT","tt_lobe"), ("FLOAT","trt_lobe")]},
    ClosureDef{upper:"VolumeAbsorption",lower:"absorption",members:&[]},
    ClosureDef{upper:"VolumeHenyeyGreenstein",lower:"henyey_greenstein",members:&[("FLOAT","g")]},
    ClosureDef{upper:"VolumeFournierForand",lower:"fournier_forand",members:&[("FLOAT","B"), ("FLOAT","IOR")]},
    ClosureDef{upper:"VolumeDraine",lower:"draine",members:&[("FLOAT","g"), ("FLOAT","alpha")]},
    ClosureDef{upper:"VolumeRayleigh",lower:"rayleigh",members:&[]},
    ClosureDef{upper:"AnisotropicVDF",lower:"anisotropic_vdf",members:&[("COLOR","albedo"), ("COLOR","extinction"), ("FLOAT","anisotropy")]},
    ClosureDef{upper:"CoatBSDF",lower:"coat_bsdf",members:&[("COLOR","color"), ("FLOAT","ior"), ("FLOAT","roughness"), ("FLOAT","anisotropy"), ("FLOAT","darkening"), ("VECTOR","N"), ("VECTOR","T")]},
];
pub fn find_closure(lower:&str)->Option<&'static ClosureDef>{
    CLOSURES.iter().find(|c|c.lower==lower)}
pub fn closure_count()->usize{CLOSURES.len()}
pub fn member_count(lower:&str)->Option<usize>{
    find_closure(lower).map(|c|c.members.len())}
pub fn has_member(lower:&str,member:&str)->bool{
    find_closure(lower).map_or(false,
        |c|c.members.iter().any(|m|m.1==member))}
/// Byte-size stand-in: VECTOR/COLOR = 3 floats, FLOAT/INT/STRING = 1 slot.
pub fn closure_param_slots(lower:&str)->Option<usize>{
    find_closure(lower).map(|c|c.members.iter().map(|m|match m.0{
        "VECTOR"|"COLOR"=>3,_=>1}).sum())}
#[cfg(test)]mod tests{use super::*;
 #[test]fn table(){assert!(closure_count()>=40);
   assert_eq!(member_count("diffuse"),Some(1));
   assert!(has_member("dielectric_bsdf","ior"));
   assert_eq!(find_closure("nope"),None);}
 #[test]fn slots(){assert_eq!(closure_param_slots("transparent"),Some(0));
   assert!(closure_param_slots("conductor_bsdf").unwrap()>10);}}
