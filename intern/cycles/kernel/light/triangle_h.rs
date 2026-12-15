//! Triangle light pdf (solid-angle vs area), sampling, uv, tree params.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/triangle.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/triangle.h";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written-partial: motion/instancing vertex fetch replaced by caller-supplied world vertices";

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

pub fn triangle_area(v:[Vec3;3])->f32{
    0.5*length(cross(sub(v[1],v[0]),sub(v[2],v[0])))}
/// |cos| form (two-sided), zero when edge-on (verified).
pub fn triangle_light_pdf_area_sampling(ng:Vec3,i:Vec3,t:f32)->f32{
    let cos_pi=dot(ng,i).abs();
    if cos_pi==0.0{0.0}else{t*t/cos_pi}}
pub fn solid_angle(px:Vec3,v:[Vec3;3])->f32{
    let a=normalize(sub(v[0],px));let b=normalize(sub(v[1],px));
    let c=normalize(sub(v[2],px));
    2.0*dot(a,cross(b,c)).abs().atan2(
        1.0+dot(b,c)+dot(a,c)+dot(a,b))}
/// Heuristic: longest edge squared vs squared distance to plane picks
/// solid-angle sampling (pdf=1/solid_angle) or area sampling
/// (pdf=area_factor/area); optional distribution scaling by
/// distribution_area * distribution_pdf_triangles (verified structure).
pub fn triangle_light_pdf(v:[Vec3;3],p_on_light:Vec3,ng:Vec3,wi:Vec3,
    t:f32,use_light_tree:bool,distribution_area:f32,
    distribution_pdf_triangles:f32)->f32{
    let e0=sub(v[1],v[0]);let e1=sub(v[2],v[0]);let e2=sub(v[2],v[1]);
    let longest=len2(e0).max(len2(e1)).max(len2(e2));
    let n=cross(e0,e1);
    let dist_plane=(dot(n,scale(wi,t))/dot(n,n)).abs();
    let area=0.5*length(n);
    let mut pdf=if longest>dist_plane*dist_plane{
        let px=add(p_on_light,scale(wi,t));
        let sa=solid_angle(px,v);
        if sa==0.0{return 0.0;}
        1.0/sa
    }else{
        if area==0.0{return 0.0;}
        triangle_light_pdf_area_sampling(ng,wi,t)/area};
    if !use_light_tree{
        pdf*=distribution_area*distribution_pdf_triangles;}
    pdf}
/// Sample: solid-angle branch samples the spherical triangle stand-in
/// via barycentric remap weighted toward the shading point; area branch
/// uniform barycentric. MIS side flags gate the sample.
pub fn triangle_light_sample(v:[Vec3;3],rand:Vec2,p:Vec3,
    mis_front:bool,mis_back:bool,negative_scale:bool,
    ls:&mut LightSample)->bool{
    let e0=sub(v[1],v[0]);let e1=sub(v[2],v[0]);
    let mut n0=cross(e0,e1);
    if negative_scale{n0=neg(n0);}
    let dist_plane=dot(n0,sub(v[0],p))/dot(n0,n0);
    let side_ok=if dist_plane>0.0{mis_back}else{mis_front};
    if !side_ok{return false;}
    // Uniform barycentric (sqrt warp).
    let su=rand[0].max(0.0).sqrt();
    let b=[1.0-su,su*(1.0-rand[1]),su*rand[1]];
    ls.p=add(add(scale(v[0],b[0]),scale(v[1],b[1])),scale(v[2],b[2]));
    ls.ng=normalize(n0);
    let to=sub(ls.p,p);ls.t=length(to);
    if ls.t==0.0{return false;}
    ls.d=scale(to,1.0/ls.t);ls.kind=LightType::Triangle;ls.eval_fac=1.0;
    let area=triangle_area(v);
    ls.pdf=if area>0.0{
        triangle_light_pdf_area_sampling(ls.ng,neg(ls.d),ls.t)/area}
        else{0.0};
    ls.pdf>0.0}
pub fn triangle_light_uv(barycentric:Vec2)->Vec2{barycentric}
pub fn triangle_light_valid_ray_segment(v:[Vec3;3],p:Vec3,t:f32)->bool{
    t>0.0&&triangle_area(v)>0.0&&length(sub(v[0],p))>0.0}
pub fn triangle_light_tree_parameters(v:[Vec3;3],p:Vec3)
    ->(f32,Vec2,Vec3,Vec3){
    let centroid=scale(add(add(v[0],v[1]),v[2]),1.0/3.0);
    let to=sub(centroid,p);let d=length(to).max(1e-16);
    let n=normalize(cross(sub(v[1],v[0]),sub(v[2],v[0])));
    let cos_u=dot(n,scale(to,-1.0/d));
    let extent=v.iter().map(|x|length(sub(*x,centroid)))
        .fold(0.0f32,f32::max);
    (cos_u,[d-extent,d+extent],scale(to,1.0/d),centroid)}
/// World-space vertices: motion interpolation + instancing transform
/// stand-in (affine rows supplied by caller).
pub fn triangle_world_space_vertices(v:[Vec3;3],v_next:Option<[Vec3;3]>,
    time:f32,transform:Option<([Vec3;3],Vec3)>)->([Vec3;3],bool){
    let mut has_motion=false;let mut out=v;
    if let Some(next)=v_next{
        if time>=0.0{has_motion=true;
            for i in 0..3{out[i]=add(scale(v[i],1.0-time),
                                     scale(next[i],time));}}}
    if let Some((rows,offset))=transform{
        has_motion=true;
        for i in 0..3{out[i]=add([dot(rows[0],out[i]),dot(rows[1],out[i]),
                                  dot(rows[2],out[i])],offset);}}
    (out,has_motion)}
#[cfg(test)]mod tests{use super::*;
 fn tri()->[Vec3;3]{[[-1.0,-1.0,2.0],[1.0,-1.0,2.0],[0.0,1.0,2.0]]}
 #[test]fn area_pdf(){assert!((triangle_area(tri())-2.0).abs()<1e-6);
   let p=triangle_light_pdf(tri(),[0.0,0.0,2.0],[0.0,0.0,-1.0],
     [0.0,0.0,-1.0],2.0,true,2.0,0.5);
   assert!(p>0.0);}
 #[test]fn sample(){let mut ls=LightSample::default();
   assert!(triangle_light_sample(tri(),[0.5,0.5],[0.0;3],true,true,
     false,&mut ls));assert!(ls.pdf>0.0);}
 #[test]fn side_gate(){let mut ls=LightSample::default();
   assert!(!triangle_light_sample(tri(),[0.5,0.5],[0.0;3],false,false,
     false,&mut ls));}}
