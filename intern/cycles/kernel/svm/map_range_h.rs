
//! SVM map range nodes: scalar and vector remapping modes.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/map_range.h";
pub const ORIGINAL_LINES: u32 = 119;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum RangeType{Linear,Stepped,SmoothStep,SmootherStep}
pub fn smootherstep(edge0:f32,edge1:f32,x:f32)->f32{let t=sat(safe_div(x-edge0,edge1-edge0));t*t*t*(t*(t*6.0-15.0)+10.0)}
pub fn map_range(t:RangeType,value:f32,from_min:f32,from_max:f32,to_min:f32,to_max:f32,steps:f32,use_clamp:bool)->f32{
 let mut factor=safe_div(value-from_min,from_max-from_min);
 factor=match t{RangeType::Stepped=>if steps>0.0{(factor*(steps+1.0)).floor()/steps}else{0.0},
  RangeType::SmoothStep=>{let x=sat(factor);(3.0-2.0*x)*x*x},
  RangeType::SmootherStep=>smootherstep(0.0,1.0,factor),RangeType::Linear=>factor};
 let result=to_min+factor*(to_max-to_min);
 if use_clamp{clampf(result,to_min,to_max)}else{result}}
pub fn map_range_vec(t:RangeType,v:Vec3,from_min:Vec3,from_max:Vec3,to_min:Vec3,to_max:Vec3,steps:Vec3,use_clamp:bool)->Vec3{
 [map_range(t,v[0],from_min[0],from_max[0],to_min[0],to_max[0],steps[0],use_clamp),
  map_range(t,v[1],from_min[1],from_max[1],to_min[1],to_max[1],steps[1],use_clamp),
  map_range(t,v[2],from_min[2],from_max[2],to_min[2],to_max[2],steps[2],use_clamp)]}
pub fn node(stack:&mut Stack,t:RangeType,value:usize,from_min:usize,from_max:usize,to_min:usize,to_max:usize,steps:usize,use_clamp:bool,result:Option<usize>){
 let r=map_range(t,load(stack,value),load(stack,from_min),load(stack,from_max),load(stack,to_min),load(stack,to_max),load(stack,steps),use_clamp);
 store(stack,result,r);}
#[cfg(test)] mod tests{use super::*;#[test]fn modes(){
 assert_eq!(map_range(RangeType::Linear,0.5,0.0,1.0,0.0,10.0,4.0,false),5.0);
 assert_eq!(smootherstep(0.0,1.0,0.5),0.5);
 assert_eq!(map_range(RangeType::Linear,2.0,0.0,1.0,0.0,1.0,4.0,true),1.0);}}
