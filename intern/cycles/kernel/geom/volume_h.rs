//! Volume normalized position and attribute value unpacking.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/volume.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/volume.h";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written";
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

pub fn normalized_position(p:V3,bounds_min:V3,bounds_max:V3)->V3{
  let mut r=[0.0;3];
  for i in 0..3{let span=bounds_max[i]-bounds_min[i];
    r[i]=if span!=0.0{clampf((p[i]-bounds_min[i])/span,0.0,1.0)}else{0.0};}
  r}
pub fn attribute_value_f32(value:V4)->f32{value[0]}
pub fn attribute_value_v2(value:V4)->V2{[value[0],value[1]]}
pub fn attribute_value_v3(value:V4)->V3{[value[0],value[1],value[2]]}
pub fn attribute_value_v4(value:V4)->V4{value}
pub fn attribute_value_quaternion(value:V4)->V4{value}
pub fn attribute_alpha(value:V4)->f32{value[3]}
/// Trilinear sample of a scalar grid (stand-in for the volume texture).
pub fn sample_grid(grid:&[f32],dims:[usize;3],uvw:V3)->f32{
  if grid.is_empty()||dims.contains(&0){return 0.0;}
  let coord=|i:usize|->(usize,usize,f32){
    let x=clampf(uvw[i],0.0,1.0)*(dims[i]-1)as f32;
    let lo=x.floor()as usize;let hi=(lo+1).min(dims[i]-1);(lo,hi,x-lo as f32)};
  let (x0,x1,fx)=coord(0);let (y0,y1,fy)=coord(1);let (z0,z1,fz)=coord(2);
  let at=|x:usize,y:usize,z:usize|grid[(z*dims[1]+y)*dims[0]+x];
  let lerp=|a:f32,b:f32,t:f32|a+(b-a)*t;
  lerp(lerp(lerp(at(x0,y0,z0),at(x1,y0,z0),fx),lerp(at(x0,y1,z0),at(x1,y1,z0),fx),fy),
       lerp(lerp(at(x0,y0,z1),at(x1,y0,z1),fx),lerp(at(x0,y1,z1),at(x1,y1,z1),fx),fy),fz)}
#[cfg(test)]mod tests{use super::*;
#[test]fn vol(){assert_eq!(normalized_position([5.0,0.0,10.0],[0.0;3],[10.0;3]),[0.5,0.0,1.0]);
assert_eq!(attribute_alpha([1.0,2.0,3.0,0.25]),0.25);
let grid=vec![0.0,1.0,0.0,1.0,0.0,1.0,0.0,1.0];
assert!((sample_grid(&grid,[2,2,2],[0.5,0.5,0.5])-0.5).abs()<1e-6);}}
