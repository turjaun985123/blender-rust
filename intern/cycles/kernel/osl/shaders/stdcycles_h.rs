
//! stdcycles OSL header: builtin closure declarations and constants.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/stdcycles.h";
pub const ORIGINAL_LINES: u32 = 107;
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
pub const FLT_MAX: f32 = 3.402823466e38;
pub const BUMP_FILTER_WIDTH: f32 = 0.1;
/// Builtin closure signatures (name, parameter names) declared for OSL.
pub const BUILTINS: &[(&str,&[&str])] = &[
 ("diffuse_ramp",&["N","colors[8]"]),("phong_ramp",&["N","exponent","colors[8]"]),
 ("diffuse_toon",&["N","size","smooth"]),("glossy_toon",&["N","size","smooth"]),
 ("ashikhmin_velvet",&["N","sigma"]),
 ("microfacet_f82_tint",&["distribution","N","T","ax","ay","f0","f82"]),
 ("microfacet_multi_ggx_glass",&["N","ag","eta","C"]),
 ("microfacet_multi_ggx_aniso",&["N","T","ax","ay","C"]),
 ("thin_glass",&["N","reflection","transmission","ior","alpha","thinfilm_thickness","thinfilm_ior","dielectric_tint"]),
 ("thin_subsurface",&["N","T","C","anisotropy","roughness"]),
 ("coat_bsdf",&["C","ior","roughness","anisotropy","darkening","N","T"]),
 ("bssrdf",&["method","N","radius","albedo"]),
 ("hair_reflection",&["N","roughnessu","roughnessv","T","offset"]),
 ("hair_transmission",&["N","roughnessu","roughnessv","T","offset"]),
 ("hair_chiang",&["N","sigma","roughnessu","roughnessv","coat","alpha","eta"]),
 ("hair_huang",&["N","sigma","roughness","tilt","eta","aspect_ratio","r_lobe","tt_lobe","trt_lobe"]),
 ("henyey_greenstein",&["g"]),("fournier_forand",&["B","IOR"]),("draine",&["g","alpha"]),
 ("rayleigh",&[]),("absorption",&[]),("ray_portal_bsdf",&["position","direction"])];
pub fn builtin(name:&str)->Option<&'static[&'static str]>{BUILTINS.iter().find(|(n,_)|*n==name).map(|(_,p)|*p)}
/// camera_shader_raster_position returns P; random sample returns N as vector.
pub fn camera_shader_raster_position(p:Vec3)->Vec3{p}
pub fn camera_shader_random_sample(n:Vec3)->Vec3{n}
/// sheen(N, roughness) forwards to sheen_bsdf with white colour.
pub fn sheen(normal:Vec3,roughness:f32)->Closure{let _=normal;let _=roughness;Closure::new("sheen_bsdf",[1.0;3])}
#[cfg(test)] mod tests{use super::*;#[test]fn decls(){assert_eq!(BUMP_FILTER_WIDTH,0.1);assert!(builtin("bssrdf").is_some());assert_eq!(sheen([0.0,0.0,1.0],0.5).weight,[1.0;3]);}}
