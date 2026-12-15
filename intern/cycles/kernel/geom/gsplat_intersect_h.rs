//! Gaussian splat ray intersection: ellipsoid test and alpha falloff.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/gsplat_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/gsplat_intersect.h";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written-partial: kernel array fetches and BVH primitive dispatch";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

#[derive(Clone,Copy,Debug)]
pub struct GSplatIsectParams{pub center:V3,pub scale:V3,pub rotation:V4,pub opacity:f32}
pub fn quat_rotate(q:V4,v:V3)->V3{
  let u=[q[0],q[1],q[2]];let s=q[3];
  v3_add(v3_add(v3_scale(u,2.0*v3_dot(u,v)),v3_scale(v,s*s-v3_dot(u,u))),v3_scale(v3_cross(u,v),2.0*s))}
pub fn quat_conjugate(q:V4)->V4{[-q[0],-q[1],-q[2],q[3]]}
/// Transform ray into splat-local space (unit sphere), intersect there.
pub fn gsplat_intersect_test(p:&GSplatIsectParams,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32)>{
  let inv=quat_conjugate(p.rotation);
  let lp=quat_rotate(inv,v3_sub(ray_p,p.center));
  let ld=quat_rotate(inv,ray_d);
  let o=[lp[0]/p.scale[0].max(1e-8),lp[1]/p.scale[1].max(1e-8),lp[2]/p.scale[2].max(1e-8)];
  let d=[ld[0]/p.scale[0].max(1e-8),ld[1]/p.scale[1].max(1e-8),ld[2]/p.scale[2].max(1e-8)];
  let a=v3_dot(d,d);if a==0.0{return None;}
  let b=2.0*v3_dot(o,d);let c=v3_dot(o,o)-1.0;
  let disc=b*b-4.0*a*c;if disc<0.0{return None;}
  let sq=disc.sqrt();let t0=(-b-sq)/(2.0*a);let t1=(-b+sq)/(2.0*a);
  // Closest approach parameter for the Gaussian falloff.
  let t_close=(-b/(2.0*a)).clamp(t0,t1);
  let closest=v3_add(o,v3_scale(d,t_close));
  let alpha=p.opacity*(-0.5*v3_dot(closest,closest)).exp();
  let t=if t0>=tmin{t0}else{t1};
  if t<tmin||t>tmax{None}else{Some((t,alpha.clamp(0.0,1.0)))}}
pub fn point_or_gsplat(is_gsplat:bool,p:&GSplatIsectParams,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32)>{
  if is_gsplat{gsplat_intersect_test(p,ray_p,ray_d,tmin,tmax)}
  else{ // sphere of radius = mean scale
    let r=average3(p.scale);
    let sphere=GSplatIsectParams{scale:[r,r,r],rotation:[0.0,0.0,0.0,1.0],..*p};
    gsplat_intersect_test(&sphere,ray_p,ray_d,tmin,tmax)}}
#[cfg(test)]mod tests{use super::*;
#[test]fn hit(){let p=GSplatIsectParams{center:[0.0;3],scale:[1.0,1.0,1.0],rotation:[0.0,0.0,0.0,1.0],opacity:1.0};
let h=gsplat_intersect_test(&p,[0.0,0.0,3.0],[0.0,0.0,-1.0],0.0,10.0).unwrap();
assert!((h.0-2.0).abs()<1e-5);assert!(h.1>0.9);
assert!(gsplat_intersect_test(&p,[5.0,0.0,3.0],[0.0,0.0,-1.0],0.0,10.0).is_none());}}
