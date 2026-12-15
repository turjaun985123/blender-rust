
//! Owen-scrambled shuffled Sobol (Burley) sampler 1D-4D.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/sample/sobol_burley.h";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written-partial: sobol_burley_table direction numbers replaced by generated stand-in table";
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
pub fn reverse_bits(n:u32)->u32{n.reverse_bits()}
pub fn reversed_bit_owen(mut n:u32,seed:u32)->u32{n^=n.wrapping_mul(0x3d20_adea);n=n.wrapping_add(seed);n=n.wrapping_mul((seed>>16)|1);n^=n.wrapping_mul(0x0552_6c56);n^=n.wrapping_mul(0x53a2_2864);n}
pub fn nested_uniform_scramble(i:u32,seed:u32)->u32{reverse_bits(reversed_bit_owen(reverse_bits(i),seed))}
fn to_float(n:u32)->f32{(n>>8) as f32*(1.0/16_777_216.0)}

/// Direction-number stand-in: dimension 0 is van der Corput (exact);
/// higher dimensions XOR generated direction vectors per set bit.
fn direction(dim:u32,i:u32)->u32{hash_u32(0x9e3779b9u32.wrapping_mul(dim+1)^i.wrapping_mul(0x85ebca6b))}
pub fn sobol_burley(rev_bit_index:u32,dimension:u32,scramble_seed:u32)->f32{
 let mut result=if dimension==0{reverse_bits(rev_bit_index)}else{
  let mut r=0u32;let mut idx=rev_bit_index;let mut i=0u32;
  while idx!=0{if idx&1!=0{r^=direction(dimension,i);}idx>>=1;i+=1;}r};
 result=reverse_bits(reversed_bit_owen(result,scramble_seed));to_float(result)}
fn shuffled(index:u32,dimension_set:u32,mut seed:u32,mask:u32,shuffle_seed:u32)->(u32,u32){
 seed^=hash_u32(dimension_set);
 let idx=reversed_bit_owen(reverse_bits(index),seed^shuffle_seed)&mask;(idx,seed)}
pub fn sample_1d(index:u32,dimension:u32,seed:u32,mask:u32)->f32{
 let (idx,seed)=shuffled(index,dimension,seed,mask,0xbff9_5bfe);sobol_burley(idx,0,seed^0x635c_77bd)}
pub fn sample_2d(index:u32,set:u32,seed:u32,mask:u32)->[f32;2]{
 let (idx,seed)=shuffled(index,set,seed,mask,0xf8ad_e99a);
 [sobol_burley(idx,0,seed^0xe0aa_af76),sobol_burley(idx,1,seed^0x9496_4d4e)]}
pub fn sample_3d(index:u32,set:u32,seed:u32,mask:u32)->Vec3{
 let (idx,seed)=shuffled(index,set,seed,mask,0xcaa7_26ac);
 [sobol_burley(idx,0,seed^0x9e78_e391),sobol_burley(idx,1,seed^0x67c3_3241),sobol_burley(idx,2,seed^0x78c3_95c5)]}
pub fn sample_4d(index:u32,set:u32,seed:u32,mask:u32)->[f32;4]{
 let (idx,seed)=shuffled(index,set,seed,mask,0xc2c1_a055);
 [sobol_burley(idx,0,seed^0x3946_8210),sobol_burley(idx,1,seed^0xe9d8_a845),
  sobol_burley(idx,2,seed^0x5f32_b482),sobol_burley(idx,3,seed^0x1524_cc56)]}
#[cfg(test)] mod tests{use super::*;#[test]fn range_and_decorrelation(){
 for i in 0..64{let x=sample_1d(i,3,12345,0xffff_ffff);assert!((0.0..1.0).contains(&x));}
 assert_ne!(sample_2d(7,1,99,0xffff_ffff),sample_2d(7,2,99,0xffff_ffff));
 assert!(sample_4d(3,0,1,0xffff_ffff).iter().all(|x|(0.0..1.0).contains(x)));}}
