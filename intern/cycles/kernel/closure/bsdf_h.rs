//! Rust port of upstream Blender file `intern/cycles/kernel/closure/bsdf.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/closure/bsdf.h";
pub const ORIGINAL_LINES: u32 = 752;
pub const STATUS: &str = "written-partial: per-closure sample/eval dispatch delegated to closure modules via callback; microfacet/hair albedo estimators caller-supplied";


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

#[derive(Clone,Copy,PartialEq,Debug)] pub enum ClosureKind{
 Diffuse,OrenNayar,RoughTranslucent,Burley,PhongRamp,DiffuseRamp,Translucent,
 Transparent,RayPortal,MicrofacetGgx,MicrofacetGgxRefraction,MicrofacetGgxGlass,
 ThinGlassTransmission,MicrofacetBeckmann,MicrofacetBeckmannRefraction,
 MicrofacetBeckmannGlass,AshikhminShirley,AshikhminVelvet,DiffuseToon,
 GlossyToon,HairReflection,HairTransmission,HairChiang,HairHuang,Sheen,
 BssrdfBurley,BssrdfRandomWalk,BssrdfRandomWalkSkin,BssrdfRandomWalkLegacy,None}
impl ClosureKind{
 pub fn is_singular(self)->bool{matches!(self,ClosureKind::Transparent
   |ClosureKind::RayPortal)}
 pub fn is_microfacet(self)->bool{matches!(self,
   ClosureKind::MicrofacetGgx|ClosureKind::MicrofacetGgxRefraction
   |ClosureKind::MicrofacetGgxGlass|ClosureKind::ThinGlassTransmission
   |ClosureKind::MicrofacetBeckmann|ClosureKind::MicrofacetBeckmannRefraction
   |ClosureKind::MicrofacetBeckmannGlass|ClosureKind::AshikhminShirley)}
 pub fn is_diffuse(self)->bool{matches!(self,ClosureKind::Diffuse
   |ClosureKind::OrenNayar|ClosureKind::RoughTranslucent|ClosureKind::Burley
   |ClosureKind::DiffuseRamp|ClosureKind::Translucent
   |ClosureKind::AshikhminVelvet|ClosureKind::DiffuseToon|ClosureKind::Sheen
   |ClosureKind::BssrdfBurley|ClosureKind::BssrdfRandomWalk
   |ClosureKind::BssrdfRandomWalkSkin|ClosureKind::BssrdfRandomWalkLegacy)}}
#[derive(Clone,Copy,Debug)] pub struct ShaderClosure{
 pub kind:ClosureKind,pub n:Vec3,pub weight:Spectrum,
 pub alpha_x:f32,pub alpha_y:f32,pub ior:f32,
 pub oren_roughness:f32,pub phong_exponent:f32,
 pub hair_roughness:[f32;2],pub chiang_m0_roughness:f32,
 pub huang_roughness:f32,pub sheen_roughness:f32}
pub fn bsdf_get_specular_roughness_squared(sc:&ShaderClosure)->f32{
 if sc.kind.is_singular(){0.0}
 else if sc.kind.is_microfacet(){sc.alpha_x*sc.alpha_y}
 else{1.0}}
pub fn bsdf_get_roughness_pass_squared(sc:&ShaderClosure)->f32{
 if matches!(sc.kind,ClosureKind::OrenNayar|ClosureKind::RoughTranslucent){
  return sc.oren_roughness.powi(4);}
 if sc.kind.is_diffuse(){return -1.0;}
 bsdf_get_specular_roughness_squared(sc)}
pub fn bsdf_widen_dd(prev_dd:f32,widen_scale:f32,avg_roughness_squared:f32)->f32{
 if !(avg_roughness_squared>0.0){prev_dd}
 else{prev_dd.max(widen_scale*avg_roughness_squared.sqrt())}}
fn lambda_ggx(alpha2:f32,cos_n:f32)->f32{
 0.5*((1.0+alpha2*(1.0/(cos_n*cos_n)-1.0).max(0.0)).sqrt()-1.0)}
/// Bump-terminator shadowing (Conty & Kulla GGX term).
pub fn bump_shadowing_term(sd_n:Vec3,sc:&ShaderClosure,is_curve:bool,
  use_bump_correction:bool,i:Vec3,is_eval:bool)->f32{
 if sc.n==sd_n{return 1.0;}
 if is_curve{return 1.0;}
 let cos_ns_i=dot(sd_n,i);
 let cos_ns_n=dot(sd_n,sc.n);
 let cos_n_i=dot(sc.n,i);
 let is_diffuse=sc.kind.is_diffuse();
 if cos_ns_i*cos_ns_n*cos_n_i<0.0&&(is_eval||is_diffuse){return 0.0;}
 if !is_diffuse{return 1.0;}
 if !use_bump_correction{return 1.0;}
 let cos_i=cos_ns_i.abs();let cos_d=cos_ns_n.abs();
 if cos_d>=1.0||cos_i>=1.0{return 1.0;}
 if cos_i<1e-6{return 0.0;}
 let tan2_d=1.0/(cos_d*cos_d)-1.0;
 let bump_alpha2=saturate(0.125*tan2_d);
 1.0/(1.0+lambda_ggx(bump_alpha2,cos_i))}
pub fn shift_cos_in(cos_in:f32,frequency_multiplier:f32)->f32{
 let cos_in=cos_in.min(1.0);
 let angle=cos_in.clamp(-1.0,1.0).acos();
 (angle*frequency_multiplier).cos().max(0.0)/cos_in}
pub fn bsdf_is_transmission(sc:&ShaderClosure,wo:Vec3)->bool{
 dot(sc.n,wo)<0.0}
pub const LABEL_TRANSMIT_TRANSPARENT:i32=128;
pub const LABEL_RAY_PORTAL:i32=256;
/// Roughness/eta per closure kind for a given outgoing direction.
pub fn bsdf_roughness_eta(sc:&ShaderClosure,wo:Vec3)->([f32;2],f32){
 match sc.kind{
  ClosureKind::Transparent|ClosureKind::RayPortal=>([0.0,0.0],1.0),
  ClosureKind::MicrofacetGgx|ClosureKind::MicrofacetGgxRefraction
  |ClosureKind::MicrofacetGgxGlass|ClosureKind::ThinGlassTransmission
  |ClosureKind::MicrofacetBeckmann|ClosureKind::MicrofacetBeckmannRefraction
  |ClosureKind::MicrofacetBeckmannGlass=>
   ([sc.alpha_x,sc.alpha_y],
    if bsdf_is_transmission(sc,wo){sc.ior}else{1.0}),
  ClosureKind::AshikhminShirley=>([sc.alpha_x,sc.alpha_y],1.0),
  ClosureKind::PhongRamp=>{
   let a=(1.0/((sc.phong_exponent+2.0)/2.0)).sqrt();([a,a],1.0)}
  ClosureKind::HairReflection|ClosureKind::HairTransmission=>
   (sc.hair_roughness,1.0),
  ClosureKind::HairChiang=>
   ([sc.chiang_m0_roughness,sc.chiang_m0_roughness],1.0),
  ClosureKind::HairHuang=>([sc.huang_roughness,sc.huang_roughness],1.0),
  ClosureKind::Sheen=>([sc.sheen_roughness,sc.sheen_roughness],1.0),
  _=>([1.0,1.0],1.0)}}
pub fn bsdf_label(sc:&ShaderClosure,wo:Vec3,
  transparent_roughness_squared_threshold:f32)->i32{
 let mut label=match sc.kind{
  ClosureKind::Diffuse|ClosureKind::BssrdfBurley|ClosureKind::BssrdfRandomWalk
  |ClosureKind::BssrdfRandomWalkSkin|ClosureKind::BssrdfRandomWalkLegacy
  |ClosureKind::OrenNayar|ClosureKind::Burley|ClosureKind::DiffuseRamp
  |ClosureKind::AshikhminVelvet|ClosureKind::DiffuseToon|ClosureKind::Sheen
   =>LABEL_REFLECT|LABEL_DIFFUSE,
  ClosureKind::PhongRamp|ClosureKind::AshikhminShirley
  |ClosureKind::GlossyToon|ClosureKind::HairReflection|ClosureKind::HairHuang
   =>LABEL_REFLECT|LABEL_GLOSSY,
  ClosureKind::Translucent|ClosureKind::RoughTranslucent
   =>LABEL_TRANSMIT|LABEL_DIFFUSE,
  ClosureKind::Transparent=>LABEL_TRANSMIT|LABEL_TRANSPARENT,
  ClosureKind::RayPortal=>LABEL_TRANSMIT|LABEL_RAY_PORTAL,
  ClosureKind::MicrofacetGgx|ClosureKind::MicrofacetBeckmann
  |ClosureKind::MicrofacetGgxRefraction|ClosureKind::MicrofacetBeckmannRefraction
  |ClosureKind::MicrofacetGgxGlass|ClosureKind::MicrofacetBeckmannGlass=>{
   let glossy=sc.alpha_x*sc.alpha_y>2e-10;
   (if bsdf_is_transmission(sc,wo){LABEL_TRANSMIT}else{LABEL_REFLECT})
    |(if glossy{LABEL_GLOSSY}else{LABEL_SINGULAR})}
  ClosureKind::ThinGlassTransmission=>LABEL_TRANSMIT|LABEL_GLOSSY,
  ClosureKind::HairTransmission=>LABEL_TRANSMIT|LABEL_GLOSSY,
  ClosureKind::HairChiang=>
   (if bsdf_is_transmission(sc,wo){LABEL_TRANSMIT}else{LABEL_REFLECT})
    |LABEL_GLOSSY,
  ClosureKind::None=>LABEL_NONE};
 if label&LABEL_TRANSMIT!=0
   &&transparent_roughness_squared_threshold>=0.0
   &&bsdf_get_specular_roughness_squared(sc)
     <=transparent_roughness_squared_threshold{
  label|=LABEL_TRANSMIT_TRANSPARENT;}
 label}
/// Sample dispatch wrapper: `dispatch` performs the per-closure sampling;
/// this applies transparent-background labelling, shadow-terminator shift
/// and bump shadowing exactly as the original post-processing.
pub fn bsdf_sample<F>(sc:&ShaderClosure,sd_n:Vec3,ng:Vec3,is_curve:bool,
  use_bump_correction:bool,transparent_threshold:f32,
  shadow_terminator_offset:f32,mut dispatch:F)
 ->(Spectrum,Vec3,f32,i32)
 where F:FnMut(Vec3)->(Spectrum,Vec3,f32,i32){
 let geom_ng=if is_curve{sc.n}else{ng};
 let (mut eval,wo,pdf,mut label)=dispatch(geom_ng);
 if label&LABEL_TRANSMIT!=0{
  if transparent_threshold>=0.0&&label&LABEL_DIFFUSE==0
    &&bsdf_get_specular_roughness_squared(sc)<=transparent_threshold{
   label|=LABEL_TRANSMIT_TRANSPARENT;}
 }else if label!=LABEL_NONE{
  if shadow_terminator_offset>1.0{
   eval=scale(eval,shift_cos_in(dot(wo,sc.n),shadow_terminator_offset));}
  eval=scale(eval,bump_shadowing_term(sd_n,sc,is_curve,
    use_bump_correction,wo,false));
 }
 (eval,wo,pdf,label)}
/// Eval dispatch wrapper with bump shadowing + terminator shift.
pub fn bsdf_eval<F>(sc:&ShaderClosure,sd_n:Vec3,is_curve:bool,
  use_bump_correction:bool,shadow_terminator_offset:f32,wo:Vec3,
  mut dispatch:F)->(Spectrum,f32)
 where F:FnMut()->(Spectrum,f32){
 let bump=bump_shadowing_term(sd_n,sc,is_curve,use_bump_correction,wo,true);
 if bump==0.0{return (splat(0.0),0.0);}
 let (mut eval,pdf)=dispatch();
 eval=scale(eval,bump);
 if shadow_terminator_offset>1.0{
  let cos_no=dot(wo,sc.n);
  if cos_no>=0.0{eval=scale(eval,shift_cos_in(cos_no,shadow_terminator_offset));}}
 (eval,pdf)}
/// Which closures bsdf_blur affects, and the blurred alphas.
pub fn bsdf_blur(sc:&mut ShaderClosure,roughness:f32){
 match sc.kind{
  ClosureKind::MicrofacetGgx|ClosureKind::MicrofacetGgxRefraction
  |ClosureKind::MicrofacetGgxGlass|ClosureKind::ThinGlassTransmission
  |ClosureKind::MicrofacetBeckmann|ClosureKind::MicrofacetBeckmannRefraction
  |ClosureKind::MicrofacetBeckmannGlass|ClosureKind::AshikhminShirley=>{
   sc.alpha_x=sc.alpha_x.max(roughness);
   sc.alpha_y=sc.alpha_y.max(roughness);}
  ClosureKind::HairChiang=>{
   sc.chiang_m0_roughness=sc.chiang_m0_roughness.max(roughness);}
  ClosureKind::HairHuang=>{
   sc.huang_roughness=sc.huang_roughness.max(roughness);}
  _=>{}}}
pub fn bsdf_albedo<F>(sc:&ShaderClosure,reflection:bool,transmission:bool,
  estimate:F)->Spectrum where F:Fn(&ShaderClosure,bool,bool)->Spectrum{
 if sc.kind.is_microfacet()
   ||matches!(sc.kind,ClosureKind::HairChiang|ClosureKind::HairHuang){
  estimate(sc,reflection,transmission)
 }else{splat(1.0)}}
pub fn closure_albedo<F>(sc:&ShaderClosure,reflection:bool,transmission:bool,
  estimate:F)->Spectrum where F:Fn(&ShaderClosure,bool,bool)->Spectrum{
 mul(sc.weight,bsdf_albedo(sc,reflection,transmission,estimate))}
pub fn closure_layer_albedo<F>(sc:&ShaderClosure,estimate:F)->Spectrum
 where F:Fn(&ShaderClosure,bool,bool)->Spectrum{
 let a=bsdf_albedo(sc,true,false,estimate);
 scale(sc.weight,a[0].max(a[1]).max(a[2]))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn labels(){let sc=ShaderClosure{kind:ClosureKind::Transparent,
   n:[0.0,0.0,1.0],weight:splat(1.0),alpha_x:0.0,alpha_y:0.0,ior:1.0,
   oren_roughness:0.0,phong_exponent:0.0,hair_roughness:[0.0;2],
   chiang_m0_roughness:0.0,huang_roughness:0.0,sheen_roughness:0.0};
  assert_eq!(bsdf_get_specular_roughness_squared(&sc),0.0);
  assert!(bsdf_label(&sc,[0.0,0.0,-1.0],0.0)&LABEL_TRANSMIT_TRANSPARENT!=0);}}
