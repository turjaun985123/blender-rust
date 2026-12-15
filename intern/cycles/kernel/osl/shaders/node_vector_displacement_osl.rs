
//! Vector displacement node: tangent/object/world space displacement.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_vector_displacement.osl";
pub const ORIGINAL_LINES: u32 = 46;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_vector_displacement",inputs:&["Vector","Midlevel","Scale","space","attr_name","attr_sign_name"],outputs:&["Displacement"]};
/// tangent/normal already in object space; `to_world` applied by caller flag result space.
pub fn eval(vector:Color,midlevel:f32,scale:f32,space:&str,n_object:Vec3,t_object:Option<Vec3>,dpdu:Vec3,tangent_sign:Option<f32>)->(Vec3,bool){
 let offset=vscale(vsub(vector,[midlevel;3]),scale);
 let disp=if space=="tangent"{let n=vnorm(n_object);let t=vnorm(t_object.unwrap_or(dpdu));
   let mut b=vnorm(vcross(n,t));if let Some(s)=tangent_sign{b=vscale(b,s);}
   // Note axis order: T*x + N*y + B*z.
   vadd(vadd(vscale(t,offset[0]),vscale(n,offset[1])),vscale(b,offset[2]))}else{offset};
 (disp,space!="world")}
#[cfg(test)] mod tests{use super::*;#[test]fn tangent_axes(){let (d,conv)=eval([1.0,0.0,0.0],0.0,2.0,"tangent",[0.0,0.0,1.0],Some([1.0,0.0,0.0]),[1.0,0.0,0.0],None);assert_eq!(d,[2.0,0.0,0.0]);assert!(conv);}}
