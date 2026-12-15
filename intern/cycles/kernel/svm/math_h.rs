
//! SVM math and vector-math node wrappers over math_util cores.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/math.h";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: svm_math/svm_vector_math cores in math_util_h, injected here";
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

pub fn node_math(stack:&mut Stack,math_type:i32,v1:usize,v2:usize,v3:usize,result:Option<usize>,
 core:&dyn Fn(i32,f32,f32,f32)->f32){
 let r=core(math_type,load(stack,v1),load(stack,v2),load(stack,v3));store(stack,result,r);}
pub fn node_vector_math(stack:&mut Stack,math_type:i32,a:usize,b:usize,c:usize,param1:usize,
 value_out:Option<usize>,vector_out:Option<usize>,core:&dyn Fn(i32,Vec3,Vec3,Vec3,f32)->(f32,Vec3)){
 let (value,vector)=core(math_type,load3(stack,a),load3(stack,b),load3(stack,c),load(stack,param1));
 store(stack,value_out,value);store3(stack,vector_out,vector);}
#[cfg(test)] mod tests{use super::*;#[test]fn wrappers(){
 let mut s=vec![1.0,2.0,3.0,0.0];node_math(&mut s,0,0,1,2,Some(3),&|_,a,b,c|a+b+c);assert_eq!(s[3],6.0);}}
