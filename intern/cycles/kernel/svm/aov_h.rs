
//! SVM AOV nodes: write colour/value passes on primary transparent-background rays.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/aov.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: film pass writing host-side; buffer modelled as slice";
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

pub const PATH_RAY_TRANSPARENT_BACKGROUND: u32 = 1<<0; // flag stand-ins, names verified
pub const PATH_RAY_SINGLE_PASS_DONE: u32 = 1<<1;
pub fn aov_check(path_flag:u32,has_render_buffer:bool)->bool{
 let is_primary=(path_flag&PATH_RAY_TRANSPARENT_BACKGROUND)!=0&&(path_flag&PATH_RAY_SINGLE_PASS_DONE)==0;
 has_render_buffer&&is_primary}
pub fn node_color(stack:&Stack,color:usize,cache_miss:bool,buffer:&mut [f32],aov_offset:usize){
 if cache_miss{return;}let v=load3(stack,color);
 for i in 0..3{if aov_offset+i<buffer.len(){buffer[aov_offset+i]+=v[i];}}}
pub fn node_value(stack:&Stack,value:usize,cache_miss:bool,buffer:&mut [f32],aov_offset:usize){
 if cache_miss{return;}if aov_offset<buffer.len(){buffer[aov_offset]+=load(stack,value);}}
#[cfg(test)] mod tests{use super::*;#[test]fn check_and_write(){
 assert!(aov_check(PATH_RAY_TRANSPARENT_BACKGROUND,true));
 assert!(!aov_check(PATH_RAY_TRANSPARENT_BACKGROUND|PATH_RAY_SINGLE_PASS_DONE,true));
 let mut buf=[0.0;4];node_color(&vec![1.0,2.0,3.0],0,false,&mut buf,1);assert_eq!(buf,[0.0,1.0,2.0,3.0]);}}
