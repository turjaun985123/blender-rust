
//! Sampling bit utilities: Owen scrambling, Morton coding.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/sample/util.h";
pub const ORIGINAL_LINES: u32 = 79;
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
pub fn reverse_bits(n:u32)->u32{n.reverse_bits()}
pub fn reversed_bit_owen(mut n:u32,seed:u32)->u32{n^=n.wrapping_mul(0x3d20_adea);n=n.wrapping_add(seed);n=n.wrapping_mul((seed>>16)|1);n^=n.wrapping_mul(0x0552_6c56);n^=n.wrapping_mul(0x53a2_2864);n}
pub fn reversed_bit_owen_base4(mut n:u32,seed:u32)->u32{n^=n.wrapping_mul(0x3d20_adea);n^=(n>>1)&(n<<1)&0x5555_5555;n=n.wrapping_add(seed);n=n.wrapping_mul((seed>>16)|1);n^=(n>>1)&(n<<1)&0x5555_5555;n^=n.wrapping_mul(0x0552_6c56);n^=n.wrapping_mul(0x53a2_2864);n}
pub fn nested_uniform_scramble(i:u32,seed:u32)->u32{reverse_bits(reversed_bit_owen(reverse_bits(i),seed))}
pub fn nested_uniform_scramble_base4(i:u32,seed:u32)->u32{reverse_bits(reversed_bit_owen_base4(reverse_bits(i),seed))}
pub fn expand_bits(mut x:u32)->u32{x&=0x0000_ffff;x=(x^(x<<8))&0x00ff_00ff;x=(x^(x<<4))&0x0f0f_0f0f;x=(x^(x<<2))&0x3333_3333;x=(x^(x<<1))&0x5555_5555;x}
pub fn morton2d(x:u32,y:u32)->u32{(expand_bits(x)<<1)|expand_bits(y)}
#[cfg(test)] mod tests{use super::*;#[test]fn morton_and_scramble(){assert_eq!(morton2d(0,0),0);assert_eq!(morton2d(1,0),2);assert_eq!(morton2d(0,1),1);assert_ne!(nested_uniform_scramble(1,42),nested_uniform_scramble(2,42));}}
