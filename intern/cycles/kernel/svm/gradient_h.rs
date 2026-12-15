
//! SVM gradient texture node: blend gradient types, saturated.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/gradient.h";
pub const ORIGINAL_LINES: u32 = 75;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Gradient{Linear,Quadratic,Easing,Diagonal,Radial,QuadraticSphere,Spherical}
pub fn gradient(p:Vec3,t:Gradient)->f32{let (x,y,z)=(p[0],p[1],p[2]);match t{
 Gradient::Linear=>x,Gradient::Quadratic=>{let r=x.max(0.0);r*r},
 Gradient::Easing=>{let r=clampf(x,0.0,1.0);let tt=r*r;3.0*tt-2.0*tt*r},
 Gradient::Diagonal=>(x+y)*0.5,Gradient::Radial=>y.atan2(x)/(2.0*std::f32::consts::PI)+0.5,
 Gradient::QuadraticSphere=>{let r=(0.999999-vlen([x,y,z])).max(0.0);r*r},
 Gradient::Spherical=>(0.999999-vlen([x,y,z])).max(0.0)}}
pub fn node(stack:&mut Stack,co:usize,t:Gradient,fac:Option<usize>,color:Option<usize>){
 let f=sat(gradient(load3(stack,co),t));store(stack,fac,f);store3(stack,color,[f;3]);}
#[cfg(test)] mod tests{use super::*;#[test]fn types(){assert_eq!(gradient([0.5,0.0,0.0],Gradient::Easing),0.5);assert_eq!(gradient([1.0,1.0,0.0],Gradient::Diagonal),1.0);}}
