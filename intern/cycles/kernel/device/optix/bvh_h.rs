//! OptiX BVH traversal: hit kinds, payload packing, ray-mask and hit-record logic over stand-ins.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/device/optix/bvh.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/optix/bvh.h";
pub const ORIGINAL_LINES: u32 = 649;
pub const STATUS: &str = "written-partial: OptiX intrinsics (optixTrace/payload registers/attribute access), any-hit/closest-hit program entry points";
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
pub enum CustomPrimitiveHitKind{Curve=0,Point=1,GSplat=2,Triangle=3}
pub const RAY_MASK_FALLBACK:u32=0xFF;
/// Visibility beyond the low byte forces the full 8-bit ray mask on.
pub fn ray_mask(visibility:u32,mask:u32)->u32{if mask==0&&(visibility&!0xFF)!=0{RAY_MASK_FALLBACK}else{mask}}
pub fn visible(object_visibility:u32,ray_visibility:u32)->bool{object_visibility&ray_visibility!=0}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Intersection{pub object:i32,pub prim:i32,pub t:f32,pub u:f32,pub v:f32,pub hit_kind:i32}
impl Intersection{pub fn none()->Self{Self{object:-1,prim:-1,t:f32::INFINITY,u:0.0,v:0.0,hit_kind:-1}}
pub fn is_hit(&self)->bool{self.object>=0}}
/// Payload words p0..p3 carry object/prim/t and packed barycentrics.
pub fn pack_payload(isect:&Intersection)->[u32;4]{[isect.object as u32,isect.prim as u32,isect.t.to_bits(),pack_bary(isect.u,isect.v)]}
pub fn unpack_payload(p:[u32;4])->Intersection{let (u,v)=unpack_bary(p[3]);
  Intersection{object:p[0] as i32,prim:p[1] as i32,t:f32::from_bits(p[2]),u,v,hit_kind:-1}}
pub fn pack_bary(u:f32,v:f32)->u32{let a=(clampf(u,0.0,1.0)*65535.0)as u32;let b=(clampf(v,0.0,1.0)*65535.0)as u32;(a<<16)|b}
pub fn unpack_bary(p:u32)->(f32,f32){(((p>>16)&0xFFFF)as f32/65535.0,(p&0xFFFF)as f32/65535.0)}
/// Pointer payload slots used by the original: 0, 2 and 6 (pairs of words).
pub fn payload_ptr_slot(index:u32)->Option<u32>{match index{0|2|6=>Some(index),_=>None}}
#[derive(Clone,Debug,Default)]
pub struct LocalHits{pub hits:Vec<Intersection>,pub max_hits:usize}
impl LocalHits{
  pub fn new(max_hits:usize)->Self{Self{hits:Vec::new(),max_hits}}
  /// Record index: append while room, else replace the farthest hit if closer.
  pub fn record_index(&self,t:f32)->Option<usize>{
    if self.max_hits==0{return None;}
    if self.hits.len()<self.max_hits{return Some(self.hits.len());}
    let (mut far,mut far_t)=(0usize,f32::NEG_INFINITY);
    for (i,h) in self.hits.iter().enumerate(){if h.t>far_t{far_t=h.t;far=i;}}
    if t<far_t{Some(far)}else{None}}
  pub fn record(&mut self,isect:Intersection)->bool{
    match self.record_index(isect.t){Some(i)=>{if i==self.hits.len(){self.hits.push(isect);}else{self.hits[i]=isect;}true}None=>false}}
  pub fn sort_by_t(&mut self){self.hits.sort_by(|a,b|a.t.partial_cmp(&b.t).unwrap_or(core::cmp::Ordering::Equal));}}
pub fn triangle_point(a:V3,b:V3,c:V3,u:f32,v:f32)->V3{
  v3_add(a,v3_add(v3_scale(v3_sub(b,a),u),v3_scale(v3_sub(c,a),v)))}
/// CPU mirror of the closest-hit accept test.
pub fn accept_hit(t:f32,tmin:f32,tmax:f32,object_vis:u32,ray_vis:u32)->bool{
  t>=tmin&&t<=tmax&&visible(object_vis,ray_vis)}
pub fn shadow_occluded(hits:&[Intersection],tmax:f32)->bool{hits.iter().any(|h|h.is_hit()&&h.t<tmax)}
pub const SHADER_DESCRIPTOR:&str="optix: closest-hit records object/prim/t/barycentrics; any-hit tests visibility and custom-primitive (curve/point/gsplat) intersection; miss leaves payload object=-1";
#[cfg(test)]mod tests{use super::*;
#[test]fn payload_roundtrip(){let i=Intersection{object:3,prim:7,t:2.5,u:0.25,v:0.5,hit_kind:3};
let j=unpack_payload(pack_payload(&i));assert_eq!((j.object,j.prim),(3,7));assert!((j.t-2.5).abs()<1e-6);assert!((j.u-0.25).abs()<1e-3);}
#[test]fn mask_and_local(){assert_eq!(ray_mask(0x100,0),0xFF);assert_eq!(ray_mask(0x1,0),0);
let mut l=LocalHits::new(2);assert!(l.record(Intersection{object:0,prim:0,t:5.0,..Default::default()}));
assert!(l.record(Intersection{object:0,prim:1,t:3.0,..Default::default()}));
assert!(l.record(Intersection{object:0,prim:2,t:4.0,..Default::default()}));
assert!(!l.record(Intersection{object:0,prim:3,t:9.0,..Default::default()}));l.sort_by_t();assert_eq!(l.hits[0].t,3.0);}}
