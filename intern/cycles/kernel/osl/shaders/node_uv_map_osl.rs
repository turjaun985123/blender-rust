
//! UV map node: attribute/dupli UV with optional bump derivative offset.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_uv_map.osl";
pub const ORIGINAL_LINES: u32 = 33;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_uv_map",inputs:&["from_dupli","attribute","bump_offset","bump_filter_width"],outputs:&["UV"]};
pub const BUMP_FILTER_WIDTH: f32 = 1.0; // host-provided width stand-in value is passed in
#[derive(Clone,Copy,Debug)] pub struct Inputs{pub from_dupli:bool,pub attribute:&'static str,pub bump_offset:&'static str,pub bump_filter_width:f32}
/// `uv` is the fetched attribute (dupli/default/named chosen by caller/host);
/// derivative offset applies only when not from dupli.
pub fn eval(i:&Inputs,uv:Vec3,duv_dx:Vec3,duv_dy:Vec3)->Vec3{if i.from_dupli{return uv;}match i.bump_offset{"dx"=>vadd(uv,vscale(duv_dx,i.bump_filter_width)),"dy"=>vadd(uv,vscale(duv_dy,i.bump_filter_width)),_=>uv}}
pub fn attribute_name(i:&Inputs)->&'static str{if i.from_dupli{"geom:dupli_uv"}else if i.attribute.is_empty(){"geom:uv"}else{i.attribute}}
#[cfg(test)] mod tests{use super::*;#[test]fn offset(){let i=Inputs{from_dupli:false,attribute:"",bump_offset:"dx",bump_filter_width:0.5};assert_eq!(eval(&i,[0.0;3],[1.0,0.0,0.0],[0.0;3]),[0.5,0.0,0.0]);assert_eq!(attribute_name(&i),"geom:uv");}}
