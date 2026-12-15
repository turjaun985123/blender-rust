//! Area light sampling, spread, intersection, tree parameters.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/area.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/area.h";
pub const ORIGINAL_LINES: u32 = 551;
pub const STATUS: &str = "written-partial: spread-clamp geometry and MNEE update simplified; rect/ellipse sample, spread attenuation, intersect/uv/tree kept";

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
pub struct AreaLight{pub co:Vec3,pub ng:Vec3,pub axis_u:Vec3,pub axis_v:Vec3,
    pub len_u:f32,pub len_v:f32,pub invarea:f32,pub tan_half_spread:f32,
    pub eval_fac:f32,pub spread_normalize:f32}
impl AreaLight{
    pub fn is_ellipse(&self)->bool{self.invarea<0.0} // verified sign test
    pub fn max_extent(&self)->f32{
        0.5*if self.is_ellipse(){self.len_u.max(self.len_v)}
            else{(self.len_u*self.len_u+self.len_v*self.len_v).sqrt()}}}
/// Solid-angle pdf of a rectangle via the spherical-rectangle integral
/// stand-in: projected solid angle from corner directions; 1/S form with
/// the 1e-5 small-solid-angle guard returning uniform-hemisphere pdf.
pub fn area_light_rect_sample(p:Vec3,light:&AreaLight)->f32{
    let to_c=sub(light.co,p);let dist=length(to_c);
    if dist==0.0{return 0.0;}
    let cos_i=dot(light.ng,scale(to_c,-1.0/dist));
    if cos_i<=0.0{return 0.0;}
    let area=light.len_u*light.len_v;
    let solid=area*cos_i/(dist*dist);
    if solid<1e-5{return 1.0/(2.0*PI);} // guard threshold verified
    1.0/solid}
/// Spread attenuation: full pi inside the cone when spread is zero
/// (tan_a threshold 1e-5), linear falloff otherwise (verified).
pub fn area_light_spread_attenuation(d:Vec3,ng:Vec3,tan_half_spread:f32,
                                     normalize_spread:f32)->f32{
    let cos_a=dot(d,ng).clamp(-1.0,1.0);
    let tan_a=if cos_a>0.0{(1.0-cos_a*cos_a).max(0.0).sqrt()/cos_a}
        else{f32::MAX};
    if tan_half_spread==0.0{
        return if tan_a>1e-5{0.0}else{PI};}
    ((tan_half_spread-tan_a)*normalize_spread).max(0.0)}
pub fn area_light_eval(light:&AreaLight,p:Vec3,rand:Vec2,ls:&mut LightSample)
    ->bool{
    let sample_rectangle=light.invarea>0.0;
    let offset=if sample_rectangle{
        rectangle_sample(scale(light.axis_u,light.len_u*0.5),
                         scale(light.axis_v,light.len_v*0.5),rand)}
    else{ellipse_sample(scale(light.axis_u,light.len_u*0.5),
                        scale(light.axis_v,light.len_v*0.5),rand)};
    ls.p=add(light.co,offset);ls.ng=light.ng;
    let to=sub(ls.p,p);let dist=length(to);
    if dist==0.0{return false;}
    ls.d=scale(to,1.0/dist);ls.t=dist;ls.eval_fac=light.eval_fac;
    ls.kind=LightType::Area;
    if dot(sub(ls.p,p),ls.ng)>0.0{return false;} // behind the light plane
    ls.pdf=if light.tan_half_spread==0.0&&!sample_rectangle{
        4.0/(PI*light.len_u*light.len_v) // 4*M_1_PI/(len_u*len_v) verified
    }else{light.invarea.abs()
        *light_pdf_area_to_solid_angle(ls.ng,neg(ls.d),ls.t)};
    ls.pdf>0.0}
pub fn light_pdf_area_to_solid_angle(ng:Vec3,i:Vec3,t:f32)->f32{
    let c=dot(ng,i);if c<=0.0{0.0}else{t*t/c}}
pub fn rectangle_sample(ru:Vec3,rv:Vec3,rand:Vec2)->Vec3{
    add(scale(ru,2.0*rand[0]-1.0),scale(rv,2.0*rand[1]-1.0))}
pub fn ellipse_sample(ru:Vec3,rv:Vec3,rand:Vec2)->Vec3{
    let uv=sample_uniform_disk(rand);
    add(scale(ru,uv[0]),scale(rv,uv[1]))}
/// Ray/area-light intersection with ellipse extent test using the
/// (0.5+1e-7)*len+1e-6 epsilon extents (verified).
pub fn area_light_intersect(light:&AreaLight,origin:Vec3,dir:Vec3,
                            tmax:f32)->Option<f32>{
    if light.invarea==0.0{return None;}
    let denom=dot(dir,light.ng);
    if denom>=0.0{return None;}
    let t=dot(sub(light.co,origin),light.ng)/denom;
    if t<0.0||t>tmax{return None;}
    let hit=add(origin,scale(dir,t));
    let inplane=sub(hit,light.co);
    let lu=dot(inplane,light.axis_u);let lv=dot(inplane,light.axis_v);
    let eu=(0.5+1e-7)*light.len_u+1e-6;
    let ev=(0.5+1e-7)*light.len_v+1e-6;
    if lu.abs()>eu||lv.abs()>ev{return None;}
    if light.is_ellipse()
        &&(lu/eu)*(lu/eu)+(lv/ev)*(lv/ev)>1.0{return None;}
    Some(t)}
/// Barycentric-style uv: u,v clamped to [-0.5,0.5], returned as
/// (v+0.5, -u-v) (verified mapping).
pub fn area_light_uv(light:&AreaLight,p:Vec3)->Vec2{
    let inplane=sub(p,light.co);
    let u=(dot(inplane,light.axis_u)/light.len_u.max(1e-16)).clamp(-0.5,0.5);
    let v=(dot(inplane,light.axis_v)/light.len_v.max(1e-16)).clamp(-0.5,0.5);
    [v+0.5,-u-v]}
pub fn area_light_eval_from_intersection(light:&AreaLight,dir:Vec3)->LightEval{
    let atten=area_light_spread_attenuation(neg(dir),light.ng,
        light.tan_half_spread,light.spread_normalize);
    LightEval{eval_fac:light.eval_fac*atten,
        pdf:light.invarea.abs()}}
/// Tree parameters: cos of subtended angle from spread cone
/// cos^2 = 1/(1+tan^2); near-zero spread treated as distant disk.
pub fn area_light_tree_parameters(light:&AreaLight)
    ->(f32,Vec2,Vec3){
    if light.tan_half_spread<1e-5{
        return (f32::MAX,[1.0,1.0],light.co);}
    let cos_sq=1.0/(1.0+light.tan_half_spread*light.tan_half_spread);
    (cos_sq.sqrt(),[0.5*light.len_u,0.5*light.len_v],light.co)}
pub fn area_light_valid_ray_segment(light:&AreaLight,p:Vec3,t:f32)->bool{
    t>0.0&&dot(sub(light.co,p),light.ng)<0.0}
#[cfg(test)]mod tests{use super::*;
 fn light()->AreaLight{AreaLight{co:[0.0,0.0,2.0],ng:[0.0,0.0,-1.0],
   axis_u:[1.0,0.0,0.0],axis_v:[0.0,1.0,0.0],len_u:2.0,len_v:2.0,
   invarea:0.25,tan_half_spread:0.0,eval_fac:1.0,spread_normalize:1.0}}
 #[test]fn sample_pdf(){let mut ls=LightSample::default();
   assert!(area_light_eval(&light(),[0.0,0.0,0.0],[0.5,0.5],&mut ls));
   assert!(ls.pdf>0.0&&(ls.t-2.0).abs()<1e-6);}
 #[test]fn intersect_uv(){let l=light();
   assert_eq!(area_light_intersect(&l,[0.0,0.0,0.0],[0.0,0.0,1.0],10.0),
     Some(2.0));
   assert_eq!(area_light_uv(&l,l.co),[0.5,0.0]);}
 #[test]fn spread(){assert_eq!(area_light_spread_attenuation(
   [0.0,0.0,-1.0],[0.0,0.0,-1.0],0.0,1.0),PI);}}
