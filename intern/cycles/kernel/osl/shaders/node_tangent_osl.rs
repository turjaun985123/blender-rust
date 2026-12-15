
//! Tangent node: UV-map attribute or radial tangent about an axis, orthonormalised vs normal.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_tangent.osl";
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_tangent",inputs:&["attr_name","direction_type","axis"],outputs:&["Tangent"]};
/// Radial tangent in generated space (centre 0.5) for axis x/y/z.
pub fn radial(generated:Vec3,axis:&str)->Vec3{match axis{"x"=>[0.0,-(generated[2]-0.5),generated[1]-0.5],"y"=>[-(generated[2]-0.5),0.0,generated[0]-0.5],_=>[-(generated[1]-0.5),generated[0]-0.5,0.0]}}
/// Project tangent into plane perpendicular to `n`: cross(N, norm(cross(T,N))).
pub fn orthonormalise(t:Vec3,n:Vec3)->Vec3{vcross(n,vnorm(vcross(t,n)))}
pub fn eval(direction_type:&str,axis:&str,attr:Option<Vec3>,generated:Option<Vec3>,p:Vec3,n:Vec3)->Vec3{let t=if direction_type=="uv_map"{attr.unwrap_or([0.0;3])}else if direction_type=="radial"{radial(generated.unwrap_or(p),axis)}else{[0.0;3]};orthonormalise(t,n)}
#[cfg(test)] mod tests{use super::*;#[test]fn radial_z(){let t=eval("radial","z",None,Some([1.0,0.5,0.5]),[0.0;3],[0.0,0.0,1.0]);assert!(t[1].abs()>0.99);}}
