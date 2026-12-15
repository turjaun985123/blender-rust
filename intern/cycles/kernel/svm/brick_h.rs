
//! SVM brick texture node: rows, offset/squash, mortar mask and tint noise.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/brick.h";
pub const ORIGINAL_LINES: u32 = 113;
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

pub fn brick_noise(n_in:u32)->f32{let mut n=(n_in.wrapping_add(1013))&0x7fff_ffff;
 n=(n>>13)^n;let nn=(n.wrapping_mul(n.wrapping_mul(n).wrapping_mul(60493).wrapping_add(19990303)).wrapping_add(1376312589))&0x7fff_ffff;
 0.5*(nn as f32/1073741824.0)}
fn smoothstep(x:f32)->f32{let t=sat(x);t*t*(3.0-2.0*t)}
/// Returns (tint, mortar).
pub fn brick(p:Vec3,mortar_size:f32,mortar_smooth:f32,bias:f32,mut brick_width:f32,row_height:f32,
 offset_amount:f32,offset_frequency:i32,squash_amount:f32,squash_frequency:i32)->[f32;2]{
 let rownum=(p[1]/row_height).floor() as i32;let mut offset=0.0;
 if offset_frequency!=0&&squash_frequency!=0{
  if rownum%squash_frequency==0{brick_width*=squash_amount;}
  if rownum%offset_frequency==0{offset=brick_width*offset_amount;}}
 let bricknum=((p[0]+offset)/brick_width).floor() as i32;
 let x=(p[0]+offset)-brick_width*bricknum as f32;let y=p[1]-row_height*rownum as f32;
 let tint=sat(brick_noise(((rownum<<16)+(bricknum&0xffff)) as u32)+bias);
 let mut min_dist=x.min(y).min(brick_width-x).min(row_height-y);
 let mortar=if min_dist>=mortar_size{0.0}else if mortar_smooth==0.0{1.0}
  else{min_dist=1.0-min_dist/mortar_size;smoothstep(min_dist/mortar_smooth)};
 [tint,mortar]}
pub fn node(stack:&mut Stack,co:usize,color1:usize,color2:usize,mortar_c:usize,scale:usize,
 mortar_size:usize,mortar_smooth:usize,bias:usize,brick_width:usize,row_height:usize,
 offset_amount:f32,offset_frequency:i32,squash_amount:f32,squash_frequency:i32,
 color_out:Option<usize>,fac_out:Option<usize>){
 let p=vscale(load3(stack,co),load(stack,scale));
 let f=brick(p,load(stack,mortar_size),load(stack,mortar_smooth),load(stack,bias),
  load(stack,brick_width),load(stack,row_height),offset_amount,offset_frequency,squash_amount,squash_frequency);
 let c1=load3(stack,color1);let c2=load3(stack,color2);let m=load3(stack,mortar_c);
 let base=[mixf(c1[0],c2[0],f[0]),mixf(c1[1],c2[1],f[0]),mixf(c1[2],c2[2],f[0])];
 store3(stack,color_out,[mixf(base[0],m[0],f[1]),mixf(base[1],m[1],f[1]),mixf(base[2],m[2],f[1])]);
 store(stack,fac_out,f[1]);}
#[cfg(test)] mod tests{use super::*;#[test]fn mortar_edge(){
 let f=brick([0.0,0.25,0.0],0.02,0.0,0.0,0.5,0.25,0.0,1,1.0,1);assert_eq!(f[1],1.0);
 let g=brick([0.25,0.125,0.0],0.02,0.0,0.0,0.5,0.25,0.0,1,1.0,1);assert_eq!(g[1],0.0);}}
