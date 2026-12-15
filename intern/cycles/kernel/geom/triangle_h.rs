//! Triangle normals, vertices, derivatives and attribute interpolation.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/triangle.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/triangle.h";
pub const ORIGINAL_LINES: u32 = 340;
pub const STATUS: &str = "written-partial: kernel array fetches for verts/normals/attributes";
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

pub fn face_normal(v:[V3;3])->V3{v3_norm(v3_cross(v3_sub(v[1],v[0]),v3_sub(v[2],v[0])))}
pub fn smooth_normal(normals:[V3;3],u:f32,v:f32)->V3{
  let w=1.0-u-v;
  v3_norm(v3_add(v3_add(v3_scale(normals[0],w),v3_scale(normals[1],u)),v3_scale(normals[2],v)))}
pub fn smooth_normal_unnormalized(normals:[V3;3],u:f32,v:f32)->V3{
  let w=1.0-u-v;
  v3_add(v3_add(v3_scale(normals[0],w),v3_scale(normals[1],u)),v3_scale(normals[2],v))}
pub fn point_from_uv(v:[V3;3],u:f32,w:f32)->V3{
  v3_add(v3_add(v3_scale(v[0],1.0-u-w),v3_scale(v[1],u)),v3_scale(v[2],w))}
pub fn dpdudv(v:[V3;3])->(V3,V3){(v3_sub(v[1],v[0]),v3_sub(v[2],v[0]))}
pub fn attribute(values:[f32;3],u:f32,v:f32)->f32{values[0]*(1.0-u-v)+values[1]*u+values[2]*v}
pub fn attribute_v3(values:[V3;3],u:f32,v:f32)->V3{
  let w=1.0-u-v;
  v3_add(v3_add(v3_scale(values[0],w),v3_scale(values[1],u)),v3_scale(values[2],v))}
pub fn attribute_dfdx(values:[f32;3],dudx:f32,dvdx:f32)->f32{
  (values[1]-values[0])*dudx+(values[2]-values[0])*dvdx}
pub fn attribute_dfdy(values:[f32;3],dudy:f32,dvdy:f32)->f32{
  (values[1]-values[0])*dudy+(values[2]-values[0])*dvdy}
pub fn area(v:[V3;3])->f32{0.5*v3_len(v3_cross(v3_sub(v[1],v[0]),v3_sub(v[2],v[0])))}
pub fn vertices_and_normals(v:[V3;3],n:[V3;3])->([V3;3],[V3;3]){(v,n)}
#[cfg(test)]mod tests{use super::*;
#[test]fn tri(){let v=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
assert_eq!(face_normal(v),[0.0,0.0,1.0]);assert_eq!(area(v),0.5);
assert_eq!(point_from_uv(v,0.25,0.25),[0.25,0.25,0.0]);
assert_eq!(attribute_dfdx([0.0,2.0,0.0],0.5,0.0),1.0);}}
