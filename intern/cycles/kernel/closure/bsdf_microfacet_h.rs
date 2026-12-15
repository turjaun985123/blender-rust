//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_microfacet.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_microfacet.h";
pub const ORIGINAL_LINES: u32 = 1741;
pub const STATUS: &str = "written-partial: GGX energy/albedo LUTs and thin-film sensitivity LUT are caller-supplied values; coat closure allocation delegated";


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

#[derive(Clone,Copy,Debug,Default)] pub struct FresnelThinFilm{
 pub thickness:f32,pub ior:f32,pub weight:f32}
pub const THINFILM_THICKNESS_CUTOFF:f32=0.1;
impl FresnelThinFilm{pub fn valid(&self)->bool{
 self.thickness>THINFILM_THICKNESS_CUTOFF&&self.weight>0.0}}
#[derive(Clone,Copy,Debug,Default)] pub struct Complex{pub re:f32,pub im:f32}
impl Complex{
 pub fn mul(self,o:Complex)->Complex{
  Complex{re:self.re*o.re-self.im*o.im,im:self.re*o.im+self.im*o.re}}
 pub fn scale(self,s:f32)->Complex{Complex{re:self.re*s,im:self.im*s}}}
#[derive(Clone,Copy,Debug,Default)] pub struct ComplexSpectrum{
 pub re:Spectrum,pub im:Spectrum}
/// Polarized dielectric Fresnel: returns ([Rs,Rp], cos_theta_t, cos_phi).
pub fn fresnel_dielectric_polarized(cos_theta_i:f32,eta:f32)
 ->([f32;2],Option<f32>,[f32;2]){
 let eta_cos_t_sq=eta*eta-(1.0-cos_theta_i*cos_theta_i);
 if eta_cos_t_sq<=0.0{return ([1.0,1.0],None,[1.0,1.0]);}
 let ci=cos_theta_i.abs();
 let cos_t=-eta_cos_t_sq.sqrt()/eta;
 let r_s=(ci+eta*cos_t)/(ci-eta*cos_t);
 let r_p=(cos_t+eta*ci)/(eta*ci-cos_t);
 ([r_s*r_s,r_p*r_p],Some(cos_t),
  [if r_s>=0.0{1.0}else{-1.0},if r_p>=0.0{1.0}else{-1.0}])}
pub fn fresnel_dielectric(cos_theta_i:f32,eta:f32)->(f32,Option<f32>){
 let (r,ct,_)=fresnel_dielectric_polarized(cos_theta_i,eta);
 (0.5*(r[0]+r[1]),ct)}
pub fn refract_angle(incident:Vec3,normal:Vec3,cos_theta_t:f32,inv_eta:f32)->Vec3{
 sub(scale(normal,inv_eta*dot(normal,incident)+cos_theta_t),
     scale(incident,inv_eta))}
pub fn fresnel_dielectric_cos(cosi:f32,eta:f32)->f32{
 let c=cosi.abs();
 let g=eta*eta-1.0+c*c;
 if g>0.0{
  let g=g.sqrt();
  let a=(g-c)/(g+c);
  let b=(c*(g+c)-1.0)/(c*(g-c)+1.0);
  0.5*a*a*(1.0+b*b)
 }else{1.0}}
pub fn fresnel_dielectric_fss(eta:f32)->f32{
 if eta<1.0{0.997118+eta*(0.1014-eta*(0.965241+eta*0.130607))}
 else{(eta-1.0)/(4.08567+1.00071*eta)}}
pub fn fresnel_f82_fss(f0:Spectrum,b:Spectrum)->Spectrum{
 sub(mix3(f0,splat(1.0),1.0/21.0),scale(b,1.0/126.0))}
pub fn fresnel_f82tint_b(f0:Spectrum,tint:Spectrum)->Spectrum{
 let f=6.0/7.0;let f5=f.powi(5);
 let f_schlick=mix3(f0,splat(1.0),f5);
 scale(mul(f_schlick,sub(splat(1.0),tint)),7.0/(f5*f))}
pub fn fresnel_f82_b(f0:Spectrum,f82:Spectrum)->Spectrum{
 let f=6.0/7.0;let f5=f.powi(5);
 let f_schlick=mix3(f0,splat(1.0),f5);
 scale(sub(f_schlick,f82),7.0/(f5*f))}
pub fn fresnel_f82_b_scalar(f0:f32,f82:f32)->f32{
 let f=6.0/7.0;let f5=f.powi(5);
 (7.0/(f5*f))*(mix(f0,1.0,f5)-f82)}
pub fn fresnel_f82(cosi:f32,f0:Spectrum,b:Spectrum)->Spectrum{
 let s=saturate(1.0-cosi);let s5=s.powi(5);
 let f=mix3(f0,splat(1.0),s5);
 let mut o=sub(f,scale(b,cosi*s5*s));
 for c in o.iter_mut(){*c=saturate(*c);}o}
pub fn fresnel_f82_scalar(cosi:f32,f0:f32,b:f32)->f32{
 let s=saturate(1.0-cosi);let s5=s.powi(5);
 clampf(mix(f0,1.0,s5)-b*cosi*s5*s,0.0,1.0)}
/// Polarized conductor Fresnel; f82>=0 selects the F82 model.
/// Returns (Rs,Rp,phasor_s,phasor_p).
pub fn fresnel_conductor_polarized(cosi:f32,ambient_ior:f32,ior:Complex,f82:f32)
 ->(f32,f32,Complex,Complex){
 let (eta1,eta2,k2)=(ambient_ior,ior.re,ior.im);
 let (e1sq,e2sq,k2sq)=(eta1*eta1,eta2*eta2,k2*k2);
 let two=2.0*eta2*k2;
 let t1=e2sq-k2sq-e1sq*(1.0-cosi*cosi);
 let t2=(t1*t1+two*two).sqrt();
 let u_sq=(0.5*(t2+t1)).max(0.0);let v_sq=(0.5*(t2-t1)).max(0.0);
 let (u,v)=(u_sq.sqrt(),v_sq.sqrt());
 let (rs,rp)=if f82>=0.0{
  let n=eta2/eta1;let k_sq=(k2/eta1).powi(2);
  let f0=((n-1.0).powi(2)+k_sq)/((n+1.0).powi(2)+k_sq);
  let r=fresnel_f82_scalar(cosi,f0,fresnel_f82_b_scalar(f0,f82));
  (r,r)
 }else{
  let rs=((eta1*cosi-u).powi(2)+v_sq)/((eta1*cosi+u).powi(2)+v_sq);
  let t3=(e2sq-k2sq)*cosi;let t4=two*cosi;
  let rp=((t3-eta1*u).powi(2)+(t4-eta1*v).powi(2))
        /((t3+eta1*u).powi(2)+(t4+eta1*v).powi(2));
  (rs,rp)};
 let re_s=-u_sq-v_sq+(eta1*cosi).powi(2);
 let im_s=-2.0*eta1*cosi*v;
 let mag_s=(re_s*re_s+im_s*im_s).sqrt();
 let phasor_s=if mag_s==0.0{Complex{re:1.0,im:0.0}}
   else{Complex{re:re_s/mag_s,im:im_s/mag_s}};
 let re_p=((e2sq+k2sq)*cosi).powi(2)-e1sq*(u_sq+v_sq);
 let im_p=2.0*eta1*cosi*(two*u-(e2sq-k2sq)*v);
 let mag_p=(re_p*re_p+im_p*im_p).sqrt();
 let phasor_p=if mag_p==0.0{Complex{re:1.0,im:0.0}}
   else{Complex{re:re_p/mag_p,im:im_p/mag_p}};
 (rs,rp,phasor_s,phasor_p)}
pub fn fresnel_conductor(cosi:f32,ior:ComplexSpectrum)->Spectrum{
 let mut o=[0.0;3];
 for i in 0..3{
  let (rs,rp,_,_)=fresnel_conductor_polarized(cosi,1.0,
   Complex{re:ior.re[i],im:ior.im[i]},-1.0);
  o[i]=0.5*(rs+rp);}o}
pub fn fresnel_conductor_fss(ior:ComplexSpectrum)->Spectrum{
 let f0=fresnel_conductor(1.0,ior);
 let f82=fresnel_conductor(1.0/7.0,ior);
 let mut o=fresnel_f82_fss(f0,fresnel_f82_b(f0,f82));
 for c in o.iter_mut(){*c=saturate(*c);}o}
pub fn ior_from_f0(f0:f32)->f32{
 let s=clampf(f0,0.0,0.99).sqrt();(1.0+s)/(1.0-s)}
pub fn f0_from_ior(ior:f32)->f32{((ior-1.0)/(ior+1.0)).powi(2)}
pub fn schlick_fresnel(u:f32)->f32{
 let m=clampf(1.0-u,0.0,1.0);m.powi(5)}
pub fn interpolate_fresnel_color(l:Vec3,h:Vec3,ior:f32,f0:Spectrum)->Spectrum{
 let real_f=fresnel_dielectric_cos(dot(l,h),ior);
 let real_f0=fresnel_dielectric_cos(1.0,ior);
 let t=if real_f0==1.0{0.0}else{(real_f-real_f0)/(1.0-real_f0)};
 mix3(f0,splat(1.0),t)}
/// Raise shading normal toward Ng so specular reflection stays above surface.
pub fn ensure_valid_specular_reflection(ng:Vec3,i:Vec3,n:Vec3)->Vec3{
 let r=sub(scale(n,2.0*dot(n,i)),i);
 let iz=dot(i,ng);
 let threshold=(0.9*iz).min(0.01);
 if dot(ng,r)>=threshold{return n;}
 let x_raw=sub(n,scale(ng,dot(n,ng)));
 let x=if len2(x_raw)>0.0{norm(x_raw)}else{n};
 let ix=dot(i,x);
 let a=ix*ix+iz*iz;
 let b=2.0*(a+iz*threshold);
 let c=(threshold+iz).powi(2);
 let disc=(b*b-4.0*a*c).max(0.0).sqrt();
 let nz2=if ix<0.0{0.25*(b+disc)/a}else{0.25*(b-disc)/a};
 let nx=(1.0-nz2).max(0.0).sqrt();
 let nz=nz2.max(0.0).sqrt();
 add(scale(x,nx),scale(ng,nz))}
pub fn maybe_ensure_valid_specular_reflection(use_bump_correction:bool,
  is_curve:bool,ng:Vec3,wi:Vec3,n:Vec3)->Vec3{
 if !use_bump_correction||is_curve||ng==n{n}
 else{ensure_valid_specular_reflection(ng,wi,n)}}
pub fn bsdf_principled_hair_albedo_roughness_scale(x:f32)->f32{
 ((((0.245*x+5.574)*x-10.73)*x+2.532)*x-0.215)*x+5.969}
pub fn bsdf_principled_hair_sigma_from_reflectance(color:Spectrum,
  azimuthal_roughness:f32)->Spectrum{
 let s=bsdf_principled_hair_albedo_roughness_scale(azimuthal_roughness);
 let mut o=[0.0;3];
 for i in 0..3{let v=color[i].max(0.0).ln()/s;o[i]=v*v;}o}
pub fn bsdf_principled_hair_sigma_from_concentration(eumelanin:f32,
  pheomelanin:f32)->Spectrum{
 add(scale([0.506,0.841,1.653],eumelanin),
     scale([0.343,0.733,1.924],pheomelanin))}
pub fn closure_layering_weight(layer_albedo:Spectrum,weight:Spectrum)->Spectrum{
 let mut o=sub(weight,layer_albedo);
 for i in 0..3{o[i]=clampf(o[i],0.0,weight[i]);}o}

#[derive(Clone,Copy,PartialEq,Debug)] pub enum MicrofacetType{Beckmann,Ggx}
#[derive(Clone,Copy,PartialEq,Debug)] pub enum MicrofacetFresnel{
 None,Dielectric,DielectricTint,Conductor,GeneralizedSchlick,F82Tint}
impl MicrofacetFresnel{
 pub fn support_thin_film(self)->bool{matches!(self,
  MicrofacetFresnel::DielectricTint|MicrofacetFresnel::Conductor
  |MicrofacetFresnel::GeneralizedSchlick|MicrofacetFresnel::F82Tint)}}
#[derive(Clone,Copy,Debug)] pub struct FresnelCoeff{
 pub reflectance:Spectrum,pub transmittance:Spectrum}
impl FresnelCoeff{
 pub fn new(reflective:bool,refractive:bool)->Self{Self{
  reflectance:splat(if reflective{1.0}else{0.0}),
  transmittance:splat(if refractive{1.0}else{0.0})}}
 pub fn mul_coeff(self,o:FresnelCoeff)->Self{Self{
  reflectance:mul(self.reflectance,o.reflectance),
  transmittance:mul(self.transmittance,o.transmittance)}}
 pub fn mul_reflectance(self,r:Spectrum)->Self{Self{
  reflectance:mul(self.reflectance,r),
  transmittance:mul(self.transmittance,sub(splat(1.0),r))}}
 pub fn sum(self)->Spectrum{add(self.reflectance,self.transmittance)}
 pub fn is_zero(self)->bool{
  self.reflectance==[0.0;3]&&self.transmittance==[0.0;3]}}
#[derive(Clone,Copy,Debug)] pub struct FresnelDielectricTint{
 pub thin_film:FresnelThinFilm,pub tint:FresnelCoeff}
#[derive(Clone,Copy,Debug)] pub struct FresnelConductor{
 pub thin_film:FresnelThinFilm,pub ior:ComplexSpectrum}
#[derive(Clone,Copy,Debug)] pub struct FresnelGeneralizedSchlick{
 pub thin_film:FresnelThinFilm,pub tint:FresnelCoeff,
 pub f0:Spectrum,pub f90:Spectrum,pub exponent:f32}
#[derive(Clone,Copy,Debug)] pub struct FresnelF82Tint{
 pub thin_film:FresnelThinFilm,pub f0:Spectrum,pub b:Spectrum}
#[derive(Clone,Copy,PartialEq,Debug)] pub enum MicrofacetKind{
 Ggx,GgxRefraction,GgxGlass,Beckmann,BeckmannRefraction,BeckmannGlass,
 ThinGlassTransmission,AshikhminShirley}
impl MicrofacetKind{
 pub fn is_refraction(self)->bool{matches!(self,
  MicrofacetKind::GgxRefraction|MicrofacetKind::BeckmannRefraction)}
 pub fn is_glass(self)->bool{matches!(self,
  MicrofacetKind::GgxGlass|MicrofacetKind::BeckmannGlass)}
 pub fn mtype(self)->MicrofacetType{
  if matches!(self,MicrofacetKind::Beckmann|MicrofacetKind::BeckmannRefraction
    |MicrofacetKind::BeckmannGlass){MicrofacetType::Beckmann}
  else{MicrofacetType::Ggx}}}
#[derive(Clone,Copy,Debug)] pub struct MicrofacetBsdf{
 pub n:Vec3,pub t:Vec3,pub alpha_x:f32,pub alpha_y:f32,pub ior:f32,
 pub energy_scale:f32,pub fresnel_type:MicrofacetFresnel,
 pub kind:MicrofacetKind,pub weight:Spectrum,pub sample_weight:f32}
#[derive(Clone,Copy,Debug)] pub struct Coat{
 pub tint:Spectrum,pub ior:f32,pub n:Vec3,pub roughness:f32,pub weight:f32,
 pub darkening:f32,pub t:Vec3,pub anisotropy:f32}
pub fn alpha_to_roughness_index(alpha_x:f32,alpha_y:f32)->f32{
 (alpha_x*alpha_y).sqrt().sqrt()}
pub fn ior_to_z_index(ior:f32)->f32{((ior-1.0)/(ior+1.0)).abs().sqrt()}
pub fn mu_to_y_index(mu:f32)->f32{mu.max(0.0).sqrt()}
pub fn adjust_thin_film_ior_at_backface(film_ior:&mut f32,inv_bulk_ior:f32){
 *film_ior*=inv_bulk_ior;}
pub fn generalized_schlick_setup(ior:f32,reflective:bool,refractive:bool,
  reflection_tint:Spectrum,transmission_tint:Spectrum,
  thinfilm:FresnelThinFilm)->FresnelGeneralizedSchlick{
 let mut tint=FresnelCoeff::new(reflective,refractive);
 tint.transmittance=mul(tint.transmittance,transmission_tint);
 FresnelGeneralizedSchlick{thin_film:thinfilm,tint,
  f0:scale(reflection_tint,f0_from_ior(ior)),f90:splat(1.0),exponent:-ior}}
fn erf_approx(x:f32)->f32{
 // Abramowitz-Stegun 7.1.26
 let s=x.signum();let x=x.abs();
 let t=1.0/(1.0+0.3275911*x);
 let y=1.0-(((((1.061405429*t-1.453152027)*t)+1.421413741)*t
   -0.284496736)*t+0.254829592)*t*(-x*x).exp();
 s*y}
fn ierf_approx(x:f32)->f32{
 // Winitzki approximation
 let a=0.147f32;let ln=(1.0-x*x).max(1e-12).ln();
 let t=2.0/(std::f32::consts::PI*a)+ln/2.0;
 x.signum()*((t*t-ln/a).sqrt()-t).max(0.0).sqrt()}
/// Beckmann VNDF sampling (Heitz & d'Eon 2014; Jakob slope reformulation).
pub fn microfacet_beckmann_sample_vndf(wi:Vec3,alpha_x:f32,alpha_y:f32,
  rand:[f32;2])->Vec3{
 let wi_s=norm([alpha_x*wi[0],alpha_y*wi[1],wi[2]]);
 let mut slope;
 let (mut cos_phi_i,mut sin_phi_i)=(1.0f32,0.0f32);
 if wi_s[2]>=0.99999{
  let r=(-rand[0].max(1e-12).ln()).sqrt();
  let phi=2.0*std::f32::consts::PI*rand[1];
  slope=[r*phi.cos(),r*phi.sin()];
 }else{
  let cos_theta_i=wi_s[2];
  let sin_theta_i=(1.0-cos_theta_i*cos_theta_i).max(0.0).sqrt();
  let tan_theta_i=sin_theta_i/cos_theta_i;
  let cot_theta_i=1.0/tan_theta_i;
  let erf_a=erf_approx(cot_theta_i);
  let exp_a2=(-cot_theta_i*cot_theta_i).exp();
  let sqrt_pi_inv=0.56418958354f32;
  cos_phi_i=wi_s[0]/sin_theta_i;sin_phi_i=wi_s[1]/sin_theta_i;
  let k=tan_theta_i*sqrt_pi_inv;
  let y_approx=rand[0]*(1.0+erf_a+k*(1.0-erf_a*erf_a));
  let y_exact=rand[0]*(1.0+erf_a+k*exp_a2);
  let b=if k>0.0{(0.5-(k*(k-y_approx+1.0)+0.25).sqrt())/k}
        else{y_approx-1.0};
  let mut inv_erf=ierf_approx(b);
  let mut begin=[-1.0,-y_exact];
  let mut end=[erf_a,1.0+erf_a+k*exp_a2-y_exact];
  let mut current=[b,1.0+b+k*(-inv_erf*inv_erf).exp()-y_exact];
  let mut iter=0;
  while current[1].abs()>1e-6&&iter<3{
   iter+=1;
   if begin[1].signum()==current[1].signum(){begin=current;}
   else{end[0]=current[0];}
   let newton_x=current[0]-current[1]/(1.0-inv_erf*tan_theta_i);
   current[0]=if newton_x>=begin[0]&&newton_x<=end[0]{newton_x}
              else{0.5*(begin[0]+end[0])};
   inv_erf=ierf_approx(current[0]);
   current[1]=1.0+current[0]+k*(-inv_erf*inv_erf).exp()-y_exact;
  }
  slope=[inv_erf,ierf_approx(2.0*rand[1]-1.0)];
 }
 slope=[cos_phi_i*slope[0]-sin_phi_i*slope[1],
        sin_phi_i*slope[0]+cos_phi_i*slope[1]];
 slope=[slope[0]*alpha_x,slope[1]*alpha_y];
 norm([-slope[0],-slope[1],1.0])}
/// GGX VNDF sampling (Heitz 2018).
pub fn microfacet_ggx_sample_vndf(wi:Vec3,alpha_x:f32,alpha_y:f32,
  rand:[f32;2])->Vec3{
 let wi_s=norm([alpha_x*wi[0],alpha_y*wi[1],wi[2]]);
 let lensq=wi_s[0]*wi_s[0]+wi_s[1]*wi_s[1];
 let (t1,t2)=if lensq>1e-7{
  let t1=scale([-wi_s[1],wi_s[0],0.0],1.0/lensq.sqrt());
  (t1,cross(wi_s,t1))
 }else{([1.0,0.0,0.0],[0.0,1.0,0.0])};
 let mut t=sample_uniform_disk(rand);
 t[1]=mix((1.0-t[0]*t[0]).max(0.0).sqrt(),t[1],0.5*(1.0+wi_s[2]));
 let disk_z=(1.0-t[0]*t[0]-t[1]*t[1]).max(0.0).sqrt();
 let h=to_global([t[0],t[1],disk_z],t1,t2,wi_s);
 norm([alpha_x*h[0],alpha_y*h[1],h[2].max(0.0)])}
/// Cauchy dispersion IOR (spectral path); wavelength in um.
pub fn bsdf_glass_ior(mut ior:f32,inv_abbe:f32,backfacing:bool,
  wavelength:Option<f32>)->f32{
 if inv_abbe==0.0||wavelength.is_none(){return ior;}
 ior=if backfacing{1.0/ior}else{ior};
 let (lambda_d,lambda_c,lambda_f)=(0.5876f32,0.6563f32,0.4861f32);
 let fac=1.0/(1.0/(lambda_f*lambda_f)-1.0/(lambda_c*lambda_c));
 let b=(ior-1.0)*inv_abbe*fac;
 let a=ior-b/(lambda_d*lambda_d);
 let w=wavelength.unwrap();
 ior=a+b/(w*w);
 if backfacing{1.0/ior}else{ior}}
pub fn fresnel_generalized_schlick(fresnel:&FresnelGeneralizedSchlick,
  ior:f32,cos_theta_i:f32)->(Spectrum,Option<f32>){
 if fresnel.exponent<0.0{
  let (f_real,ct)=fresnel_dielectric(cos_theta_i,ior);
  let f0_real=f0_from_ior(ior);
  let s=saturate((f_real-f0_real)/(1.0-f0_real));
  return (mix3(fresnel.f0,fresnel.f90,s),ct);
 }
 let cos_t_sq=1.0-(1.0-cos_theta_i*cos_theta_i)/(ior*ior);
 if cos_t_sq<=0.0{return (splat(1.0),None);}
 let cos_t=cos_t_sq.sqrt();
 let angle=if ior<1.0{cos_t}else{cos_theta_i};
 let s=(1.0-angle).powf(fresnel.exponent);
 (mix3(fresnel.f0,fresnel.f90,s),Some(cos_t))}
/// Fresnel data bundle replacing the void* extra storage.
#[derive(Clone,Copy,Debug)] pub enum FresnelData{
 None,DielectricTint(FresnelDielectricTint),Conductor(FresnelConductor),
 GeneralizedSchlick(FresnelGeneralizedSchlick),F82Tint(FresnelF82Tint)}
impl FresnelData{
 pub fn thin_film(&self)->Option<FresnelThinFilm>{
  match self{FresnelData::None=>None,
   FresnelData::DielectricTint(f)=>Some(f.thin_film),
   FresnelData::Conductor(f)=>Some(f.thin_film),
   FresnelData::GeneralizedSchlick(f)=>Some(f.thin_film),
   FresnelData::F82Tint(f)=>Some(f.thin_film)}}}
fn endvalue_mix(a:Spectrum,b:Spectrum,t:f32)->Spectrum{
 // endpoint-preserving mix used for thin-film weight blending
 if t<=0.0{a}else if t>=1.0{b}else{mix3(a,b,t)}}
/// Core Fresnel evaluation. `thinfilm_f` evaluates the iridescence channel
/// stack when the film is valid (LUT-backed in the original).
pub fn microfacet_fresnel<F>(fresnel_type:MicrofacetFresnel,data:&FresnelData,
  ior:f32,cos_theta_i:f32,has_reflection:bool,has_transmission:bool,
  thinfilm_f:F)->(FresnelCoeff,Option<f32>)
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 let mut coeff=FresnelCoeff::new(has_reflection,has_transmission);
 match fresnel_type{
  MicrofacetFresnel::None=>{
   let (f,ct)=fresnel_dielectric(cos_theta_i,ior);
   if has_transmission&&f==1.0{coeff.transmittance=splat(0.0);}
   return (coeff,ct);}
  MicrofacetFresnel::Dielectric=>{
   let (f,ct)=fresnel_dielectric(cos_theta_i,ior);
   return (coeff.mul_reflectance(splat(f)),ct);}
  _=>{}}
 let thin_film=data.thin_film().unwrap_or_default();
 let valid=thin_film.valid();
 let weight=if valid{thin_film.weight}else{0.0};
 let need_base=weight<1.0;
 let mut f_thin=splat(0.0);let mut f=splat(0.0);
 let mut cos_t=None;
 if valid{let (v,ct)=thinfilm_f(data,ior,cos_theta_i);f_thin=v;cos_t=ct;}
 match data{
  FresnelData::Conductor(fc)=>{
   if need_base{f=fresnel_conductor(cos_theta_i,fc.ior);}}
  FresnelData::F82Tint(ff)=>{
   if need_base{f=fresnel_f82(cos_theta_i,ff.f0,ff.b);}}
  FresnelData::GeneralizedSchlick(fg)=>{
   if valid{
    // F0 rescaling of the iridescent result (see original)
    let f0_real=f0_from_ior(ior);
    if f0_real>1e-5&&f_thin!=[1.0;3]{
     for i in 0..3{
      let s=saturate((f_thin[i]-1.0)/(f0_real-1.0));
      let factor=fg.f0[i]/f0_real;
      f_thin[i]*=mix(1.0,factor,s);
     }}}
   if need_base{let (v,ct)=fresnel_generalized_schlick(fg,ior,cos_theta_i);
    f=v;cos_t=ct;}
   coeff=coeff.mul_coeff(fg.tint);}
  FresnelData::DielectricTint(fd)=>{
   if need_base{let (v,ct)=fresnel_dielectric(cos_theta_i,ior);
    f=splat(v);cos_t=ct;}
   coeff=coeff.mul_coeff(fd.tint);}
  FresnelData::None=>{}}
 (coeff.mul_reflectance(endvalue_mix(f,f_thin,weight)),cos_t)}
/// Energy preservation given LUT values E and E_avg.
pub fn microfacet_ggx_preserve_energy(bsdf:&mut MicrofacetBsdf,
  e:f32,e_avg:f32,fss:Spectrum){
 let missing=(1.0-e)/e;
 bsdf.energy_scale=1.0+missing;
 if fss!=[1.0;3]{
  let mut fms=[0.0;3];let mut darkening=[0.0;3];
  for i in 0..3{
   fms[i]=fss[i]*e_avg/(1.0-fss[i]*(1.0-e_avg));
   darkening[i]=(1.0+fms[i]*missing)/bsdf.energy_scale;}
  bsdf.weight=mul(bsdf.weight,darkening);
  bsdf.sample_weight*=avg(darkening);
 }}
/// Albedo estimate without LUTs (smooth-surface Fresnel); LUT paths in the
/// original refine the generalized-Schlick / dielectric cases.
pub fn bsdf_microfacet_estimate_albedo<F>(bsdf:&MicrofacetBsdf,data:&FresnelData,
  wi:Vec3,eval_reflection:bool,eval_transmission:bool,thinfilm_f:F)->Spectrum
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 if bsdf.kind==MicrofacetKind::ThinGlassTransmission{
  return splat(if eval_transmission{1.0}else{0.0});}
 let cos_ni=dot(wi,bsdf.n);
 let (coeff,_)=microfacet_fresnel(bsdf.fresnel_type,data,bsdf.ior,cos_ni,
   eval_reflection,eval_transmission,thinfilm_f);
 coeff.sum()}
pub fn bsdf_lambda_from_sqr_alpha_tan_n(mtype:MicrofacetType,
  sqr_alpha_tan_n:f32)->f32{
 match mtype{
  MicrofacetType::Ggx=>0.5*((1.0+sqr_alpha_tan_n).sqrt()-1.0),
  MicrofacetType::Beckmann=>{
   if sqr_alpha_tan_n<0.39{return 0.0;}
   let a=1.0/sqr_alpha_tan_n.sqrt();
   ((0.396*a-1.259)*a+1.0)/((2.181*a+3.535)*a)}}}
pub fn bsdf_lambda(mtype:MicrofacetType,alpha2:f32,cos_n:f32)->f32{
 bsdf_lambda_from_sqr_alpha_tan_n(mtype,
  alpha2*(1.0/(cos_n*cos_n)-1.0).max(0.0))}
pub fn bsdf_aniso_lambda(mtype:MicrofacetType,alpha_x:f32,alpha_y:f32,v:Vec3)->f32{
 let s=((alpha_x*v[0]).powi(2)+(alpha_y*v[1]).powi(2))/(v[2]*v[2]);
 bsdf_lambda_from_sqr_alpha_tan_n(mtype,s)}
pub fn bsdf_g(mtype:MicrofacetType,alpha2:f32,cos_n:f32)->f32{
 1.0/(1.0+bsdf_lambda(mtype,alpha2,cos_n))}
pub fn bsdf_g2(mtype:MicrofacetType,alpha2:f32,cos_ni:f32,cos_no:f32)->f32{
 1.0/(1.0+bsdf_lambda(mtype,alpha2,cos_ni)+bsdf_lambda(mtype,alpha2,cos_no))}
pub fn bsdf_d(mtype:MicrofacetType,alpha2:f32,cos_nh:f32)->f32{
 let cos2=(cos_nh*cos_nh).min(1.0);
 let one_minus=1.0-cos2;
 match mtype{
  MicrofacetType::Beckmann=>
   1.0/((one_minus/(cos2*alpha2)).exp()*std::f32::consts::PI*alpha2*cos2*cos2),
  MicrofacetType::Ggx=>
   alpha2/(std::f32::consts::PI*(one_minus+alpha2*cos2).powi(2))}}
pub fn bsdf_aniso_d(mtype:MicrofacetType,alpha_x:f32,alpha_y:f32,h:Vec3)->f32{
 let h=[h[0]/alpha_x,h[1]/alpha_y,h[2]];
 let cos2=h[2]*h[2];let alpha2=alpha_x*alpha_y;
 match mtype{
  MicrofacetType::Beckmann=>
   (-(h[0]*h[0]+h[1]*h[1])/cos2).exp()
    /(std::f32::consts::PI*alpha2*cos2*cos2),
  MicrofacetType::Ggx=>
   (1.0/std::f32::consts::PI)/(alpha2*len2(h).powi(2))}}
pub fn alpha_is_almost_specular(alpha_x:f32,alpha_y:f32)->bool{
 alpha_x*alpha_y<=2e-10}
pub fn bsdf_microfacet_eval_flag(bsdf:&MicrofacetBsdf)->i32{
 if alpha_is_almost_specular(bsdf.alpha_x,bsdf.alpha_y){0}
 else{SR_BSDF_HAS_EVAL}}
fn d_lambda(bsdf:&MicrofacetBsdf,h:Vec3,wi:Vec3,wo:Vec3,cos_ni:f32,cos_no:f32)
 ->(f32,f32,f32){
 let mtype=bsdf.kind.mtype();
 if bsdf.alpha_x==bsdf.alpha_y{
  let alpha2=bsdf.alpha_x*bsdf.alpha_y;
  (bsdf_d(mtype,alpha2,dot(bsdf.n,h)),
   bsdf_lambda(mtype,alpha2,cos_ni),bsdf_lambda(mtype,alpha2,cos_no))
 }else{
  let (x,y)=orthonormals_tangent(bsdf.n,bsdf.t);
  let local_h=[dot(x,h),dot(y,h),dot(bsdf.n,h)];
  let local_i=[dot(x,wi),dot(y,wi),cos_ni];
  let local_o=[dot(x,wo),dot(y,wo),cos_no];
  (bsdf_aniso_d(mtype,bsdf.alpha_x,bsdf.alpha_y,local_h),
   bsdf_aniso_lambda(mtype,bsdf.alpha_x,bsdf.alpha_y,local_i),
   bsdf_aniso_lambda(mtype,bsdf.alpha_x,bsdf.alpha_y,local_o))}}
pub fn bsdf_microfacet_eval<F>(bsdf:&MicrofacetBsdf,data:&FresnelData,
  wi:Vec3,wo:Vec3,thinfilm_f:F)->(Spectrum,f32)
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 let has_reflection=!bsdf.kind.is_refraction();
 let has_transmission=bsdf.kind.is_glass()||!has_reflection;
 let cos_ni=dot(bsdf.n,wi);let cos_no=dot(bsdf.n,wo);
 let is_transmission=cos_no<0.0;
 if cos_ni<=0.0||bsdf_microfacet_eval_flag(bsdf)==0
   ||(is_transmission&&!has_transmission)
   ||(!is_transmission&&!has_reflection){
  return (splat(0.0),0.0);}
 let h_raw=if is_transmission{neg(add(scale(wo,bsdf.ior),wi))}
           else{add(wi,wo)};
 let inv_len_h=if len(h_raw)>0.0{1.0/len(h_raw)}else{0.0};
 let h=scale(h_raw,inv_len_h);
 let cos_hi=dot(h,wi);
 let (coeff,_)=microfacet_fresnel(bsdf.fresnel_type,data,bsdf.ior,cos_hi,
   has_reflection,has_transmission,thinfilm_f);
 if coeff.is_zero(){return (splat(0.0),0.0);}
 let (d,lambda_i,lambda_o)=d_lambda(bsdf,h,wi,wo,cos_ni,cos_no);
 let common=d/cos_ni*if is_transmission{
   (bsdf.ior*inv_len_h).powi(2)*(cos_hi*dot(h,wo)).abs()}else{0.25};
 let pdf_reflect=avg(coeff.reflectance)/avg(coeff.sum());
 let lobe_pdf=if is_transmission{1.0-pdf_reflect}else{pdf_reflect};
 let pdf=common*lobe_pdf/(1.0+lambda_i);
 let eval=scale(if is_transmission{coeff.transmittance}
                else{coeff.reflectance},
                common/(1.0+lambda_o+lambda_i));
 (eval,pdf)}
pub fn bsdf_microfacet_sample<F>(bsdf:&MicrofacetBsdf,data:&FresnelData,
  ng:Vec3,wi:Vec3,rand:[f32;3],thinfilm_f:F)
 ->(Spectrum,Vec3,f32,i32,[f32;2],f32)
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 let none=(splat(0.0),[0.0;3],0.0,LABEL_NONE,[bsdf.alpha_x,bsdf.alpha_y],1.0);
 let cos_ni=dot(bsdf.n,wi);
 if cos_ni<=0.0{return none;}
 let eta=bsdf.ior;let inv_eta=1.0/eta;
 let mut singular=alpha_is_almost_specular(bsdf.alpha_x,bsdf.alpha_y);
 let h=if singular{bsdf.n}else{
  let (x,y)=if bsdf.alpha_x==bsdf.alpha_y{orthonormals(bsdf.n)}
            else{orthonormals_tangent(bsdf.n,bsdf.t)};
  let local_i=[dot(x,wi),dot(y,wi),cos_ni];
  let local_h=match bsdf.kind.mtype(){
   MicrofacetType::Ggx=>microfacet_ggx_sample_vndf(local_i,
     bsdf.alpha_x,bsdf.alpha_y,[rand[0],rand[1]]),
   MicrofacetType::Beckmann=>microfacet_beckmann_sample_vndf(local_i,
     bsdf.alpha_x,bsdf.alpha_y,[rand[0],rand[1]])};
  to_global(local_h,x,y,bsdf.n)};
 let cos_hi=dot(h,wi);
 let has_reflection=!bsdf.kind.is_refraction();
 let has_transmission=bsdf.kind.is_glass()||!has_reflection;
 let (coeff,cos_ho)=microfacet_fresnel(bsdf.fresnel_type,data,eta,cos_hi,
   has_reflection,has_transmission,thinfilm_f);
 if coeff.is_zero(){return none;}
 let pdf_reflect=avg(coeff.reflectance)/avg(coeff.sum());
 let do_refract=rand[2]>=pdf_reflect;
 let cos_ho=cos_ho.unwrap_or(0.0);
 let wo=if do_refract{refract_angle(wi,h,cos_ho,inv_eta)}
        else{sub(scale(h,2.0*cos_hi),wi)};
 let cos_no=dot(bsdf.n,wo);let cos_ngo=dot(ng,wo);
 if (cos_ngo<0.0)!=do_refract||(cos_no<0.0)!=do_refract{return none;}
 let (mut eval,mut pdf)=if do_refract{
  singular=singular||(eta-1.0).abs()<1e-4;
  (coeff.transmittance,1.0-pdf_reflect)
 }else{(coeff.reflectance,pdf_reflect)};
 if singular{pdf*=1e6;eval=scale(eval,1e6);}
 else{
  let (d,lambda_i,lambda_o)=d_lambda(bsdf,h,wi,wo,cos_ni,cos_no);
  let common=d/cos_ni*if do_refract{
    (cos_hi*cos_ho).abs()/(cos_ho+cos_hi*inv_eta).powi(2)}else{0.25};
  pdf*=common/(1.0+lambda_i);
  eval=scale(eval,common/(1.0+lambda_i+lambda_o));
 }
 (eval,wo,pdf,
  (if do_refract{LABEL_TRANSMIT}else{LABEL_REFLECT})
   |(if singular{LABEL_SINGULAR}else{LABEL_GLOSSY}),
  [bsdf.alpha_x,bsdf.alpha_y],if do_refract{eta}else{1.0})}
fn setup_common(mut bsdf:MicrofacetBsdf,kind:MicrofacetKind,
  fresnel:MicrofacetFresnel)->(MicrofacetBsdf,i32){
 bsdf.alpha_x=saturate(bsdf.alpha_x);bsdf.alpha_y=saturate(bsdf.alpha_y);
 bsdf.fresnel_type=fresnel;bsdf.energy_scale=1.0;bsdf.kind=kind;
 let mut flag=SR_BSDF|bsdf_microfacet_eval_flag(&bsdf);
 if kind.is_glass()||kind.is_refraction(){flag|=SR_BSDF_HAS_TRANSMISSION;}
 (bsdf,flag)}
pub fn bsdf_microfacet_ggx_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::Ggx,MicrofacetFresnel::None)}
pub fn bsdf_microfacet_ggx_refraction_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::GgxRefraction,MicrofacetFresnel::None)}
pub fn bsdf_microfacet_ggx_glass_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::GgxGlass,MicrofacetFresnel::Dielectric)}
pub fn bsdf_microfacet_beckmann_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::Beckmann,MicrofacetFresnel::None)}
pub fn bsdf_microfacet_beckmann_refraction_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::BeckmannRefraction,MicrofacetFresnel::None)}
pub fn bsdf_microfacet_beckmann_glass_setup(b:MicrofacetBsdf)->(MicrofacetBsdf,i32){
 setup_common(b,MicrofacetKind::BeckmannGlass,MicrofacetFresnel::Dielectric)}
pub fn bsdf_microfacet_blur(bsdf:&mut MicrofacetBsdf,roughness:f32){
 bsdf.alpha_x=bsdf.alpha_x.max(roughness);
 bsdf.alpha_y=bsdf.alpha_y.max(roughness);}
pub fn bsdf_microfacet_ggx_eval<F>(bsdf:&MicrofacetBsdf,data:&FresnelData,
  wi:Vec3,wo:Vec3,thinfilm_f:F)->(Spectrum,f32)
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 let (e,p)=bsdf_microfacet_eval(bsdf,data,wi,wo,thinfilm_f);
 (scale(e,bsdf.energy_scale),p)}
pub fn bsdf_microfacet_beckmann_eval<F>(bsdf:&MicrofacetBsdf,data:&FresnelData,
  wi:Vec3,wo:Vec3,thinfilm_f:F)->(Spectrum,f32)
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 bsdf_microfacet_eval(bsdf,data,wi,wo,thinfilm_f)}
/// Thin-walled dielectric Fresnel via internal-reflection geometric series.
pub fn bsdf_thin_glass_fresnel<F>(reflective:bool,refractive:bool,
  fresnel_type:MicrofacetFresnel,tint:FresnelCoeff,mut thinfilm:FresnelThinFilm,
  ior:f32,cos_theta_i:f32,thinfilm_f:F)->FresnelCoeff
 where F:Fn(&FresnelData,f32,f32)->(Spectrum,Option<f32>){
 let make_data=|tf:FresnelThinFilm|->FresnelData{
  if fresnel_type==MicrofacetFresnel::GeneralizedSchlick{
   FresnelData::GeneralizedSchlick(generalized_schlick_setup(
     ior,reflective,refractive,tint.reflectance,splat(1.0),tf))
  }else{
   FresnelData::DielectricTint(FresnelDielectricTint{thin_film:tf,
     tint:FresnelCoeff::new(reflective,refractive)})}};
 let (mut front,cos_t)=microfacet_fresnel(fresnel_type,&make_data(thinfilm),
   ior,cos_theta_i,true,true,&thinfilm_f);
 if front.is_zero(){return front;}
 let cos_theta_t=cos_t.unwrap_or(0.0);
 let mut color=[0.0;3];
 if cos_theta_t!=0.0{
  for i in 0..3{color[i]=tint.transmittance[i].powf(-1.0/cos_theta_t);}}
 let back=if thinfilm.valid(){
  let inv_ior=1.0/ior;
  adjust_thin_film_ior_at_backface(&mut thinfilm.ior,inv_ior);
  microfacet_fresnel(fresnel_type,&make_data(thinfilm),inv_ior,
    -cos_theta_t,true,true,&thinfilm_f).0
 }else{front};
 if fresnel_type==MicrofacetFresnel::DielectricTint{
  front.reflectance=mul(front.reflectance,tint.reflectance);}
 let mut transmittance=[0.0;3];let mut reflectance=[0.0;3];
 for i in 0..3{
  let denom=1.0-(back.reflectance[i]*color[i]).powi(2);
  transmittance[i]=if denom!=0.0{
   color[i]*front.transmittance[i]*back.transmittance[i]/denom}else{0.0};
  reflectance[i]=front.reflectance[i]
   +transmittance[i]*back.reflectance[i]*color[i];}
 FresnelCoeff{reflectance,transmittance}}
pub fn bsdf_thin_glass_transmission_alpha(alpha:f32,eta:f32)->f32{
 saturate(alpha*3.4*(eta-1.0)*(eta-0.5).powi(2)/(eta*eta*eta))}
pub fn openpbr_anisotropic_roughness(roughness:f32,anisotropy:f32,
  tangent:Vec3)->[f32;2]{
 let mut alpha=[roughness*roughness,roughness*roughness];
 if anisotropy>0.0&&len2(tangent)>0.0
   &&!alpha_is_almost_specular(alpha[0],alpha[1]){
  alpha[0]*=(2.0/(1.0+(1.0-anisotropy).powi(2))).sqrt();
  alpha[1]=(1.0-anisotropy)*alpha[0];
  alpha=[alpha[0].max(1.5e-5),alpha[1].max(1.5e-5)];
 }alpha}
pub fn slab_color_at_angle(color:Vec3,cos_theta_i:f32,ior:f32)->Spectrum{
 let optical_depth=ior/(ior*ior-(1.0-cos_theta_i*cos_theta_i)).sqrt();
 [color[0].powf(optical_depth),color[1].powf(optical_depth),
  color[2].powf(optical_depth)]}
/// Coat setup math: tint at angle + layering attenuation given coat albedo.
pub fn bsdf_coat_layering(coat:&Coat,wi:Vec3,albedo:Spectrum)->Spectrum{
 let mut tint=coat.tint;
 if tint!=[1.0;3]{
  tint=slab_color_at_angle(tint,dot(wi,coat.n),coat.ior);}
 let mut o=[0.0;3];
 for i in 0..3{o[i]=(1.0-tint[i]*(1.0-albedo[i]))*coat.weight;}
 o}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ggx_d(){let d=bsdf_d(MicrofacetType::Ggx,0.25,1.0);
  assert!((d-1.0/(std::f32::consts::PI*0.25)).abs()<1e-5);
  assert!(alpha_is_almost_specular(1e-6,1e-6));}}
