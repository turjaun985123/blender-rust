//! Rust port of upstream Blender file `intern/cycles/kernel/closure/openpbr_util.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/openpbr_util.h";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: SVM stack loads replaced by input structs; coat/microfacet setup delegated";


pub type Vec3=[f32;3]; pub type Spectrum=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn len(a:Vec3)->f32{len2(a).sqrt()}
pub fn norm(a:Vec3)->Vec3{let l=len(a); if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}
pub fn reflect(i:Vec3,n:Vec3)->Vec3{sub(scale(n,2.0*dot(n,i)),i)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn avg(a:Spectrum)->f32{(a[0]+a[1]+a[2])/3.0}
pub fn splat(x:f32)->Spectrum{[x;x;x]}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){
 let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let t=norm(cross(a,n)); (t,cross(n,t))}
pub fn orthonormals_tangent(n:Vec3,tan:Vec3)->(Vec3,Vec3){
 let t=norm(sub(tan,scale(n,dot(n,tan))));
 if len2(t)==0.0{return orthonormals(n);} (t,cross(n,t))}
pub fn to_local(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{[dot(x,w),dot(y,w),dot(z,w)]}
pub fn to_global(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,w[0]),scale(y,w[1])),scale(z,w[2]))}
pub fn sample_cos_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1].sqrt(); let st=(1.0-r[1]).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),ct/std::f32::consts::PI)}
pub fn sample_uniform_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1]; let st=(1.0-ct*ct).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),0.5/std::f32::consts::PI)}
pub fn sample_uniform_disk(r:[f32;2])->[f32;2]{
 let rad=r[0].sqrt(); let phi=2.0*std::f32::consts::PI*r[1]; [rad*phi.cos(),rad*phi.sin()]}
pub const LABEL_NONE:i32=0; pub const LABEL_REFLECT:i32=1; pub const LABEL_TRANSMIT:i32=2;
pub const LABEL_DIFFUSE:i32=4; pub const LABEL_GLOSSY:i32=8; pub const LABEL_SINGULAR:i32=16;
pub const LABEL_TRANSPARENT:i32=32; pub const LABEL_VOLUME_SCATTER:i32=64;
pub const SR_BSDF:i32=1; pub const SR_BSDF_HAS_EVAL:i32=2; pub const SR_BSDF_HAS_TRANSMISSION:i32=4;
pub const SR_SCATTER:i32=8; pub const CLOSURE_WEIGHT_CUTOFF:f32=1e-5;

pub const CLOSURE_EPS:f32=1e-5;
/// Average directional Fresnel albedo fit (d'Eon Hitchhiker Eq. 11.15).
pub fn hemispherical_albedo(eta:f32)->f32{
 let eta_=if eta<1.0{1.0/eta}else{eta};
 let numerator=10893.0*eta_-1438.2;
 let denominator=-774.4*eta_*eta_+10212.0*eta_+1.0;
 let mut albedo=(numerator/denominator).ln();
 if eta<1.0{albedo=1.0-eta*eta*(1.0-albedo);}
 albedo}
pub fn closure_weight_cutoff(weight:f32)->f32{
 if weight>CLOSURE_WEIGHT_CUTOFF{weight}else{0.0}}
fn sat3(c:Spectrum)->Spectrum{[saturate(c[0]),saturate(c[1]),saturate(c[2])]}
#[derive(Clone,Copy,Debug,Default)] pub struct Transmission{
 pub color:Spectrum,pub weight:f32}
pub fn openpbr_transmission(weight:f32,color:Spectrum)->Transmission{
 Transmission{weight:closure_weight_cutoff(saturate(weight)),
  color:sat3(color)}}
#[derive(Clone,Copy,Debug,Default)] pub struct Subsurface{
 pub color:Spectrum,pub weight:f32,pub radius:Vec3,pub anisotropy:f32}
pub fn openpbr_subsurface(weight:f32,color:Spectrum,anisotropy:f32,
  thin_walled:bool,radius:f32,radius_scale:Vec3)->Subsurface{
 let mut s=Subsurface::default();
 s.weight=closure_weight_cutoff(saturate(weight));
 if s.weight==0.0{return s;}
 s.color=sat3(color);
 s.anisotropy=clampf(anisotropy,-1.0,1.0);
 if !thin_walled{
  s.radius=scale(sat3(radius_scale),radius.max(0.0));
 }
 s}
#[derive(Clone,Copy,Debug,Default)] pub struct Base{
 pub color:Spectrum,pub weight:f32,pub metalness:f32,pub roughness:f32}
pub fn openpbr_base(weight:f32,color:Spectrum,metalness:f32,roughness:f32)->Base{
 let weight=closure_weight_cutoff(saturate(weight));
 Base{color:scale(sat3(color),weight),weight,
  metalness:closure_weight_cutoff(saturate(metalness)),
  roughness:saturate(roughness)}}
pub fn openpbr_geometry_normal(sd_n:Vec3,stack_n:Option<Vec3>)->Vec3{
 match stack_n{
  Some(n) if len2(n)>0.0=>norm(n),_=>sd_n}}
#[derive(Clone,Copy,Debug)] pub struct Coat{
 pub tint:Spectrum,pub ior:f32,pub n:Vec3,pub roughness:f32,pub weight:f32,
 pub darkening:f32,pub t:Vec3,pub anisotropy:f32}
#[allow(clippy::too_many_arguments)]
pub fn openpbr_coat(weight:f32,color:Spectrum,ior:f32,coat_n:Option<Vec3>,
  n:Vec3,roughness:f32,darkening:f32,anisotropy:f32,
  tangent:Option<Vec3>)->Coat{
 let weight=closure_weight_cutoff(saturate(weight));
 let mut coat=Coat{tint:splat(1.0),ior:1.0,n,roughness:0.0,weight,
  darkening:0.0,t:[0.0;3],anisotropy:0.0};
 if weight==0.0{return coat;}
 coat.tint=sat3(color);
 coat.ior=ior.max(CLOSURE_EPS);
 coat.n=openpbr_geometry_normal(n,coat_n);
 coat.roughness=saturate(roughness);
 coat.darkening=saturate(darkening);
 coat.anisotropy=saturate(anisotropy);
 if coat.anisotropy>0.0{
  if let Some(t)=tangent{coat.t=t;}
 }
 coat}
#[derive(Clone,Copy,Debug,Default)] pub struct Specular{
 pub color:Spectrum,pub weight:f32,pub ior:f32,pub roughness:f32}
pub fn f0_from_ior(ior:f32)->f32{((ior-1.0)/(ior+1.0)).powi(2)}
pub fn ior_from_f0(f0:f32)->f32{
 let s=clampf(f0,0.0,0.99).sqrt();(1.0+s)/(1.0-s)}
/// OpenPBR Eq. (25,26): scale normal-incidence reflectivity by weight.
pub fn openpbr_modulate_ior(ior:f32,weight:f32)->f32{
 if weight==1.0{return ior;}
 let modulated=ior_from_f0(weight*f0_from_ior(ior));
 if ior<1.0{1.0/modulated}else{modulated}}
pub fn openpbr_specular(color:Spectrum,weight:f32,ior:f32,roughness:f32,
  coat:&Coat)->Specular{
 let mut specular=Specular{color:sat3(color),
  weight:closure_weight_cutoff(weight),ior:ior.max(CLOSURE_EPS),
  roughness:saturate(roughness)};
 if coat.weight>0.0{
  let tir_fixed_ratio=if coat.ior>specular.ior{
    coat.ior/specular.ior}else{specular.ior/coat.ior};
  specular.ior=mix(specular.ior,tir_fixed_ratio,coat.weight);
 }
 specular.ior=openpbr_modulate_ior(specular.ior,specular.weight);
 specular}
pub fn openpbr_anisotropic_roughness(roughness:f32,anisotropy:f32,
  tangent:Vec3)->[f32;2]{
 let mut alpha=[roughness*roughness,roughness*roughness];
 if anisotropy>0.0&&len2(tangent)>0.0&&alpha[0]*alpha[1]>2e-10{
  alpha[0]*=(2.0/(1.0+(1.0-anisotropy).powi(2))).sqrt();
  alpha[1]=(1.0-anisotropy)*alpha[0];
  alpha=[alpha[0].max(1.5e-5),alpha[1].max(1.5e-5)];
 }alpha}
/// Coat roughening Eq. (73) + anisotropy mapping.
pub fn openpbr_specular_roughness(mut specular_roughness:f32,coat:&Coat,
  anisotropy:f32,tangent:Option<Vec3>)->([f32;2],Vec3){
 if coat.weight>0.0&&coat.roughness>0.0{
  let min_coated=(specular_roughness.powi(4)
    +2.0*coat.roughness.powi(4)).powf(0.25).min(1.0);
  specular_roughness=mix(specular_roughness,min_coated,coat.weight);
 }
 let anisotropy=saturate(anisotropy);
 let mut tan=[0.0;3];
 if anisotropy>0.0{
  if let Some(t)=tangent{tan=t;}
 }
 (openpbr_anisotropic_roughness(specular_roughness,anisotropy,tan),tan)}
fn fresnel_dielectric_cos(cosi:f32,eta:f32)->f32{
 let c=cosi.abs();let g=eta*eta-1.0+c*c;
 if g>0.0{let g=g.sqrt();let a=(g-c)/(g+c);
  let b=(c*(g+c)-1.0)/(c*(g-c)+1.0);0.5*a*a*(1.0+b*b)}else{1.0}}
/// Coat darkening factor, OpenPBR Eq. (64-70).
#[allow(clippy::too_many_arguments)]
pub fn openpbr_coat_darkening(coat_darkening:f32,coat_n:Vec3,wi:Vec3,
  base:&Base,coat:&Coat,transmission:&Transmission,specular:&Specular,
  subsurface:&Subsurface)->Vec3{
 if coat.weight==0.0{return splat(1.0);}
 let coat_darkening=saturate(coat_darkening);
 if coat_darkening==0.0{return splat(1.0);}
 let f0=f0_from_ior(specular.ior);
 let e_glossy=scale(specular.color,f0);
 let mut e_b=[0.0;3];
 for i in 0..3{
  let e_glossy_diffuse=e_glossy[i]+(1.0-e_glossy[i])*base.color[i];
  let e_opaque=mix(e_glossy_diffuse,subsurface.color[i],subsurface.weight);
  let e_translucent=e_glossy[i]+(1.0-f0)*transmission.color[i];
  let e_dielectric=mix(e_opaque,e_translucent,transmission.weight);
  e_b[i]=mix(e_dielectric,base.color[i],base.metalness);
 }
 if e_b==[1.0;3]{return splat(1.0);}
 let eta_c=coat.ior;
 let e_f=hemispherical_albedo(eta_c);
 let k_r=1.0-(1.0-e_f)/(eta_c*eta_c);
 let cos_i=dot(coat_n,wi);
 let k_s=fresnel_dielectric_cos(cos_i,eta_c);
 let r=specular.roughness;
 let r_d=mix(1.0,r,f0_from_ior(specular.ior));
 let r_b=mix(r_d,r,base.metalness);
 let k=mix(k_s,k_r,r_b);
 let mut delta=[0.0;3];
 for i in 0..3{delta[i]=(1.0-k)/(1.0-e_b[i]*k);}
 mix3(splat(1.0),delta,coat.weight*coat_darkening)}
#[derive(Clone,Copy,Debug,Default)] pub struct FresnelThinFilm{
 pub thickness:f32,pub ior:f32,pub weight:f32}
pub fn openpbr_thinfilm(weight:f32,thickness_um:f32,ior:f32)->FresnelThinFilm{
 FresnelThinFilm{
  weight:closure_weight_cutoff(saturate(weight)),
  thickness:thickness_um*1000.0,
  ior:ior.max(CLOSURE_EPS)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn albedo_and_ior(){assert!(hemispherical_albedo(1.5)>0.0);
  assert_eq!(openpbr_modulate_ior(1.5,1.0),1.5);
  assert_eq!(openpbr_thinfilm(1.0,0.5,1.3).thickness,500.0);}}
