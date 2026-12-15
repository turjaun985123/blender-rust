
//! SVM mapping, texture mapping and min-max nodes.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/mapping.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: svm_mapping core in mapping_util_h; transform supplied as matrix";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
pub type Stack=Vec<f32>;
pub fn load(s:&Stack,o:usize)->f32{s.get(o).copied().unwrap_or(0.0)}
pub fn load3(s:&Stack,o:usize)->Vec3{[load(s,o),load(s,o+1),load(s,o+2)]}
pub fn store(s:&mut Stack,o:Option<usize>,v:f32){if let Some(o)=o{if o>=s.len(){s.resize(o+1,0.0);}s[o]=v;}}
pub fn store3(s:&mut Stack,o:Option<usize>,v:Vec3){if let Some(o)=o{store(s,Some(o),v[0]);store(s,Some(o+1),v[1]);store(s,Some(o+2),v[2]);}}

pub type Mat4=[[f32;4];4];
pub fn euler_rotate(v:Vec3,r:Vec3)->Vec3{
 let rot=|v:Vec3,axis:usize,a:f32|{let (s,c)=(a.sin(),a.cos());match axis{
  0=>[v[0],c*v[1]-s*v[2],s*v[1]+c*v[2]],1=>[c*v[0]+s*v[2],v[1],-s*v[0]+c*v[2]],
  _=>[c*v[0]-s*v[1],s*v[0]+c*v[1],v[2]]}};
 rot(rot(rot(v,0,r[0]),1,r[1]),2,r[2])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MappingType{Point,Texture,Vector,Normal}
pub fn mapping(t:MappingType,vector:Vec3,location:Vec3,rotation:Vec3,scale:Vec3)->Vec3{match t{
 MappingType::Point=>vadd(euler_rotate(vmul(vector,scale),rotation),location),
 MappingType::Texture=>{let d=euler_rotate(vsub(vector,location),vscale(rotation,-1.0));
  [safe_div(d[0],scale[0]),safe_div(d[1],scale[1]),safe_div(d[2],scale[2])]},
 MappingType::Vector=>euler_rotate(vmul(vector,scale),rotation),
 MappingType::Normal=>vnorm(euler_rotate([safe_div(vector[0],scale[0]),safe_div(vector[1],scale[1]),safe_div(vector[2],scale[2])],rotation))}}
pub fn texture_mapping(m:&Mat4,v:Vec3)->Vec3{
 [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2]+m[0][3],
  m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2]+m[1][3],
  m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]+m[2][3]]}
pub fn min_max(v:Vec3,mn:Vec3,mx:Vec3)->Vec3{
 [v[0].max(mn[0]).min(mx[0]),v[1].max(mn[1]).min(mx[1]),v[2].max(mn[2]).min(mx[2])]}
pub fn node(stack:&mut Stack,t:MappingType,vector:usize,location:usize,rotation:usize,scale:usize,result:Option<usize>){
 let r=mapping(t,load3(stack,vector),load3(stack,location),load3(stack,rotation),load3(stack,scale));
 store3(stack,result,r);}
#[cfg(test)] mod tests{use super::*;#[test]fn point_map(){
 assert_eq!(mapping(MappingType::Point,[1.0,2.0,3.0],[10.0,0.0,0.0],[0.0;3],[2.0;3]),[12.0,4.0,6.0]);
 assert_eq!(min_max([5.0,-1.0,0.5],[0.0;3],[1.0;3]),[1.0,0.0,0.5]);}}
