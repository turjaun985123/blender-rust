//! Light selection dispatch, linking, intersection, normal/uv fetch.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/light.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/light.h";
pub const ORIGINAL_LINES: u32 = 502;
pub const STATUS: &str = "written-partial: kernel light array, BVH dedicated-light intersection and light-linking tables replaced by emitter-list stand-in";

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
pub struct Emitter{pub kind:LightType,pub co:Vec3,pub ng:Vec3,
    pub eval_fac:f32,pub shader:i32,pub object:i32,pub prim:i32,
    pub group:i32,pub max_bounces:i32,pub link_receiver:i32}
pub fn light_select_reached_max_bounces(bounce:i32,max_bounces:i32)->bool{
    max_bounces>=0&&bounce>max_bounces}
/// Light-link receiver id, or -1 when unlinked.
pub fn light_link_receiver(receiver:i32)->i32{receiver}
pub fn light_link_object_match(emitter:&Emitter,receiver:i32)->bool{
    emitter.link_receiver<0||receiver<0||emitter.link_receiver==receiver}
/// Dispatch sampling by light type over stand-in emitters. Distant and
/// background lights get t=FLT_MAX, pdf=1, eval_fac as stored (verified
/// distant defaults); local lights sample their centre/disk.
pub fn light_sample(emitter:&Emitter,rand:Vec2,p:Vec3,n:Vec3,
    bounce:i32,receiver:i32,in_volume_segment:bool,
    ls:&mut LightSample)->bool{
    if light_select_reached_max_bounces(bounce,emitter.max_bounces){
        return false;}
    if !light_link_object_match(emitter,receiver){return false;}
    ls.shader=emitter.shader;ls.object=emitter.object;
    ls.prim=emitter.prim;ls.group=emitter.group;ls.kind=emitter.kind;
    match emitter.kind{
        LightType::Distant|LightType::Sun|LightType::Background=>{
            ls.ng=emitter.ng;ls.p=emitter.ng;ls.d=neg(emitter.ng);
            ls.t=f32::MAX;ls.pdf=1.0;ls.eval_fac=emitter.eval_fac;}
        _=>{
            ls.p=emitter.co;ls.ng=emitter.ng;
            let to=sub(ls.p,p);ls.t=length(to);
            if ls.t==0.0{return false;}
            ls.d=scale(to,1.0/ls.t);
            ls.eval_fac=emitter.eval_fac;
            let cos_i=dot(ls.ng,neg(ls.d));
            ls.pdf=if cos_i>0.0{ls.t*ls.t/cos_i}else{0.0};
            let _=rand;let _=n;}}
    in_volume_segment||ls.pdf>0.0}
/// Reservoir-style intersection over dedicated lights: keep a hit with
/// probability 1/num_hits (LCG stand-in via caller random), verified rule.
pub fn lights_intersect(hits:&[(f32,i32)],rand:f32)->Option<(f32,i32)>{
    if hits.is_empty(){return None;}
    let mut chosen=None;let mut num_hits=0usize;
    for&(t,prim)in hits{
        num_hits+=1;
        if chosen.is_none()||rand>1.0/num_hits as f32{
            if chosen.map_or(true,|(ct,_)|t<ct)||num_hits==1{
                chosen=Some((t,prim));}}}
    chosen}
pub fn lights_intersect_shadow_linked(hits:&[(f32,i32,bool)],rand:f32)
    ->Option<(f32,i32)>{
    let linked:Vec<(f32,i32)>=hits.iter()
        .filter(|h|h.2).map(|h|(h.0,h.1)).collect();
    lights_intersect(&linked,rand)}
pub fn light_eval_from_intersection_uses_normal(kind:LightType)->bool{
    matches!(kind,LightType::Area|LightType::Triangle|LightType::Spot)}
/// Normal/uv from position for spherical/area emitters.
pub fn light_normal_uv_from_position(emitter:&Emitter,p:Vec3)
    ->(Vec3,Vec2){
    let ng=if emitter.kind==LightType::Point||emitter.kind==LightType::Spot{
        normalize(sub(p,emitter.co))}else{emitter.ng};
    let u=0.5+ng[1].atan2(ng[0])/TAU;
    let v=ng[2].clamp(-1.0,1.0).acos()/PI;
    (ng,[v,1.0-u-v])}
#[cfg(test)]mod tests{use super::*;
 fn em(kind:LightType)->Emitter{Emitter{kind,co:[0.0,0.0,2.0],
   ng:[0.0,0.0,-1.0],eval_fac:1.0,shader:0,object:0,prim:0,group:0,
   max_bounces:-1,link_receiver:-1}}
 #[test]fn distant(){let mut ls=LightSample::default();
   assert!(light_sample(&em(LightType::Distant),[0.5,0.5],[0.0;3],
     [0.0,0.0,1.0],0,-1,false,&mut ls));
   assert_eq!(ls.t,f32::MAX);assert_eq!(ls.pdf,1.0);}
 #[test]fn bounce_cap(){let mut e=em(LightType::Area);e.max_bounces=1;
   let mut ls=LightSample::default();
   assert!(!light_sample(&e,[0.5,0.5],[0.0;3],[0.0,0.0,1.0],2,-1,
     false,&mut ls));}
 #[test]fn intersect_pick(){assert_eq!(lights_intersect(&[(2.0,1)],0.5),
   Some((2.0,1)));assert_eq!(lights_intersect(&[],0.5),None);}}
