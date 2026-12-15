
//! SVM mapping utility: point/texture/vector/normal mapping types.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/mapping_util.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";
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

pub fn euler_rotate(v:Vec3,r:Vec3)->Vec3{
 let rot=|v:Vec3,axis:usize,a:f32|{let (s,c)=(a.sin(),a.cos());match axis{
  0=>[v[0],c*v[1]-s*v[2],s*v[1]+c*v[2]],1=>[c*v[0]+s*v[2],v[1],-s*v[0]+c*v[2]],
  _=>[c*v[0]-s*v[1],s*v[0]+c*v[1],v[2]]}};
 rot(rot(rot(v,0,r[0]),1,r[1]),2,r[2])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MappingType{Point,Texture,Vector,Normal}
fn div_scale(v:Vec3,s:Vec3)->Vec3{[safe_div(v[0],s[0]),safe_div(v[1],s[1]),safe_div(v[2],s[2])]}
pub fn svm_mapping(t:MappingType,vector:Vec3,location:Vec3,rotation:Vec3,scale:Vec3)->Vec3{match t{
 MappingType::Point=>vadd(euler_rotate(vmul(vector,scale),rotation),location),
 MappingType::Texture=>div_scale(euler_rotate(vsub(vector,location),vscale(rotation,-1.0)),scale),
 MappingType::Vector=>euler_rotate(vmul(vector,scale),rotation),
 MappingType::Normal=>vnorm(euler_rotate(div_scale(vector,scale),rotation))}}
#[cfg(test)] mod tests{use super::*;#[test]fn inverse_texture(){
 let p=svm_mapping(MappingType::Point,[1.0,0.0,0.0],[0.0;3],[0.0,0.0,std::f32::consts::FRAC_PI_2],[1.0;3]);
 assert!(p[0].abs()<1e-6&&(p[1]-1.0).abs()<1e-6);
 let back=svm_mapping(MappingType::Texture,p,[0.0;3],[0.0,0.0,std::f32::consts::FRAC_PI_2],[1.0;3]);
 assert!((back[0]-1.0).abs()<1e-5);}}
