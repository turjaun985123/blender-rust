
//! SVM convert node: float/int/vector/colour conversions.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/convert.h";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: linear_rgb_to_gray host weights approximated by Rec.709 luma";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Convert{FloatInt,FloatVector,ColorFloat,ColorInt,VectorFloat,VectorInt,IntFloat,IntVector}
pub fn linear_rgb_to_gray(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}
pub fn average(v:Vec3)->f32{(v[0]+v[1]+v[2])/3.0}
#[derive(Clone,Copy,Debug,PartialEq)] pub enum Value{Float(f32),Int(i32),Vector(Vec3)}
pub fn convert(t:Convert,f:f32,v:Vec3,i:i32)->Value{match t{
 Convert::FloatInt=>Value::Int(f as i32),Convert::FloatVector=>Value::Vector([f;3]),
 Convert::ColorFloat=>Value::Float(linear_rgb_to_gray(v)),Convert::ColorInt=>Value::Int(linear_rgb_to_gray(v) as i32),
 Convert::VectorFloat=>Value::Float(average(v)),Convert::VectorInt=>Value::Int(average(v) as i32),
 Convert::IntFloat=>Value::Float(i as f32),Convert::IntVector=>Value::Vector([i as f32;3])}}
pub fn node(stack:&mut Stack,t:Convert,from:usize,to:Option<usize>){
 match convert(t,load(stack,from),load3(stack,from),load(stack,from) as i32){
  Value::Float(x)=>store(stack,to,x),Value::Int(x)=>store(stack,to,x as f32),Value::Vector(x)=>store3(stack,to,x)}}
#[cfg(test)] mod tests{use super::*;#[test]fn conv(){assert_eq!(convert(Convert::VectorFloat,0.0,[1.0,2.0,3.0],0),Value::Float(2.0));assert_eq!(convert(Convert::FloatInt,2.9,[0.0;3],0),Value::Int(2));}}
