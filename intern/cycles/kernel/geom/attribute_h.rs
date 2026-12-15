//! Attribute lookup and typed fetch/interpolation over stand-in maps.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/attribute.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/attribute.h";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: kernel data-array fetch wiring for each element type";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum AttributeElement{None=0,Vertex=1,Face=2,Corner=3,Curve=4,CurveKey=5,Object=6,MotionVertex=7}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct AttributeDescriptor{pub element:AttributeElement,pub offset:i32,pub type_id:i32}
pub fn attribute_not_found()->AttributeDescriptor{
  AttributeDescriptor{element:AttributeElement::None,offset:-1,type_id:0}}
pub fn is_attribute_found(d:&AttributeDescriptor)->bool{d.element!=AttributeElement::None}
#[derive(Clone,Copy,Debug)]
pub struct AttributeMapEntry{pub id:u32,pub element:AttributeElement,pub offset:i32,pub type_id:i32}
pub fn find_attribute(map:&[AttributeMapEntry],id:u32)->AttributeDescriptor{
  for e in map{if e.id==id{return AttributeDescriptor{element:e.element,offset:e.offset,type_id:e.type_id};}}
  attribute_not_found()}
pub fn object_attribute_map_offset(object:i32,attributes_per_object:i32)->i32{object*attributes_per_object}
pub fn fetch_f32(data:&[f32],offset:i32)->f32{data.get(offset as usize).copied().unwrap_or(0.0)}
pub fn fetch_v2(data:&[f32],offset:i32)->V2{[fetch_f32(data,offset),fetch_f32(data,offset+1)]}
pub fn fetch_v3(data:&[f32],offset:i32)->V3{
  [fetch_f32(data,offset),fetch_f32(data,offset+1),fetch_f32(data,offset+2)]}
pub fn fetch_v4(data:&[f32],offset:i32)->V4{
  [fetch_f32(data,offset),fetch_f32(data,offset+1),fetch_f32(data,offset+2),fetch_f32(data,offset+3)]}
pub fn fetch_normal(data:&[f32],offset:i32)->V3{v3_norm(fetch_v3(data,offset))}
/// Barycentric interpolation of corner normals, renormalized.
pub fn interpolate_normals(n0:V3,n1:V3,n2:V3,u:f32,v:f32)->V3{
  let w=1.0-u-v;
  v3_norm(v3_add(v3_add(v3_scale(n0,w),v3_scale(n1,u)),v3_scale(n2,v)))}
pub fn interpolate_v3(a:V3,b:V3,c:V3,u:f32,v:f32)->V3{
  let w=1.0-u-v;v3_add(v3_add(v3_scale(a,w),v3_scale(b,u)),v3_scale(c,v))}
pub fn interpolate_f32(a:f32,b:f32,c:f32,u:f32,v:f32)->f32{a*(1.0-u-v)+b*u+c*v}
/// 3x4 transform stored as 12 floats in the attribute arrays.
pub fn fetch_transform(data:&[f32],offset:i32)->[f32;12]{
  let mut t=[0.0;12];for i in 0..12{t[i]=fetch_f32(data,offset+i as i32);}t}
pub fn fetch_quaternion(data:&[f32],offset:i32)->V4{fetch_v4(data,offset)}
#[cfg(test)]mod tests{use super::*;
#[test]fn attr(){let map=[AttributeMapEntry{id:7,element:AttributeElement::Corner,offset:3,type_id:1}];
let d=find_attribute(&map,7);assert!(is_attribute_found(&d));assert_eq!(d.offset,3);
assert!(!is_attribute_found(&find_attribute(&map,9)));
assert_eq!(interpolate_f32(0.0,1.0,0.0,0.5,0.0),0.5);
assert_eq!(fetch_v3(&[1.0,2.0,3.0],0),[1.0,2.0,3.0]);}}
