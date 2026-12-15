
//! Vector curves node: per-channel ramp lookup normalised by min/max, mixed by Fac.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_vector_curves.osl";
pub const ORIGINAL_LINES: u32 = 28;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_vector_curves",inputs:&["ramp","min_x","max_x","extrapolate","VectorIn","Fac"],outputs:&["VectorOut"]};
/// Ramp lookup stand-in: piecewise-linear over evenly spaced colour stops;
/// extrapolate clamps or extends end segments.
pub fn ramp_lookup(ramp:&[Color],x:f32,extrapolate:bool)->Color{if ramp.is_empty(){return [0.0;3];}if ramp.len()==1{return ramp[0];}let pos=x*(ramp.len()-1) as f32;let pos=if extrapolate{pos}else{clampf(pos,0.0,(ramp.len()-1) as f32)};let i=pos.floor();let idx=clampf(i,0.0,(ramp.len()-2) as f32) as usize;let t=pos-idx as f32;let a=ramp[idx];let b=ramp[idx+1];[mixf(a[0],b[0],t),mixf(a[1],b[1],t),mixf(a[2],b[2],t)]}
pub fn eval(ramp:&[Color],min_x:f32,max_x:f32,extrapolate:bool,v:Vec3,fac:f32)->Vec3{let d=max_x-min_x;let c=[safe_div(v[0]-min_x,d),safe_div(v[1]-min_x,d),safe_div(v[2]-min_x,d)];let out=[ramp_lookup(ramp,c[0],extrapolate)[0],ramp_lookup(ramp,c[1],extrapolate)[1],ramp_lookup(ramp,c[2],extrapolate)[2]];[mixf(v[0],out[0],fac),mixf(v[1],out[1],fac),mixf(v[2],out[2],fac)]}
#[cfg(test)] mod tests{use super::*;#[test]fn identity_ramp(){let ramp=[[0.0;3],[1.0;3]];assert_eq!(eval(&ramp,0.0,1.0,true,[0.25,0.5,0.75],1.0),[0.25,0.5,0.75]);}}
