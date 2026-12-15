//! Spot light attenuation, sampling, pdf, uv, intersection, tree params.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/spot.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/spot.h";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: lamp inverse-transform fetch replaced by caller-supplied local ray/axes";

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

#[derive(Clone,Copy,Debug)]
pub struct SpotLight{pub co:Vec3,pub dir:Vec3,pub radius:f32,
    pub is_sphere:bool,pub eval_fac:f32,pub cos_half_spot_angle:f32,
    pub cos_half_larger_spread:f32,pub spot_smooth:f32,
    pub half_cot_half_spot_angle:f32}
/// Local ray: inverse-transformed, normalised, z negated (verified).
pub fn spot_light_to_local(ray:Vec3,axis_x:Vec3,axis_y:Vec3,axis_z:Vec3)
    ->Vec3{
    let mut r=normalize([dot(axis_x,ray),dot(axis_y,ray),dot(axis_z,ray)]);
    r[2]=-r[2];r}
pub fn spot_light_attenuation(spot:&SpotLight,local_ray:Vec3)->f32{
    smoothstep((local_ray[2]-spot.cos_half_spot_angle)*spot.spot_smooth)}
/// Barycentric uv: factor = half_cot/ray.z; (y*f+0.5, -(x+y)*f) verified.
pub fn spot_light_uv(ray:Vec3,half_cot_half_spot_angle:f32)->Vec2{
    let factor=half_cot_half_spot_angle/ray[2];
    [ray[1]*factor+0.5,-(ray[0]+ray[1])*factor]}
pub fn disk_light_sample(n:Vec3,rand:Vec2)->Vec3{
    let(ru,rv)=orthonormals(n);let uv=sample_uniform_disk(rand);
    add(scale(ru,uv[0]),scale(rv,uv[1]))}
pub fn light_pdf_area_to_solid_angle(ng:Vec3,i:Vec3,t:f32)->f32{
    let c=dot(ng,i);if c<=0.0{0.0}else{t*t/c}}
/// Sample: sphere form chooses visible-sphere cone vs spread cone by
/// comparing one-minus-cos values; disk form as point light. Attenuation
/// zero outside a volume segment rejects the sample (verified).
pub fn spot_light_sample(spot:&SpotLight,rand:Vec2,p:Vec3,n:Vec3,
    in_volume_segment:bool,has_transmission:bool,
    local_axes:(Vec3,Vec3,Vec3),ls:&mut LightSample)->bool{
    let r_sq=spot.radius*spot.radius;
    let to_p=sub(p,spot.co);let d_sq=len2(to_p);let d=d_sq.sqrt();
    if d==0.0{return false;}
    let light_n=scale(to_p,1.0/d);
    ls.eval_fac=spot.eval_fac;ls.kind=LightType::Spot;ls.t=f32::MAX;
    if spot.is_sphere{
        let cos_theta;
        if d_sq>r_sq{
            let spread=1.0-spot.cos_half_larger_spread;
            let angle=sin_sqr_to_one_minus_cos(r_sq/d_sq);
            if in_volume_segment||angle<spread{
                let(dir,c,pdf)=sample_uniform_cone(neg(light_n),angle,rand);
                ls.d=dir;cos_theta=c;ls.pdf=pdf;
            }else{
                let(dir,c,pdf)=sample_uniform_cone(spot.dir,spread,rand);
                ls.d=dir;cos_theta=c;ls.pdf=pdf;
                // Ray-sphere test for the spread-cone direction.
                let oc=sub(p,spot.co);let b=dot(oc,ls.d);
                let cc=len2(oc)-r_sq;let disc=b*b-cc;
                if disc<0.0{return false;}
                ls.t=-b-disc.sqrt();
                if ls.t<0.0{return false;}
                ls.p=add(p,scale(ls.d,ls.t));}
        }else if has_transmission{
            ls.d=sample_uniform_sphere(rand);ls.pdf=1.0/TAU*0.5;
            cos_theta=-dot(ls.d,light_n);
        }else{
            let(dir,pdf)=sample_cos_hemisphere(n,rand);
            ls.d=dir;ls.pdf=pdf;cos_theta=-dot(ls.d,light_n);}
        let local=spot_light_to_local(neg(ls.d),
            local_axes.0,local_axes.1,local_axes.2);
        if d_sq>r_sq{ls.eval_fac*=spot_light_attenuation(spot,local);}
        if !in_volume_segment&&ls.eval_fac==0.0{return false;}
        if ls.t==f32::MAX{
            let disc=(r_sq-d_sq+d_sq*cos_theta*cos_theta).max(0.0).sqrt();
            ls.t=d*cos_theta-disc.copysign(d_sq-r_sq);
            ls.p=add(p,scale(ls.d,ls.t));}
        ls.ng=normalize(sub(ls.p,spot.co));
        ls.p=add(spot.co,scale(ls.ng,spot.radius));
    }else{
        ls.p=spot.co;
        if r_sq>0.0{ls.p=add(ls.p,scale(disk_light_sample(light_n,rand),
                                        spot.radius));}
        let to=sub(ls.p,p);ls.t=length(to);
        if ls.t==0.0{return false;}
        ls.d=scale(to,1.0/ls.t);ls.ng=neg(ls.d);
        let local=spot_light_to_local(neg(ls.d),
            local_axes.0,local_axes.1,local_axes.2);
        ls.eval_fac*=spot_light_attenuation(spot,local);
        if !in_volume_segment&&ls.eval_fac==0.0{return false;}
        let invarea=if r_sq>0.0{1.0/(r_sq*PI)}else{1.0};
        ls.pdf=invarea*light_pdf_area_to_solid_angle(light_n,neg(ls.d),ls.t);}
    true}
pub fn spot_light_pdf(spot:&SpotLight,d_sq:f32,r_sq:f32,n:Vec3,d:Vec3,
                      had_transmission:bool)->f32{
    if d_sq>r_sq{
        return 1.0/TAU/sin_sqr_to_one_minus_cos(r_sq/d_sq)
            .min(1.0-spot.cos_half_larger_spread);}
    if had_transmission{1.0/TAU*0.5}else{pdf_cos_hemisphere(n,d)}}
pub fn spot_light_intersect(spot:&SpotLight,origin:Vec3,dir:Vec3,tmax:f32)
    ->Option<f32>{
    if !spot.is_sphere||spot.radius==0.0{return None;}
    let oc=sub(origin,spot.co);let b=dot(oc,dir);
    let c=len2(oc)-spot.radius*spot.radius;let disc=b*b-c;
    if disc<0.0{return None;}
    let t=-b-disc.sqrt();
    if t>=0.0&&t<=tmax{Some(t)}else{None}}
pub fn spot_light_eval_from_intersection(spot:&SpotLight,local_ray:Vec3,
                                         pdf:f32)->LightEval{
    LightEval{eval_fac:spot.eval_fac
        *spot_light_attenuation(spot,local_ray),pdf}}
pub fn spot_light_valid_ray_segment(spot:&SpotLight,p:Vec3)->bool{
    dot(sub(spot.co,p),spot.dir)>0.0}
pub fn spot_light_tree_parameters(spot:&SpotLight,p:Vec3)->(f32,Vec2,Vec3){
    let to=sub(spot.co,p);let d=length(to).max(1e-16);
    (spot.cos_half_larger_spread,[d-spot.radius,d+spot.radius],
     scale(to,1.0/d))}
#[cfg(test)]mod tests{use super::*;
 fn spot()->SpotLight{SpotLight{co:[0.0,0.0,3.0],dir:[0.0,0.0,-1.0],
   radius:0.1,is_sphere:false,eval_fac:1.0,cos_half_spot_angle:0.5,
   cos_half_larger_spread:0.4,spot_smooth:4.0,
   half_cot_half_spot_angle:0.5}}
 #[test]fn attenuation(){assert_eq!(spot_light_attenuation(&spot(),
   [0.0,0.0,1.0]),1.0);
   assert_eq!(spot_light_attenuation(&spot(),[0.0,0.0,0.0]),0.0);}
 #[test]fn uv_center(){assert_eq!(spot_light_uv([0.0,0.0,1.0],0.5),
   [0.5,0.0]);}
 #[test]fn sample(){let mut ls=LightSample::default();
   let axes=([1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,-1.0]);
   assert!(spot_light_sample(&spot(),[0.5,0.5],[0.0;3],[0.0,0.0,1.0],
     false,false,axes,&mut ls));}}
