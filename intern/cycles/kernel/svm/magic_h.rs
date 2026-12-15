
//! SVM magic texture node: iterated trigonometric distortion depth 0-10.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/magic.h";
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

pub fn magic(p:Vec3,scale:f32,n:i32,mut distortion:f32)->Color{
 let tau=2.0*std::f32::consts::PI;
 let px=(p[0]*scale)%tau;let py=(p[1]*scale)%tau;let pz=(p[2]*scale)%tau;
 let mut x=((px+py+pz)*5.0).sin();let mut y=((-px+py-pz)*5.0).cos();let mut z=-((-px-py+pz)*5.0).cos();
 if n>0{x*=distortion;y*=distortion;z*=distortion;y=-(x-y+z).cos();y*=distortion;
  if n>1{x=(x-y-z).cos();x*=distortion;
   if n>2{z=(-x-y-z).sin();z*=distortion;
    if n>3{x=-(-x+y-z).cos();x*=distortion;
     if n>4{y=-(-x+y+z).sin();y*=distortion;
      if n>5{y=-(-x+y+z).cos();y*=distortion;
       if n>6{x=(x+y+z).cos();x*=distortion;
        if n>7{z=(x+y-z).sin();z*=distortion;
         if n>8{x=-(-x-y+z).cos();x*=distortion;
          if n>9{y=- (x-y+z).sin();y*=distortion;}}}}}}}}}}
 if distortion!=0.0{distortion*=2.0;x/=distortion;y/=distortion;z/=distortion;}
 [0.5-x,0.5-y,0.5-z]}
pub fn node(stack:&mut Stack,co:usize,scale:usize,depth:i32,distortion:usize,color_out:Option<usize>,fac_out:Option<usize>){
 let c=magic(load3(stack,co),load(stack,scale),depth,load(stack,distortion));
 store3(stack,color_out,c);store(stack,fac_out,(c[0]+c[1]+c[2])/3.0);}
#[cfg(test)] mod tests{use super::*;#[test]fn depths_finite(){for n in 0..=10{let c=magic([0.3,0.7,0.1],5.0,n,1.0);assert!(c.iter().all(|x|x.is_finite()));}}}
