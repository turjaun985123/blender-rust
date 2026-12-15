
//! Vector rotate node: euler XYZ or axis-angle about a centre, optional invert.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_vector_rotate.osl";
pub const ORIGINAL_LINES: u32 = 37;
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_vector_rotate",inputs:&["invert","rotate_type","VectorIn","Center","Rotation","Axis","Angle"],outputs:&["VectorOut"]};
pub fn rotate_axis(v:Vec3,axis:Vec3,angle:f32)->Vec3{let a=vnorm(axis);let (s,c)=(angle.sin(),angle.cos());
 vadd(vadd(vscale(v,c),vscale(vcross(a,v),s)),vscale(a,vdot(a,v)*(1.0-c)))}
pub fn euler_xyz(v:Vec3,r:Vec3)->Vec3{let v=rotate_axis(v,[1.0,0.0,0.0],r[0]);let v=rotate_axis(v,[0.0,1.0,0.0],r[1]);rotate_axis(v,[0.0,0.0,1.0],r[2])}
pub fn eval(invert:bool,rotate_type:&str,v:Vec3,center:Vec3,rotation:Vec3,axis:Vec3,angle:f32)->Vec3{
 let local=vsub(v,center);
 let out=if rotate_type=="euler_xyz"{if invert{euler_xyz(local,vscale(rotation,-1.0))}else{euler_xyz(local,rotation)}}
 else{let a=if invert{-angle}else{angle};match rotate_type{
  "x_axis"=>rotate_axis(local,[1.0,0.0,0.0],a),"y_axis"=>rotate_axis(local,[0.0,1.0,0.0],a),
  "z_axis"=>rotate_axis(local,[0.0,0.0,1.0],a),
  _=>if vlen(axis)!=0.0{rotate_axis(local,axis,a)}else{return v;}}};
 vadd(out,center)}
#[cfg(test)] mod tests{use super::*;#[test]fn z90(){let o=eval(false,"z_axis",[1.0,0.0,0.0],[0.0;3],[0.0;3],[0.0,0.0,1.0],std::f32::consts::FRAC_PI_2);assert!(o[0].abs()<1e-6&& (o[1]-1.0).abs()<1e-6);}}
