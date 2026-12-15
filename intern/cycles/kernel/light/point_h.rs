//! Point/sphere light sampling, pdf, uv, MNEE update, tree parameters.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/point.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/point.h";
pub const ORIGINAL_LINES: u32 = 223;
pub const STATUS: &str = "written-partial: lamp transform fetch replaced by caller-supplied inverse axes";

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
pub struct PointLight{pub co:Vec3,pub radius:f32,pub is_sphere:bool,
    pub eval_fac:f32}
pub fn disk_light_sample(n:Vec3,rand:Vec2)->Vec3{
    let(ru,rv)=orthonormals(n);let uv=sample_uniform_disk(rand);
    add(scale(ru,uv[0]),scale(rv,uv[1]))}
pub fn light_pdf_area_to_solid_angle(ng:Vec3,i:Vec3,t:f32)->f32{
    let c=dot(ng,i);if c<=0.0{0.0}else{t*t/c}}
/// Sphere: uniform cone outside (one_minus_cos from r^2/d^2), inside
/// uniform sphere with transmission (pdf 1/(4pi) via M_1_2PI*0.5) else
/// cosine hemisphere; law-of-cosines distance, remap onto sphere.
/// Disk form: oriented disk, invarea 1/(r^2 pi) or 1 (verified).
pub fn point_light_sample(light:&PointLight,rand:Vec2,p:Vec3,n:Vec3,
    has_transmission:bool,ls:&mut LightSample)->bool{
    let r_sq=light.radius*light.radius;
    let to_p=sub(p,light.co);let d_sq=len2(to_p);let d=d_sq.sqrt();
    if d==0.0{return false;}
    let light_n=scale(to_p,1.0/d);
    ls.eval_fac=light.eval_fac;ls.kind=LightType::Point;
    if light.is_sphere{
        let cos_theta;
        if d_sq>r_sq{
            let one_minus_cos=sin_sqr_to_one_minus_cos(r_sq/d_sq);
            let(dir,c,pdf)=sample_uniform_cone(neg(light_n),one_minus_cos,rand);
            ls.d=dir;cos_theta=c;ls.pdf=pdf;
        }else if has_transmission{
            ls.d=sample_uniform_sphere(rand);
            ls.pdf=1.0/TAU*0.5;cos_theta=-dot(ls.d,light_n);
        }else{
            let(dir,pdf)=sample_cos_hemisphere(n,rand);
            ls.d=dir;ls.pdf=pdf;cos_theta=-dot(ls.d,light_n);}
        let disc=(r_sq-d_sq+d_sq*cos_theta*cos_theta).max(0.0).sqrt();
        ls.t=d*cos_theta-disc.copysign(d_sq-r_sq);
        ls.p=add(p,scale(ls.d,ls.t));
        ls.ng=normalize(sub(ls.p,light.co));
        ls.p=add(light.co,scale(ls.ng,light.radius));
    }else{
        ls.p=light.co;
        if r_sq>0.0{ls.p=add(ls.p,scale(disk_light_sample(light_n,rand),
                                        light.radius));}
        let to=sub(ls.p,p);ls.t=length(to);
        if ls.t==0.0{return false;}
        ls.d=scale(to,1.0/ls.t);ls.ng=neg(ls.d);
        let invarea=if r_sq>0.0{1.0/(r_sq*PI)}else{1.0};
        ls.pdf=invarea*light_pdf_area_to_solid_angle(light_n,neg(ls.d),ls.t);}
    true}
pub fn sphere_light_pdf(d_sq:f32,r_sq:f32,n:Vec3,d:Vec3,
                        had_transmission:bool)->f32{
    if d_sq>r_sq{return 1.0/TAU/sin_sqr_to_one_minus_cos(r_sq/d_sq);}
    if had_transmission{1.0/TAU*0.5}else{pdf_cos_hemisphere(n,d)}}
/// Sphere uv in barycentric notation (uv.y, 1-uv.x-uv.y) (verified).
pub fn point_light_uv(ng:Vec3)->Vec2{
    let u=0.5+ng[1].atan2(ng[0])/TAU;
    let v=ng[2].clamp(-1.0,1.0).acos()/PI;
    [v,1.0-u-v]}
/// MNEE update: area-measure pdf via jacobian
/// 0.5*|d^2-r^2-t^2|/(r*t*t^2) for spheres, eval_fac*4pi for disks.
pub fn point_light_mnee_sample_update(light:&PointLight,p:Vec3,n:Vec3,
    had_transmission:bool,ls:&mut LightSample){
    let to=sub(ls.p,p);ls.t=length(to);
    if ls.t>0.0{ls.d=scale(to,1.0/ls.t);}
    ls.eval_fac=light.eval_fac;
    if light.is_sphere{
        let d_sq=len2(sub(p,light.co));let r_sq=light.radius*light.radius;
        let t_sq=ls.t*ls.t;
        let jac=0.5*(d_sq-r_sq-t_sq).abs()/(light.radius*ls.t*t_sq);
        ls.pdf=sphere_light_pdf(d_sq,r_sq,n,ls.d,had_transmission)*jac;
        ls.ng=normalize(sub(ls.p,light.co));
    }else{
        ls.pdf=ls.eval_fac*4.0*PI;ls.ng=neg(ls.d);}}
pub fn point_light_intersect(light:&PointLight,origin:Vec3,dir:Vec3,
                             tmax:f32)->Option<f32>{
    if !light.is_sphere||light.radius==0.0{return None;}
    let oc=sub(origin,light.co);
    let b=dot(oc,dir);let c=len2(oc)-light.radius*light.radius;
    let disc=b*b-c;if disc<0.0{return None;}
    let t=-b-disc.sqrt();
    if t>=0.0&&t<=tmax{Some(t)}else{None}}
pub fn point_light_tree_parameters(light:&PointLight,p:Vec3)
    ->(f32,Vec2,Vec3){
    let to=sub(light.co,p);let d=length(to).max(1e-16);
    let cos_u=(1.0-(light.radius/d).powi(2)).max(0.0).sqrt();
    (cos_u,[d-light.radius,d+light.radius],scale(to,1.0/d))}
#[cfg(test)]mod tests{use super::*;
 fn sph()->PointLight{PointLight{co:[0.0,0.0,3.0],radius:0.5,
   is_sphere:true,eval_fac:2.0}}
 #[test]fn sphere_sample(){let mut ls=LightSample::default();
   assert!(point_light_sample(&sph(),[0.5,0.5],[0.0;3],[0.0,0.0,1.0],
     false,&mut ls));
   assert!((length(sub(ls.p,sph().co))-0.5).abs()<1e-5&&ls.pdf>0.0);}
 #[test]fn pdf_inside(){assert!((sphere_light_pdf(0.1,1.0,[0.0,0.0,1.0],
   [0.0,0.0,1.0],true)-1.0/(4.0*PI)).abs()<1e-7);}
 #[test]fn intersect(){assert!(point_light_intersect(&sph(),[0.0;3],
   [0.0,0.0,1.0],10.0).is_some());}}
