//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf_principled_hair_chiang.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf_principled_hair_chiang.h";
pub const ORIGINAL_LINES: u32 = 481;
pub const STATUS: &str = "written";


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
#[derive(Clone,Copy,Debug)] pub struct ChiangHairBsdf{
 pub n:Vec3,pub sigma:Spectrum,pub v:f32,pub s:f32,pub alpha:f32,
 pub eta:f32,pub m0_roughness:f32,pub h:f32}
pub fn delta_phi(p:i32,gamma_o:f32,gamma_t:f32)->f32{
 2.0*p as f32*gamma_t-2.0*gamma_o+p as f32*PI}
pub fn wrap_angle(a:f32)->f32{
 (a+PI)-2.0*PI*((a+PI)/(2.0*PI)).floor()-PI}
pub fn logistic(x:f32,s:f32)->f32{
 let v=(-x.abs()/s).exp();v/(s*(1.0+v).powi(2))}
pub fn logistic_cdf(x:f32,s:f32)->f32{
 let arg=-x/s;
 if arg>88.0{0.0}else{1.0/(1.0+arg.exp())}}
pub fn bessel_i0(x:f32)->f32{
 let x=x*x;
 let mut val=1.0+0.25*x;
 let mut pow_x=x*x;
 let mut i_fac_2:u64=1;
 let mut pow_4_i=16f32;
 for i in 2..10{
  i_fac_2*=i*i;
  let newval=val+pow_x/(pow_4_i*i_fac_2 as f32);
  if val==newval{return val;}
  val=newval;pow_x*=x;pow_4_i*=4.0;
 }val}
pub fn log_bessel_i0(x:f32)->f32{
 if x>12.0{x+0.5*(1.0/(8.0*x)-(2.0*PI).ln()-x.ln())}
 else{bessel_i0(x).ln()}}
pub fn trimmed_logistic(x:f32,s:f32)->f32{
 let scaling=1.0-2.0*logistic_cdf(-PI,s);
 if scaling!=0.0{logistic(x,s)/scaling}else{0.0}}
pub fn sample_trimmed_logistic(u:f32,s:f32)->f32{
 let cdf=logistic_cdf(-PI,s);
 let x=-s*(1.0/(u*(1.0-2.0*cdf)+cdf)-1.0).ln();
 clampf(x,-PI,PI)}
pub fn azimuthal_scattering(phi:f32,p:i32,s:f32,gamma_o:f32,gamma_t:f32)->f32{
 trimmed_logistic(wrap_angle(phi-delta_phi(p,gamma_o,gamma_t)),s)}
pub fn longitudinal_scattering(sin_theta_i:f32,cos_theta_i:f32,
  sin_theta_o:f32,cos_theta_o:f32,v:f32)->f32{
 let inv_v=1.0/v;
 let cos_arg=cos_theta_i*cos_theta_o*inv_v;
 let sin_arg=sin_theta_i*sin_theta_o*inv_v;
 if v<=0.1{
  (log_bessel_i0(cos_arg)-sin_arg-inv_v+0.6931+(0.5*inv_v).ln()).exp()
 }else{
  ((-sin_arg).exp()*bessel_i0(cos_arg))/(inv_v.sinh()*2.0*v)}}
fn pow_n(x:f32,n:i32)->f32{x.powi(n)}
/// Setup: roughness remaps + local frame (X tangent, Y stored in n).
/// `h` from ribbon v-coordinate or geometry normal, as in the original.
pub fn bsdf_hair_chiang_setup(mut bsdf:ChiangHairBsdf,d_pdu:Vec3,wi:Vec3,
  ng:Vec3,is_ribbon:bool,ribbon_v:f32)->(ChiangHairBsdf,i32){
 bsdf.v=clampf(bsdf.v,0.001,1.0);
 bsdf.s=clampf(bsdf.s,0.001,1.0);
 bsdf.m0_roughness=clampf(bsdf.m0_roughness*bsdf.v,0.001,1.0);
 let remap_v=|x:f32|(0.726*x+0.812*x*x+3.700*pow_n(x,20)).powi(2);
 bsdf.v=remap_v(bsdf.v);
 bsdf.s=(0.265*bsdf.s+1.194*bsdf.s*bsdf.s+5.372*pow_n(bsdf.s,22))
   *(PI/8.0).sqrt();
 bsdf.m0_roughness=remap_v(bsdf.m0_roughness);
 let x=norm(d_pdu);
 let y=norm(cross(x,wi));
 let z=norm(cross(x,y));
 bsdf.h=if is_ribbon{-ribbon_v}else{dot(cross(ng,x),z)};
 bsdf.n=y;
 bsdf.alpha=-bsdf.alpha;
 (bsdf,SR_BSDF|SR_BSDF_HAS_EVAL|SR_BSDF_HAS_TRANSMISSION)}
/// Attenuation per lobe R/TT/TRT/TRRT+ with normalized sampling energies.
/// `gray` converts spectrum to luminance (kernel colorspace in original).
pub fn hair_attenuation<F>(f:f32,t:Spectrum,gray:F)->([Spectrum;4],[f32;4])
 where F:Fn(Spectrum)->f32{
 let mut ap=[splat(0.0);4];let mut energy=[0.0;4];
 ap[0]=splat(f);energy[0]=f;
 let mut col=scale(t,(1.0-f).powi(2));
 ap[1]=col;energy[1]=gray(col);
 col=mul(col,scale(t,f));
 ap[2]=col;energy[2]=gray(col);
 let mut denom=[0.0;3];
 for i in 0..3{denom[i]=1.0-t[i]*f;}
 let mut ratio=[0.0;3];
 for i in 0..3{ratio[i]=if denom[i]!=0.0{t[i]*f/denom[i]}else{0.0};}
 col=mul(col,ratio);
 ap[3]=col;energy[3]=gray(col);
 let tot=energy.iter().sum::<f32>();
 let fac=if tot!=0.0{1.0/tot}else{0.0};
 for e in energy.iter_mut(){*e*=fac;}
 (ap,energy)}
pub fn hair_alpha_angles(sin_theta_o:f32,cos_theta_o:f32,alpha:f32)->[f32;6]{
 let sin1=alpha.sin();
 let cos1=(1.0-sin1*sin1).max(0.0).sqrt();
 let sin2=2.0*sin1*cos1;let cos2=cos1*cos1-sin1*sin1;
 let sin4=2.0*sin2*cos2;let cos4=cos2*cos2-sin2*sin2;
 [sin_theta_o*cos2-cos_theta_o*sin2,
  (cos_theta_o*cos2+sin_theta_o*sin2).abs(),
  sin_theta_o*cos1+cos_theta_o*sin1,
  (cos_theta_o*cos1-sin_theta_o*sin1).abs(),
  sin_theta_o*cos4+cos_theta_o*sin4,
  (cos_theta_o*cos4-sin_theta_o*sin4).abs()]}
struct ChiangFrame{x:Vec3,y:Vec3,z:Vec3,sin_theta_o:f32,cos_theta_o:f32,
 phi_o:f32,gamma_o:f32,gamma_t:f32,ap:[Spectrum;4],energy:[f32;4]}
fn chiang_frame<F>(bsdf:&ChiangHairBsdf,d_pdu:Vec3,wi:Vec3,gray:F)->ChiangFrame
 where F:Fn(Spectrum)->f32{
 let y=bsdf.n;let x=norm(d_pdu);let z=norm(cross(x,y));
 let local_o=to_local(wi,x,y,z);
 let sin_theta_o=local_o[0];
 let cos_theta_o=(1.0-sin_theta_o*sin_theta_o).max(0.0).sqrt();
 let phi_o=local_o[2].atan2(local_o[1]);
 let sin_theta_t=sin_theta_o/bsdf.eta;
 let cos_theta_t=(1.0-sin_theta_t*sin_theta_t).max(0.0).sqrt();
 let sin_gamma_o=bsdf.h;
 let cos_gamma_o=(1.0-sin_gamma_o*sin_gamma_o).max(0.0).sqrt();
 let gamma_o=sin_gamma_o.clamp(-1.0,1.0).asin();
 let sin_gamma_t=sin_gamma_o*cos_theta_o
   /(bsdf.eta*bsdf.eta-sin_theta_o*sin_theta_o).sqrt();
 let cos_gamma_t=(1.0-sin_gamma_t*sin_gamma_t).max(0.0).sqrt();
 let gamma_t=sin_gamma_t.clamp(-1.0,1.0).asin();
 let mut t=[0.0;3];
 for i in 0..3{t[i]=(-bsdf.sigma[i]*(2.0*cos_gamma_t/cos_theta_t)).exp();}
 let (ap,energy)=hair_attenuation(
   fresnel_dielectric_cos(cos_theta_o*cos_gamma_o,bsdf.eta),t,gray);
 ChiangFrame{x,y,z,sin_theta_o,cos_theta_o,phi_o,gamma_o,gamma_t,ap,energy}}
fn chiang_sum(bsdf:&ChiangHairBsdf,fr:&ChiangFrame,sin_theta_i:f32,
  cos_theta_i:f32,phi:f32)->(Spectrum,f32){
 let angles=hair_alpha_angles(fr.sin_theta_o,fr.cos_theta_o,bsdf.alpha);
 let mut f=splat(0.0);let mut f_energy=0.0;
 for i in 0..3{
  let v=match i{0=>bsdf.m0_roughness,1=>0.25*bsdf.v,_=>4.0*bsdf.v};
  let mp=longitudinal_scattering(sin_theta_i,cos_theta_i,
    angles[2*i],angles[2*i+1],v);
  let np=azimuthal_scattering(phi,i as i32,bsdf.s,fr.gamma_o,fr.gamma_t);
  f=add(f,scale(fr.ap[i],mp*np));
  f_energy+=fr.energy[i]*mp*np;
 }
 let mp=longitudinal_scattering(sin_theta_i,cos_theta_i,
   fr.sin_theta_o,fr.cos_theta_o,4.0*bsdf.v);
 let np=0.5/PI;
 f=add(f,scale(fr.ap[3],mp*np));
 f_energy+=fr.energy[3]*mp*np;
 (f,f_energy)}
pub fn bsdf_hair_chiang_eval<F>(bsdf:&ChiangHairBsdf,d_pdu:Vec3,wi:Vec3,
  wo:Vec3,gray:F)->(Spectrum,f32) where F:Fn(Spectrum)->f32{
 let fr=chiang_frame(bsdf,d_pdu,wi,gray);
 let local_i=to_local(wo,fr.x,fr.y,fr.z);
 let sin_theta_i=local_i[0];
 let cos_theta_i=(1.0-sin_theta_i*sin_theta_i).max(0.0).sqrt();
 let phi_i=local_i[2].atan2(local_i[1]);
 chiang_sum(bsdf,&fr,sin_theta_i,cos_theta_i,phi_i-fr.phi_o)}
pub fn bsdf_hair_chiang_sample<F>(bsdf:&ChiangHairBsdf,d_pdu:Vec3,wi:Vec3,
  mut rand:[f32;3],gray:F)->(Spectrum,Vec3,f32,i32,[f32;2])
 where F:Fn(Spectrum)->f32{
 let fr=chiang_frame(bsdf,d_pdu,wi,gray);
 let mut p=0usize;
 while p<3{
  if rand[2]<fr.energy[p]{break;}
  rand[2]-=fr.energy[p];p+=1;
 }
 rand[2]/=fr.energy[p];
 let mut v=bsdf.v;
 if p==1{v*=0.25;}
 if p>=2{v*=4.0;}
 let angles=hair_alpha_angles(fr.sin_theta_o,fr.cos_theta_o,bsdf.alpha);
 let (sin_tilt,cos_tilt)=if p<3{(angles[2*p],angles[2*p+1])}
   else{(fr.sin_theta_o,fr.cos_theta_o)};
 rand[2]=rand[2].max(1e-5);
 let fac=1.0+v*(rand[2]+(1.0-rand[2])*(-2.0/v).exp()).ln();
 let sin_theta_i=-fac*sin_tilt
   +(1.0-fac*fac).max(0.0).sqrt()*(2.0*PI*rand[1]).cos()*cos_tilt;
 let cos_theta_i=(1.0-sin_theta_i*sin_theta_i).max(0.0).sqrt();
 let phi=if p<3{
  delta_phi(p as i32,fr.gamma_o,fr.gamma_t)
   +sample_trimmed_logistic(rand[0],bsdf.s)
 }else{2.0*PI*rand[0]};
 let phi_i=fr.phi_o+phi;
 let (eval,pdf)=chiang_sum(bsdf,&fr,sin_theta_i,cos_theta_i,phi);
 // spherical direction: sin_theta along X, phi in Y-Z plane
 let wo=to_global([cos_theta_i*phi_i.cos(),cos_theta_i*phi_i.sin(),
                   sin_theta_i],fr.y,fr.z,fr.x);
 (eval,wo,pdf,LABEL_GLOSSY|if p==0{LABEL_REFLECT}else{LABEL_TRANSMIT},
  [bsdf.m0_roughness,bsdf.m0_roughness])}
pub fn bsdf_hair_chiang_blur(bsdf:&mut ChiangHairBsdf,roughness:f32){
 bsdf.v=bsdf.v.max(roughness);
 bsdf.s=bsdf.s.max(roughness);
 bsdf.m0_roughness=bsdf.m0_roughness.max(roughness);}
pub fn bsdf_hair_chiang_albedo(bsdf:&ChiangHairBsdf,d_pdu:Vec3,wi:Vec3)->Spectrum{
 let sin_theta_o=dot(wi,norm(d_pdu));
 let cos_theta_o=(1.0-sin_theta_o*sin_theta_o).max(0.0).sqrt();
 let cos_gamma_o=(1.0-bsdf.h*bsdf.h).max(0.0).sqrt();
 let f=fresnel_dielectric_cos(cos_theta_o*cos_gamma_o,bsdf.eta);
 let scale_r=bsdf_principled_hair_albedo_roughness_scale(bsdf.v);
 let mut o=[0.0;3];
 for i in 0..3{o[i]=(-bsdf.sigma[i].sqrt()*scale_r).exp()+f;}
 o}
#[cfg(test)]mod tests{use super::*;
 #[test]fn logistic_norm(){assert!((logistic_cdf(0.0,0.1)-0.5).abs()<1e-6);
  assert!((wrap_angle(3.0*PI)+PI).abs()<1e-5||(wrap_angle(3.0*PI)-PI).abs()<1e-5);}}
