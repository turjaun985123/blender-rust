//! Curve attributes, thickness, tangent/normal and bounds.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/curve.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/curve.h";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written-partial: shader-data/kernel-array fetches behind attribute evaluation";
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

#[derive(Clone,Copy,Debug,Default)]
pub struct Differential{pub dx:f32,pub dy:f32}
pub fn attribute_dfdx(value:f32,du:&Differential,deriv:f32)->f32{value+deriv*du.dx}
pub fn attribute_dfdy(value:f32,du:&Differential,deriv:f32)->f32{value+deriv*du.dy}
/// Linear interpolation between the two keys bracketing u.
pub fn curve_attribute(keys:&[f32],u:f32)->f32{
  if keys.is_empty(){return 0.0;}
  if keys.len()==1{return keys[0];}
  let x=clampf(u,0.0,1.0)*(keys.len()-1)as f32; let i=(x.floor()as usize).min(keys.len()-2);
  keys[i]+(keys[i+1]-keys[i])*(x-i as f32)}
pub fn curve_attribute_v3(keys:&[V3],u:f32)->V3{
  if keys.is_empty(){return [0.0;3];}
  if keys.len()==1{return keys[0];}
  let x=clampf(u,0.0,1.0)*(keys.len()-1)as f32; let i=(x.floor()as usize).min(keys.len()-2);
  v3_lerp(keys[i],keys[i+1],x-i as f32)}
pub fn curve_thickness(radius:f32)->f32{radius*2.0}
pub fn curve_random(hash:u32)->f32{((hash>>8)&0xFFFFFF)as f32/16777216.0}
pub fn motion_center_location(centers:&[V3])->V3{
  if centers.is_empty(){return [0.0;3];}
  let mut s=[0.0;3];for c in centers{s=v3_add(s,*c);}v3_scale(s,1.0/centers.len()as f32)}
/// Tangent-normal frame: pick the axis least aligned with the tangent.
pub fn tangent_normal(tangent:V3)->V3{
  let t=v3_norm(tangent);
  let axis=if t[0].abs()<t[1].abs()&&t[0].abs()<t[2].abs(){[1.0,0.0,0.0]}
    else if t[1].abs()<t[2].abs(){[0.0,1.0,0.0]}else{[0.0,0.0,1.0]};
  v3_norm(v3_cross(t,axis))}
pub fn curve_bounds(keys:&[V4])->(V3,V3){
  let mut lo=[f32::INFINITY;3]; let mut hi=[f32::NEG_INFINITY;3];
  for k in keys{for i in 0..3{lo[i]=lo[i].min(k[i]-k[3]);hi[i]=hi[i].max(k[i]+k[3]);}}
  (lo,hi)}
#[cfg(test)]mod tests{use super::*;
#[test]fn curve(){assert_eq!(curve_attribute(&[0.0,10.0],0.25),2.5);
assert_eq!(curve_thickness(0.3),0.6);
let n=tangent_normal([0.0,0.0,1.0]);assert!(v3_dot(n,[0.0,0.0,1.0]).abs()<1e-6);
let (lo,hi)=curve_bounds(&[[0.0,0.0,0.0,1.0],[2.0,0.0,0.0,0.5]]);
assert_eq!(lo,[-1.0,-1.0,-1.0]);assert_eq!(hi,[2.5,1.0,1.0]);}}
