//! Background (world) light: map, sun disc, portals, method mixing.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/background.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/background.h";
pub const ORIGINAL_LINES: u32 = 509;
pub const STATUS: &str = "written-partial: portal geometry fetch and map CDF texture replaced by CDF/portal stand-ins; method mixing kept";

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
pub enum LightType{Point,Distant,Background,Area,Spot,Sun,Triangle}
#[derive(Clone,Copy,Debug)]
pub struct LightSample{pub p:Vec3,pub ng:Vec3,pub t:f32,pub d:Vec3,
    pub pdf:f32,pub pdf_selection:f32,pub eval_fac:f32,pub object:i32,
    pub prim:i32,pub shader:i32,pub group:i32,pub kind:LightType,
    pub emitter_id:i32}
impl Default for LightSample{fn default()->Self{Self{p:[0.0;3],
    ng:[0.0,0.0,1.0],t:f32::MAX,d:[0.0,0.0,1.0],pdf:0.0,pdf_selection:0.0,
    eval_fac:0.0,object:-1,prim:-1,shader:-1,group:0,
    kind:LightType::Point,emitter_id:-1}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightEval{pub eval_fac:f32,pub pdf:f32}

/// Equirectangular direction <-> uv.
pub fn direction_to_uv(d:Vec3)->Vec2{
    let u=0.5+d[1].atan2(d[0])/TAU;
    let v=d[2].clamp(-1.0,1.0).acos()/PI;[u,v]}
pub fn uv_to_direction(uv:Vec2)->Vec3{
    let phi=(uv[0]-0.5)*TAU;let theta=uv[1]*PI;
    [theta.sin()*phi.cos(),theta.sin()*phi.sin(),theta.cos()]}
/// Map pdf: cdf_weight / (2 pi^2 sin(theta) * cdf_last_u * cdf_last_v),
/// zero at the poles / zero denominator (verified form).
pub fn background_map_pdf(uv:Vec2,cdf_weight:f32,cdf_last:Vec2)->f32{
    let sin_theta=(PI*uv[1]).sin();
    let denom=(TAU*PI*sin_theta)*cdf_last[0]*cdf_last[1];
    if sin_theta==0.0||denom==0.0{0.0}else{cdf_weight/denom}}
pub fn background_map_sample(rand:Vec2,cdf_last:Vec2)->(Vec3,f32){
    let d=uv_to_direction(rand);
    (d,background_map_pdf(rand,1.0,cdf_last))}
/// Sun disc: uniform cone around sun direction.
pub fn background_sun_sample(sun_dir:Vec3,one_minus_cos:f32,rand:Vec2)
    ->(Vec3,f32){
    let(d,_,pdf)=sample_uniform_cone(sun_dir,one_minus_cos,rand);(d,pdf)}
pub fn background_sun_pdf(sun_dir:Vec3,d:Vec3,one_minus_cos:f32)->f32{
    if dot(sun_dir,d)<1.0-one_minus_cos||one_minus_cos<=0.0{0.0}
    else{1.0/(TAU*one_minus_cos)}}
#[derive(Clone,Copy,Debug)]
pub struct Portal{pub co:Vec3,pub ng:Vec3,pub axis_u:Vec3,pub axis_v:Vec3,
    pub len_u:f32,pub len_v:f32,pub round:bool}
/// Portal pdf averaged over possible portals; side test uses the 1e-4
/// threshold on dot(dir, P-lightpos) (verified).
pub fn background_portal_pdf(portals:&[Portal],p:Vec3,d:Vec3)->f32{
    let mut pdf=0.0;let mut possible=0;
    for portal in portals{
        if dot(d,sub(p,portal.co))>1e-4{continue;}
        let denom=dot(d,portal.ng);
        if denom>=0.0{continue;}
        let t=dot(sub(portal.co,p),portal.ng)/denom;
        if t<1e-4{continue;}
        possible+=1;
        let area=if portal.round{PI/4.0*portal.len_u*portal.len_v}
            else{portal.len_u*portal.len_v};
        if area>0.0{pdf+=t*t/(area*(-denom));}}
    if possible>0{pdf/possible as f32}else{0.0}}
pub fn background_num_possible_portals(portals:&[Portal],p:Vec3)->usize{
    portals.iter().filter(|portal|dot(sub(portal.co,p),portal.ng)<0.0).count()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BackgroundMethod{Portal=0,Sun=1,Map=2}
/// Method probabilities: normalised portal/sun/map weights; all-zero
/// falls back to uniform sphere pdf 1/(4 pi) (verified).
pub fn background_method_probs(portal:f32,sun:f32,map:f32)->([f32;3],f32){
    let fac=portal+sun+map;
    if fac==0.0{return ([0.0;3],1.0/(4.0*PI));}
    ([portal/fac,sun/fac,map/fac],0.0)}
pub fn background_light_pdf(p:Vec3,d:Vec3,portals:&[Portal],
    sun_dir:Vec3,sun_one_minus_cos:f32,map_cdf_last:Vec2,
    weights:[f32;3])->f32{
    let(probs,fallback)=background_method_probs(weights[0],weights[1],weights[2]);
    if fallback>0.0{return fallback;}
    let mut pdf=0.0;
    if probs[0]>0.0{pdf+=probs[0]*background_portal_pdf(portals,p,d);}
    if probs[1]>0.0{pdf+=probs[1]*background_sun_pdf(sun_dir,d,sun_one_minus_cos);}
    if probs[2]>0.0{let uv=direction_to_uv(d);
        pdf+=probs[2]*background_map_pdf(uv,1.0,map_cdf_last);}
    pdf}
pub fn background_light_sample(p:Vec3,rand:Vec2,portals:&[Portal],
    sun_dir:Vec3,sun_one_minus_cos:f32,map_cdf_last:Vec2,
    weights:[f32;3],ls:&mut LightSample)->bool{
    let(probs,fallback)=background_method_probs(weights[0],weights[1],weights[2]);
    let(d,pdf)=if fallback>0.0{
        (sample_uniform_sphere(rand),fallback)}
    else if rand[0]<probs[0]&&!portals.is_empty(){
        let portal=&portals[0];
        let offset=if portal.round{
            let uv=sample_uniform_disk(rand);
            add(scale(portal.axis_u,uv[0]*portal.len_u*0.5),
                scale(portal.axis_v,uv[1]*portal.len_v*0.5))}
        else{add(scale(portal.axis_u,(2.0*rand[0]-1.0)*portal.len_u*0.5),
                 scale(portal.axis_v,(2.0*rand[1]-1.0)*portal.len_v*0.5))};
        let target=add(portal.co,offset);
        (normalize(sub(target,p)),probs[0])}
    else if rand[0]<probs[0]+probs[1]{
        let(d,p)=background_sun_sample(sun_dir,sun_one_minus_cos,rand);
        (d,probs[1]*p)}
    else{let(d,p)=background_map_sample(rand,map_cdf_last);(d,probs[2]*p)};
    ls.p=d;ls.d=d;ls.ng=neg(d);ls.t=f32::MAX;ls.pdf=pdf;
    ls.eval_fac=1.0;ls.kind=LightType::Background;pdf>0.0}
/// Tree parameters for background: cos_theta_u=-1, distance (1,1).
pub fn background_light_tree_parameters(centroid:Vec3)->(f32,Vec2,Vec3){
    (-1.0,[1.0,1.0],neg(centroid))}
pub fn background_light_clamp_dd(dd:f32,max_dd:f32)->f32{dd.min(max_dd)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn uv_roundtrip(){let d=normalize([1.0,2.0,3.0]);
   let back=uv_to_direction(direction_to_uv(d));
   assert!(length(sub(d,back))<1e-5);}
 #[test]fn fallback_pdf(){assert!((background_light_pdf([0.0;3],
   [0.0,0.0,1.0],&[],[0.0,0.0,1.0],0.01,[1.0,1.0],[0.0;3])
   -1.0/(4.0*PI)).abs()<1e-7);}
 #[test]fn sun_pdf(){assert!(background_sun_pdf([0.0,0.0,1.0],
   [0.0,0.0,1.0],0.01)>0.0);
   assert_eq!(background_sun_pdf([0.0,0.0,1.0],[0.0,0.0,-1.0],0.01),0.0);}}
