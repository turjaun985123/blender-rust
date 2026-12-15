
//! Vector map range node: linear/stepped/smooth/smoother remap per component.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_vector_map_range.osl";
pub const ORIGINAL_LINES: u32 = 62;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_vector_map_range",inputs:&["range_type","use_clamp","VectorIn","From_Min","From_Max","To_Min","To_Max","Steps"],outputs:&["VectorOut"]};
pub fn component(range_type:&str,x:f32,from_min:f32,from_max:f32,to_min:f32,to_max:f32,steps:f32,use_clamp:bool)->f32{
 let mut f=safe_div(x-from_min,from_max-from_min);
 f=match range_type{"stepped"=>if steps>0.0{(f*(steps+1.0)).floor()/steps}else{0.0},
 "smoothstep"=>{let t=sat(f);(3.0-2.0*t)*t*t},
 "smootherstep"=>{let t=sat(f);t*t*t*(t*(t*6.0-15.0)+10.0)},_=>f};
 let out=to_min+f*(to_max-to_min);if use_clamp{clampf(out,to_min,to_max)}else{out}}
pub fn eval(range_type:&str,use_clamp:bool,v:Vec3,from_min:Vec3,from_max:Vec3,to_min:Vec3,to_max:Vec3,steps:Vec3)->Vec3{
 [component(range_type,v[0],from_min[0],from_max[0],to_min[0],to_max[0],steps[0],use_clamp),
  component(range_type,v[1],from_min[1],from_max[1],to_min[1],to_max[1],steps[1],use_clamp),
  component(range_type,v[2],from_min[2],from_max[2],to_min[2],to_max[2],steps[2],use_clamp)]}
#[cfg(test)] mod tests{use super::*;#[test]fn modes(){assert_eq!(component("linear",0.5,0.0,1.0,0.0,10.0,4.0,false),5.0);assert_eq!(component("smoothstep",0.5,0.0,1.0,0.0,1.0,4.0,false),0.5);assert_eq!(component("linear",2.0,0.0,1.0,10.0,0.0,4.0,true),0.0);}}
