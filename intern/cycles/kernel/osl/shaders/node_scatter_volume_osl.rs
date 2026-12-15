
//! Volume scatter node: phase-function closure scaled by colour and non-negative density.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_scatter_volume.osl";
pub const ORIGINAL_LINES: u32 = 20;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_scatter_volume",inputs:&["phase","Color","Density","Anisotropy","IOR","Backscatter","Alpha","Diameter"],outputs:&["Volume"]};
#[derive(Clone,Copy,Debug)] pub struct Inputs{pub phase:&'static str,pub color:Color,pub density:f32,pub anisotropy:f32,pub ior:f32,pub backscatter:f32,pub alpha:f32,pub diameter:f32}
impl Default for Inputs{fn default()->Self{Self{phase:"Henyey-Greenstein",color:[0.8;3],density:1.0,anisotropy:0.0,ior:1.33,backscatter:0.1,alpha:0.5,diameter:20.0}}}
/// Henyey-Greenstein phase value at cos-angle `mu` (CPU mirror check).
pub fn hg_phase(g:f32,mu:f32)->f32{let g=clampf(g,-0.999,0.999);let d=1.0+g*g-2.0*g*mu;(1.0-g*g)/(4.0*std::f32::consts::PI*d*d.sqrt())}
pub fn eval(i:&Inputs)->Closure{let w=vscale(i.color,i.density.max(0.0));Closure::new(i.phase,w)}
#[cfg(test)] mod tests{use super::*;#[test]fn defaults_and_clamp(){let c=eval(&Inputs{density:-2.0,..Default::default()});assert_eq!(c.weight,[0.0;3]);assert!(hg_phase(0.0,0.0)>0.07&&hg_phase(0.0,0.0)<0.09);}}
