
//! SVM mix nodes: colour blend, float/vector endvalue-preserving mix.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/mix.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: blend modes in color_util_h; basic blend injected";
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

pub fn endvalue_preserving_mix(a:f32,b:f32,t:f32)->f32{if t==0.0{a}else if t==1.0{b}else{mixf(a,b,t)}}
pub fn mix_float(a:f32,b:f32,mut t:f32,use_clamp:bool)->f32{if use_clamp{t=sat(t);}endvalue_preserving_mix(a,b,t)}
pub fn mix_vector(a:Vec3,b:Vec3,mut t:f32,use_clamp:bool)->Vec3{if use_clamp{t=sat(t);}
 [endvalue_preserving_mix(a[0],b[0],t),endvalue_preserving_mix(a[1],b[1],t),endvalue_preserving_mix(a[2],b[2],t)]}
pub fn mix_vector_non_uniform(a:Vec3,b:Vec3,mut t:Vec3,use_clamp:bool)->Vec3{
 if use_clamp{t=[sat(t[0]),sat(t[1]),sat(t[2])];}
 [endvalue_preserving_mix(a[0],b[0],t[0]),endvalue_preserving_mix(a[1],b[1],t[1]),endvalue_preserving_mix(a[2],b[2],t[2])]}
pub fn mix_color(a:Color,b:Color,mut t:f32,use_clamp:bool,use_clamp_result:bool,
 blend:&dyn Fn(Color,Color)->Color)->Color{
 if use_clamp{t=sat(t);}let blended=blend(a,b);
 let mut r=[mixf(a[0],blended[0],t),mixf(a[1],blended[1],t),mixf(a[2],blended[2],t)];
 if use_clamp_result{r=[sat(r[0]),sat(r[1]),sat(r[2])];}r}
pub fn node_mix_float(stack:&mut Stack,a:usize,b:usize,fac:usize,use_clamp:bool,out:Option<usize>){
 let r=mix_float(load(stack,a),load(stack,b),load(stack,fac),use_clamp);store(stack,out,r);}
pub fn node_mix_vector(stack:&mut Stack,a:usize,b:usize,fac:usize,use_clamp:bool,out:Option<usize>){
 let r=mix_vector(load3(stack,a),load3(stack,b),load(stack,fac),use_clamp);store3(stack,out,r);}
#[cfg(test)] mod tests{use super::*;#[test]fn mix(){
 assert_eq!(mix_float(2.0,4.0,0.25,false),2.5);
 assert_eq!(mix_vector_non_uniform([0.0;3],[1.0;3],[0.0,0.5,1.0],false),[0.0,0.5,1.0]);}}
