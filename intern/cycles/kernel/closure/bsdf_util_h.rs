//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_util.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_util.h";
pub const ORIGINAL_LINES: u32 = 580;
pub const STATUS: &str = "written-partial: thin-film sensitivity LUT is a caller-supplied closure";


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

/// Airy summation for one channel; `sensitivity(opd)` stands in for the LUT.
pub fn iridescence_airy_summation_channel<F>(r12:f32,r23:f32,opd:f32,
  phasor:Complex,sensitivity:F)->f32 where F:Fn(f32)->Complex{
 let t121=1.0-r12;let r123=r12*r23;let r123_sqrt=r123.sqrt();
 let rs=t121*t121*r23/(1.0-r123);
 let mut accumulator=phasor;
 let mut r=rs+r12;
 let mut cm=rs-t121;
 for m in 1..4{
  cm*=r123_sqrt;
  let s=sensitivity(m as f32*opd);
  r+=cm*2.0*(accumulator.re*s.re+accumulator.im*s.im);
  accumulator=accumulator.mul(phasor);
 }r}
fn smoothstep(a:f32,b:f32,x:f32)->f32{
 let t=saturate((x-a)/(b-a));t*t*(3.0-2.0*t)}
/// Thin-film Fresnel for one channel (Belcour & Barla), dielectric or
/// conductive substrate. Returns (reflectance, cos_theta_3).
pub fn fresnel_iridescence_channel<F>(conductive:bool,ambient_ior:f32,
  thickness:f32,mut film_ior:f32,substrate_n:f32,substrate_k:f32,f82:f32,
  cos_theta_1:f32,sensitivity:F)->(f32,Option<f32>)
 where F:Fn(f32)->Complex{
 if thickness<1.0{
  film_ior=mix(ambient_ior,film_ior,smoothstep(0.0,1.0,thickness));}
 let (r12,cos_t2,phasor12)=fresnel_dielectric_polarized(
   cos_theta_1,film_ior/ambient_ior);
 if r12==[1.0,1.0]{return (1.0,None);}
 let cos_theta_2=cos_t2.unwrap_or(0.0);
 let (r23_s,r23_p,phasor23_s,phasor23_p,cos_t3)=if conductive{
  let (rs,rp,ps,pp)=fresnel_conductor_polarized(-cos_theta_2,film_ior,
   Complex{re:substrate_n,im:substrate_k},f82);
  (rs,rp,ps,pp,None)
 }else{
  let (r23,ct3,ph)=fresnel_dielectric_polarized(-cos_theta_2,substrate_n/film_ior);
  if r23==[1.0,1.0]{return (1.0,ct3);}
  (r23[0],r23[1],Complex{re:ph[0],im:0.0},Complex{re:ph[1],im:0.0},ct3)};
 let opd=-2.0*film_ior*thickness*cos_theta_2;
 let phasor_s=phasor23_s.scale(-phasor12[0]);
 let r_s=iridescence_airy_summation_channel(r12[0],r23_s,opd,phasor_s,&sensitivity);
 let phasor_p=phasor23_p.scale(-phasor12[1]);
 let r_p=iridescence_airy_summation_channel(r12[1],r23_p,opd,phasor_p,&sensitivity);
 (saturate(0.5*(r_s+r_p)),cos_t3)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn fresnel_normal(){let f=fresnel_dielectric_cos(1.0,1.5);
  assert!((f-0.04).abs()<1e-6);
  assert_eq!(fresnel_dielectric_cos(0.1,0.5),1.0);}}
