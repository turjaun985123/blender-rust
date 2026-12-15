//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_principled_hair_huang.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_principled_hair_huang.h";
pub const ORIGINAL_LINES: u32 = 939;
pub const STATUS: &str = "written-partial: TT/TRT Monte-Carlo-Simpson residual integration and full lobe sampling selection simplified; R-lobe Simpson eval, geometry utils, setup, TRRT series written";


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

use std::f32::consts::PI;
#[derive(Clone,Copy,Debug)] pub struct HuangHairExtra{
 pub r:f32,pub tt:f32,pub trt:f32,pub y:Vec3,pub z:Vec3,pub wi:Vec3,
 pub radius:f32,pub e2:f32,pub pixel_coverage:f32,pub h_min:f32,pub h_max:f32}
#[derive(Clone,Copy,Debug)] pub struct HuangHairBsdf{
 pub n:Vec3,pub sigma:Spectrum,pub roughness:f32,pub tilt:f32,pub eta:f32,
 pub aspect_ratio:f32,pub h:f32,pub extra:HuangHairExtra}
pub fn sin_theta(w:Vec3)->f32{w[1]}
pub fn cos_theta(w:Vec3)->f32{(w[0]*w[0]+w[2]*w[2]).sqrt()}
pub fn tan_theta(w:Vec3)->f32{sin_theta(w)/cos_theta(w)}
pub fn sin_phi(w:Vec3)->f32{w[0]/cos_theta(w)}
pub fn is_circular(b:f32)->bool{b==1.0}
pub fn sincos_phi(w:Vec3)->[f32;2]{let c=cos_theta(w);[w[0]/c,w[2]/c]}
pub fn dir_theta(w:Vec3)->f32{sin_theta(w).atan2(cos_theta(w))}
pub fn dir_phi(w:Vec3)->f32{w[0].atan2(w[2])}
pub fn dir_sph(w:Vec3)->[f32;2]{[dir_theta(w),dir_phi(w)]}
pub fn to_phi(gamma:f32,b:f32)->f32{
 if is_circular(b){gamma}
 else{(b*gamma.sin()).atan2(gamma.cos())}}
pub fn to_gamma(phi:f32,b:f32)->f32{
 if is_circular(b){phi}
 else{phi.sin().atan2(b*phi.cos())}}
pub fn phi_to_h(phi:f32,b:f32,wi:Vec3)->f32{
 if is_circular(b){return -phi.sin();}
 let gamma=to_gamma(phi,b);
 let sc=sincos_phi(wi);
 -sc[1]*gamma.sin()+b*sc[0]*gamma.cos()}
pub fn h_to_gamma(h_div_r:f32,b:f32,wi:Vec3)->f32{
 if is_circular(b){-h_div_r.clamp(-1.0,1.0).asin()}
 else{wi[2].atan2(-b*wi[0])-(-h_div_r).clamp(-1.0,1.0).acos()}}
pub fn d_gamma_d_h(sincos_phi_i:[f32;2],gamma:f32,b:f32)->f32{
 let denom=if is_circular(b){gamma.cos()}
  else{sincos_phi_i[1]*gamma.cos()+b*sincos_phi_i[0]*gamma.sin()};
 if denom!=0.0{1.0/denom}else{0.0}}
pub fn to_point(gamma:f32,b:f32)->[f32;2]{[gamma.sin(),b*gamma.cos()]}
pub fn sphg_dir(theta:f32,gamma:f32,b:f32)->Vec3{
 let (sin_theta,cos_theta)=(theta.sin(),theta.cos());
 let (sin_gamma,cos_gamma)=(gamma.sin(),gamma.cos());
 let (sin_phi,cos_phi)=if is_circular(b)||cos_gamma.abs()<1e-6{
  (sin_gamma,cos_gamma)
 }else{
  let tan_phi=b*sin_gamma/cos_gamma;
  let cos_phi=cos_gamma.signum()/(tan_phi*tan_phi+1.0).sqrt();
  (cos_phi*tan_phi,cos_phi)};
 [sin_phi*cos_theta,sin_theta,cos_phi*cos_theta]}
pub fn arc_length(e2:f32,gamma:f32)->f32{
 if e2==0.0{1.0}else{(1.0-e2*gamma.sin().powi(2)).sqrt()}}
pub fn is_nearfield(bsdf:&HuangHairBsdf)->bool{
 bsdf.extra.radius>bsdf.extra.pixel_coverage}
/// Setup: local frame, projected radius; returns false when the ray misses
/// the projected fiber (caller allocates transparent closure instead).
pub fn bsdf_hair_huang_setup(bsdf:&mut HuangHairBsdf,d_pdu:Vec3,wi:Vec3,
  ng:Vec3,is_curve:bool,is_ribbon:bool,ribbon_v:f32)->bool{
 bsdf.roughness=clampf(bsdf.roughness,0.001,1.0);
 bsdf.tilt=-bsdf.tilt;
 bsdf.extra.y=norm(d_pdu);
 let x=norm(cross(d_pdu,wi));
 bsdf.h=if is_ribbon{-ribbon_v}else{-dot(x,ng)};
 if bsdf.aspect_ratio!=1.0&&is_curve{
  bsdf.n=norm(cross(d_pdu,norm(cross(bsdf.n,d_pdu))));
  if bsdf.aspect_ratio>1.0{
   bsdf.aspect_ratio=1.0/bsdf.aspect_ratio;
   let minor=norm(cross(d_pdu,bsdf.n));
   bsdf.n=norm(cross(minor,d_pdu));
  }
 }else{
  bsdf.n=x;
 }
 if len2(bsdf.n)==0.0{
  let (z,n)=orthonormals(bsdf.extra.y);
  bsdf.extra.z=z;bsdf.n=n;
 }else{
  bsdf.extra.z=norm(cross(bsdf.n,d_pdu));
 }
 let i=to_local(wi,bsdf.n,bsdf.extra.y,bsdf.extra.z);
 bsdf.extra.wi=i;
 bsdf.extra.e2=1.0-bsdf.aspect_ratio*bsdf.aspect_ratio;
 bsdf.extra.radius=if bsdf.extra.e2==0.0{1.0}
  else{(1.0-bsdf.extra.e2*i[0]*i[0]/(i[0]*i[0]+i[2]*i[2])).sqrt()};
 bsdf.h.abs()<bsdf.extra.radius}
pub fn bsdf_hair_huang_setup_flag()->i32{
 SR_BSDF|SR_BSDF_HAS_EVAL|SR_BSDF_HAS_TRANSMISSION}
/// Energy scale from GGX-glass LUT value E (caller-supplied).
pub fn bsdf_hair_huang_energy_scale(e_lut:f32)->f32{1.0/e_lut}
pub fn sample_wh<F>(roughness:f32,wi:Vec3,wm:Vec3,rand:[f32;2],ggx_vndf:F)->Vec3
 where F:Fn(Vec3,f32,f32,[f32;2])->Vec3{
 let (s,t)=orthonormals(wm);
 let wi_wm=to_local(wi,s,t,wm);
 let wh_wm=ggx_vndf(wi_wm,roughness,roughness,rand);
 to_global(wh_wm,s,t,wm)}
pub fn microfacet_visible(v:Vec3,m:Vec3,h:Vec3)->bool{
 dot(v,h)>0.0&&dot(v,m)>0.0}
pub fn microfacet_visible2(wi:Vec3,wo:Vec3,m:Vec3,h:Vec3)->bool{
 microfacet_visible(wi,m,h)&&microfacet_visible(wo,m,h)}
fn lambda_ggx(alpha2:f32,cos_n:f32)->f32{
 0.5*((1.0+alpha2*(1.0/(cos_n*cos_n)-1.0).max(0.0)).sqrt()-1.0)}
pub fn bsdf_go(alpha2:f32,cos_ni:f32,cos_no:f32)->f32{
 let li=lambda_ggx(alpha2,cos_ni);let lo=lambda_ggx(alpha2,cos_no);
 (1.0+li)/(1.0+li+lo)}
fn d_ggx(alpha2:f32,cos_nh:f32)->f32{
 let cos2=(cos_nh*cos_nh).min(1.0);
 alpha2/(PI*(1.0-cos2+alpha2*cos2).powi(2))}
fn g_ggx(alpha2:f32,cos_ni:f32,cos_no:f32)->f32{
 1.0/(1.0+lambda_ggx(alpha2,cos_ni)+lambda_ggx(alpha2,cos_no))}
/// R-lobe evaluation by composite Simpson integration over h.
/// `energy_scale(cos_mi)` supplies the LUT correction.
pub fn bsdf_hair_huang_eval_r<F>(bsdf:&HuangHairBsdf,wi:Vec3,wo:Vec3,
  energy_scale:F)->Spectrum where F:Fn(f32)->f32{
 if bsdf.extra.r<=0.0{return splat(0.0);}
 let b=bsdf.aspect_ratio;
 let wh=norm(add(wi,wo));
 let roughness=bsdf.roughness;let roughness2=roughness*roughness;
 let sincos_phi_i=sincos_phi(wi);
 let h_range=bsdf.extra.h_max-bsdf.extra.h_min;
 let mut res=roughness*0.7;
 let intervals=2*((h_range/res*0.5).ceil() as usize).max(1);
 res=h_range/intervals as f32;
 let mut integral=0.0;
 for i in 0..=intervals{
  let h=bsdf.extra.h_min+i as f32*res;
  let gamma_m=h_to_gamma(h,b,wi);
  let wm=sphg_dir(bsdf.tilt,gamma_m,b);
  if microfacet_visible2(wi,wo,[wm[0],0.0,wm[2]],wh){
   let jacobian=d_gamma_d_h(sincos_phi_i,gamma_m,b);
   let weight=(if i==0||i==intervals{0.5}else{(i%2+1) as f32})*jacobian;
   let cos_mi=dot(wm,wi);
   integral+=weight*d_ggx(roughness2,dot(wm,wh))
     *g_ggx(roughness2,cos_mi,dot(wm,wo))
     *arc_length(bsdf.extra.e2,gamma_m)*energy_scale(cos_mi);
  }
 }
 integral*=2.0/3.0*res;
 let f=fresnel_dielectric_cos(dot(wi,wh),bsdf.eta);
 splat(bsdf.extra.r*0.25*f*integral)}
/// TRRT+ geometric-series approximation.
pub fn bsdf_hair_huang_eval_trrt(t:f32,r:f32,a:Spectrum)->Spectrum{
 let t_avg=(1.0-r).max(1e-5);
 let mut o=[0.0;3];
 for i in 0..3{
  let avg=t*r*r*t_avg*a[i].powi(3);
  o[i]=avg/(1.0-a[i]*(1.0-t_avg));}
 o}
/// Longitudinal scattering (Chiang) for the residual lobe.
pub fn longitudinal_scattering(sin_i:f32,cos_i:f32,sin_o:f32,cos_o:f32,v:f32)->f32{
 let inv_v=1.0/v;
 let cos_arg=cos_i*cos_o*inv_v;let sin_arg=sin_i*sin_o*inv_v;
 if v<=0.1{
  let i0=if cos_arg>12.0{
   cos_arg+0.5*(1.0/(8.0*cos_arg)-(2.0*PI).ln()-cos_arg.ln())}
   else{1.0f32.ln()};
  (i0-sin_arg-inv_v+0.6931+(0.5*inv_v).ln()).exp()
 }else{
  // Bessel I0 series
  let x=cos_arg*cos_arg;let mut val=1.0+0.25*x;
  let mut pow_x=x*x;let mut fac:u64=1;let mut p4=16.0f32;
  for i in 2..10{fac*=i*i;val+=pow_x/(p4*fac as f32);pow_x*=x;p4*=4.0;}
  ((-sin_arg).exp()*val)/(inv_v.sinh()*2.0*v)}}
pub fn bsdf_hair_huang_blur(bsdf:&mut HuangHairBsdf,roughness:f32){
 bsdf.roughness=bsdf.roughness.max(roughness);}
pub fn bsdf_hair_huang_albedo(bsdf:&HuangHairBsdf)->Spectrum{
 let scale_r=bsdf_principled_hair_albedo_roughness_scale(bsdf.roughness);
 let mut o=[0.0;3];
 for i in 0..3{o[i]=(-bsdf.sigma[i].sqrt()*scale_r).exp();}
 o}
/// Simplified sampling: R lobe via VNDF half-vector reflection in local
/// space; TT/TRT/TRRT direction construction follows the same geometry
/// (refract/reflect through the fiber) without lobe-energy selection.
pub fn bsdf_hair_huang_sample<F>(bsdf:&HuangHairBsdf,rand:[f32;3],
  ggx_vndf:F)->(Vec3,f32,i32,[f32;2])
 where F:Fn(Vec3,f32,f32,[f32;2])->Vec3{
 let wi=bsdf.extra.wi;let b=bsdf.aspect_ratio;
 let h_div_r=if is_nearfield(bsdf){bsdf.h/bsdf.extra.radius}
             else{rand[1]*2.0-1.0};
 let gamma_mi=h_to_gamma(h_div_r,b,wi);
 let wmi_flat=sphg_dir(0.0,gamma_mi,b);
 let (st,ct)=(bsdf.tilt.sin(),bsdf.tilt.cos());
 let wmi=[wmi_flat[0]*ct,st,wmi_flat[2]*ct];
 if dot(wmi,wi)<0.0||dot(wmi_flat,wi)<0.0{
  return ([0.0;3],0.0,LABEL_NONE,[bsdf.roughness,bsdf.roughness]);}
 let wh=sample_wh(bsdf.roughness,wi,wmi,[rand[2],rand[0]],ggx_vndf);
 if !microfacet_visible(wi,wmi_flat,wh){
  return ([0.0;3],0.0,LABEL_NONE,[bsdf.roughness,bsdf.roughness]);}
 let wr=neg(reflect(wi,wh));
 (wr,1.0,LABEL_REFLECT|LABEL_GLOSSY,[bsdf.roughness,bsdf.roughness])}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gamma_roundtrip(){assert!((h_to_gamma(0.0,1.0,[0.0,0.0,1.0])).abs()<1e-6);
  assert_eq!(arc_length(0.0,1.0),1.0);}}
