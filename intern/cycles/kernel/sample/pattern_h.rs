
//! Sampling pattern dispatch: Sobol-Burley, blue-noise, tabulated Sobol.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/sample/pattern.h";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written-partial: tabulated LUT and Sobol direction table stand-ins via injected samplers";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SamplingPattern{SobolBurley,BlueNoisePure,BlueNoiseFirst,TabulatedSobol}
#[derive(Clone,Copy,Debug)] pub struct IntegratorSampling{pub pattern:SamplingPattern,pub sobol_index_mask:u32,pub blue_noise_sequence_length:u32,pub seed:u32}
/// Returns (index, seed, mask) exactly as blue-noise indexing rules.
pub fn blue_noise_indexing(cfg:&IntegratorSampling,mut pixel_index:u32,sample:u32)->(u32,u32,u32){
 match cfg.pattern{
  SamplingPattern::SobolBurley=>(sample,pixel_index,cfg.sobol_index_mask),
  SamplingPattern::BlueNoisePure=>{pixel_index=pixel_index.wrapping_mul(cfg.blue_noise_sequence_length);(sample.wrapping_add(pixel_index),0,0xffff_ffff)}
  SamplingPattern::BlueNoiseFirst=>{if sample==0{(pixel_index,0x0cd0_519f,0xffff_ffff)}
   else{pixel_index=pixel_index.wrapping_mul(cfg.blue_noise_sequence_length);((sample-1).wrapping_add(pixel_index),0,0xffff_ffff)}}
  SamplingPattern::TabulatedSobol=>(0,0,0)}}
fn sobol1(index:u32,dimension:u32,seed:u32,mask:u32)->f32{
 let seed=seed^hash_u32(dimension);
 let idx=reversed_bit_owen(reverse_bits(index),seed^0xbff9_5bfe)&mask;
 to_float(reverse_bits(reversed_bit_owen(reverse_bits(idx),seed^0x635c_77bd)))}
/// tabulated: injected LUT sampler (sample, rng_pixel, dimension) -> value.
pub fn path_rng_1d(cfg:&IntegratorSampling,rng_pixel:u32,sample:u32,dimension:i32,tabulated:&dyn Fn(u32,u32,i32)->f32)->f32{
 if cfg.pattern==SamplingPattern::TabulatedSobol{return tabulated(sample,rng_pixel,dimension);}
 let (index,seed,mask)=blue_noise_indexing(cfg,rng_pixel,sample);
 sobol1(index,dimension as u32,seed,mask)}
pub fn path_rng_nd(cfg:&IntegratorSampling,rng_pixel:u32,sample:u32,dimension:i32,nd:usize,tabulated:&dyn Fn(u32,u32,i32)->f32)->Vec<f32>{
 (0..nd).map(|i|path_rng_1d(cfg,rng_pixel,sample,dimension+i as i32,tabulated)).collect()}
pub fn rng_pixel_init(x:u32,y:u32,stride:u32,seed:u32)->u32{hash_u32(seed^(y.wrapping_mul(stride).wrapping_add(x)))}
/// Class-A samples: power-of-two counts for Sobol patterns.
pub fn sample_is_class_a(pattern:SamplingPattern,sample:i32)->bool{
 if !matches!(pattern,SamplingPattern::TabulatedSobol|SamplingPattern::SobolBurley){return true;}
 sample>0&&(sample&(sample-1))==0}
#[cfg(test)] mod tests{use super::*;#[test]fn indexing(){
 let cfg=IntegratorSampling{pattern:SamplingPattern::BlueNoiseFirst,sobol_index_mask:0xffff_ffff,blue_noise_sequence_length:64,seed:0};
 assert_eq!(blue_noise_indexing(&cfg,5,0),(5,0x0cd0_519f,0xffff_ffff));
 assert_eq!(blue_noise_indexing(&cfg,5,1).0,320);
 assert!(sample_is_class_a(SamplingPattern::SobolBurley,8));assert!(!sample_is_class_a(SamplingPattern::SobolBurley,7));
 let x=path_rng_1d(&cfg,5,0,0,&|_,_,_|0.5);assert!((0.0..1.0).contains(&x));}}
