
//! Tabulated Sobol sampler: shuffled LUT index plus jitter.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/sample/tabulated_sobol.h";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written-partial: sample_pattern_lut contents host-supplied; jitter hash approximated";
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

pub const NUM_TAB_SOBOL_DIMENSIONS: usize = 4; // LUT stride stand-in, host-defined
pub fn shuffled_sample_index(sample:u32,dimension:u32,seed:u32,sample_count:u32,num_patterns:u32)->u32{
 let pattern_i=hash_u32(dimension^seed)%num_patterns.max(1);
 let sample_mask=sample_count.saturating_sub(1);
 let shuffled=nested_uniform_scramble(sample,hash_u32(dimension^seed^0x51ed));
 let sample=(sample&!sample_mask)|(shuffled&sample_mask);
 (pattern_i.wrapping_mul(sample_count).wrapping_add(sample))&(sample_count.wrapping_mul(num_patterns).saturating_sub(1))}
fn jitter(dimension:u32,rng_hash:u32,xor:u32,scale:f32)->f32{hash_f32(hash_u32(dimension^(rng_hash^xor)))*scale}
/// lut: host sample_pattern_lut, stride NUM_TAB_SOBOL_DIMENSIONS.
pub fn sample_nd(lut:&[f32],sample:u32,rng_hash:u32,dimension:u32,seed:u32,sample_count:u32,num_patterns:u32,jitter_scale:f32,nd:usize)->Vec<f32>{
 let index=shuffled_sample_index(sample,dimension,seed,sample_count,num_patterns) as usize;
 let xors=[0u32,0xca0e_1151,0xbf60_4c5a,0x9963_4d1d];
 (0..nd).map(|i|{let base=lut.get(index*NUM_TAB_SOBOL_DIMENSIONS+i).copied().unwrap_or(0.0);
  (base+jitter(dimension,rng_hash,xors[i.min(3)],jitter_scale)).rem_euclid(1.0)}).collect()}
pub fn sample_1d(lut:&[f32],sample:u32,rng_hash:u32,dimension:u32,seed:u32,sc:u32,np:u32,js:f32)->f32{sample_nd(lut,sample,rng_hash,dimension,seed,sc,np,js,1)[0]}
pub fn sample_2d(lut:&[f32],sample:u32,rng_hash:u32,dimension:u32,seed:u32,sc:u32,np:u32,js:f32)->[f32;2]{let v=sample_nd(lut,sample,rng_hash,dimension,seed,sc,np,js,2);[v[0],v[1]]}
pub fn sample_3d(lut:&[f32],sample:u32,rng_hash:u32,dimension:u32,seed:u32,sc:u32,np:u32,js:f32)->Vec3{let v=sample_nd(lut,sample,rng_hash,dimension,seed,sc,np,js,3);[v[0],v[1],v[2]]}
pub fn sample_4d(lut:&[f32],sample:u32,rng_hash:u32,dimension:u32,seed:u32,sc:u32,np:u32,js:f32)->[f32;4]{let v=sample_nd(lut,sample,rng_hash,dimension,seed,sc,np,js,4);[v[0],v[1],v[2],v[3]]}
#[cfg(test)] mod tests{use super::*;#[test]fn lut_wrap(){let lut=vec![0.25;4096];let x=sample_1d(&lut,3,99,2,7,16,16,0.0);assert_eq!(x,0.25);assert!(shuffled_sample_index(3,2,7,16,16)<256);}}
