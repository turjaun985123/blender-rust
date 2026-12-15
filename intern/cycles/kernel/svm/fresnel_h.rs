
//! SVM fresnel and layer-weight nodes (dielectric fresnel).
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/fresnel.h";
pub const ORIGINAL_LINES: u32 = 65;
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

pub fn fresnel_dielectric_cos(cos_i:f32,eta:f32)->f32{
 let cos_i=clampf(cos_i,-1.0,1.0);let sin2_t=eta*eta*(1.0-cos_i*cos_i);
 if sin2_t>=1.0{return 1.0;}let cos_t=(1.0-sin2_t).sqrt();
 let rs=(eta*cos_i-cos_t)/(eta*cos_i+cos_t);let rp=(eta*cos_t-cos_i)/(eta*cos_t+cos_i);
 0.5*(rs*rs+rp*rp)}
pub fn fresnel(ior:f32,wi:Vec3,normal:Vec3,backfacing:bool)->f32{
 let mut eta=ior.max(1e-5);if backfacing{eta=1.0/eta;}fresnel_dielectric_cos(vdot(wi,normal),eta)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum LayerWeight{Fresnel,Facing}
pub fn layer_weight(t:LayerWeight,blend:f32,wi:Vec3,normal:Vec3,backfacing:bool)->f32{
 if t==LayerWeight::Fresnel{let mut eta=(1.0-blend).max(1e-5);if !backfacing{eta=1.0/eta;}
  fresnel_dielectric_cos(vdot(wi,normal),eta)}
 else{let mut f=vdot(wi,normal).abs();if blend!=0.5{let b=clampf(blend,0.0,1.0-1e-5);
  let b=if b<0.5{2.0*b}else{0.5/(1.0-b)};f=f.powf(b);}1.0-f}}
pub fn node_fresnel(stack:&mut Stack,ior:usize,wi:Vec3,normal:Vec3,backfacing:bool,out:Option<usize>){
 let f=fresnel(load(stack,ior),wi,normal,backfacing);store(stack,out,f);}
#[cfg(test)] mod tests{use super::*;#[test]fn normal_incidence(){let f=fresnel(1.5,[0.0,0.0,1.0],[0.0,0.0,1.0],false);assert!((f-0.04).abs()<0.01);assert_eq!(layer_weight(LayerWeight::Facing,0.5,[0.0,0.0,1.0],[0.0,0.0,1.0],false),0.0);}}
