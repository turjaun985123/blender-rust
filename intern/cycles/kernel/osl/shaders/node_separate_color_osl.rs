
//! Separate colour node: split RGB, HSV or HSL channels.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_separate_color.osl";
pub const ORIGINAL_LINES: u32 = 27;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_separate_color",inputs:&["color_type","Color"],outputs:&["Red","Green","Blue"]};
pub fn rgb_to_hsv(c:Color)->Color{let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let d=mx-mn;let h=if d==0.0{0.0}else if mx==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)}else if mx==c[1]{(c[2]-c[0])/d+2.0}else{(c[0]-c[1])/d+4.0};[h/6.0,if mx==0.0{0.0}else{d/mx},mx]}
pub fn rgb_to_hsl(c:Color)->Color{let hsv=rgb_to_hsv(c);let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let l=(mx+mn)*0.5;let d=mx-mn;let s=if d==0.0{0.0}else{d/(1.0-(2.0*l-1.0).abs()).max(1e-6)};[hsv[0],sat(s),l]}
/// Unknown space yields zeroes (host warns); known spaces split channels.
pub fn eval(space:&str,color:Color)->Option<(f32,f32,f32)>{let c=match space{"rgb"=>color,"hsv"=>rgb_to_hsv(color),"hsl"=>rgb_to_hsl(color),_=>return None};Some((c[0],c[1],c[2]))}
#[cfg(test)] mod tests{use super::*;#[test]fn spaces(){assert_eq!(eval("rgb",[0.1,0.2,0.3]),Some((0.1,0.2,0.3)));let hsv=eval("hsv",[1.0,0.0,0.0]).unwrap();assert!(hsv.0.abs()<1e-6&&hsv.1==1.0&&hsv.2==1.0);assert_eq!(eval("xyz",[0.0;3]),None);}}
