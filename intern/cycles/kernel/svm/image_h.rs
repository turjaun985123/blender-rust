
//! SVM image/environment texture nodes: projection, box mapping, alpha handling.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/image.h";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: texture sampling/filtering host-supplied via closure";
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

pub const FLAG_ALPHA_UNASSOCIATE: u32 = 1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ImageProjection{Flat,Box,Sphere,Tube}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum EnvProjection{Equirectangular,MirrorBall}
pub fn texco_remap_square(co:Vec3)->Vec3{[co[0]*2.0-1.0,co[1]*2.0-1.0,co[2]*2.0-1.0]}
pub fn map_to_sphere(co:Vec3)->[f32;2]{
 let d=vnorm(co);[0.5+d[0].atan2(-d[2])/(2.0*std::f32::consts::PI),
  0.5-d[1].clamp(-1.0,1.0).asin()/std::f32::consts::PI]}
pub fn map_to_tube(co:Vec3)->[f32;2]{
 [0.5+co[1].atan2(co[0])/(2.0*std::f32::consts::PI),co[2]*0.5+0.5]}
pub fn image_mapping(co:Vec3,proj:ImageProjection)->[f32;2]{match proj{
 ImageProjection::Flat=>[co[0],co[1]],
 ImageProjection::Box=>[co[0],co[1]],
 ImageProjection::Sphere=>map_to_sphere(texco_remap_square(co)),
 ImageProjection::Tube=>map_to_tube(texco_remap_square(co))}}
pub fn direction_to_equirectangular(co:Vec3)->[f32;2]{
 let d=vnorm(co);[0.5-d[0].atan2(d[1])/(2.0*std::f32::consts::PI),
  d[2].clamp(-1.0,1.0).acos()/std::f32::consts::PI]}
pub fn direction_to_mirrorball(co:Vec3)->[f32;2]{
 let d=vnorm(co);let denom=2.0*(2.0*(d[2]+1.0)).sqrt().max(1e-6);
 [d[0]/denom+0.5,d[1]/denom+0.5]}
pub fn env_projection(co:Vec3,proj:EnvProjection)->[f32;2]{match proj{
 EnvProjection::Equirectangular=>direction_to_equirectangular(co),
 EnvProjection::MirrorBall=>direction_to_mirrorball(co)}}
pub fn unassociate_alpha(mut rgba:[f32;4],flags:u32)->[f32;4]{
 let alpha=rgba[3];
 if flags&FLAG_ALPHA_UNASSOCIATE!=0&&alpha!=1.0&&alpha!=0.0{
  rgba[0]/=alpha;rgba[1]/=alpha;rgba[2]/=alpha;rgba[3]=alpha;}rgba}
/// sample(uv) -> rgba; missing colour used when sample returns None.
pub fn image_texture(co:Vec3,proj:ImageProjection,flags:u32,missing:[f32;4],
 sample:&dyn Fn([f32;2])->Option<[f32;4]>)->[f32;4]{
 let uv=image_mapping(co,proj);
 unassociate_alpha(sample(uv).unwrap_or(missing),flags)}
/// Box projection: blend three axis projections by normal weights.
pub fn image_box(co:Vec3,normal:Vec3,blend:f32,flags:u32,missing:[f32;4],
 sample:&dyn Fn([f32;2])->Option<[f32;4]>)->[f32;4]{
 let w=[normal[0].abs().powf(blend.max(0.01)),normal[1].abs().powf(blend.max(0.01)),normal[2].abs().powf(blend.max(0.01))];
 let sum=(w[0]+w[1]+w[2]).max(1e-6);
 let samples=[sample([co[1],co[2]]).unwrap_or(missing),sample([co[0],co[2]]).unwrap_or(missing),sample([co[0],co[1]]).unwrap_or(missing)];
 let mut out=[0.0;4];
 for i in 0..4{out[i]=(samples[0][i]*w[0]+samples[1][i]*w[1]+samples[2][i]*w[2])/sum;}
 unassociate_alpha(out,flags)}
pub fn node(stack:&mut Stack,co:usize,proj:ImageProjection,flags:u32,missing:Color,missing_alpha:f32,
 sample:&dyn Fn([f32;2])->Option<[f32;4]>,color_out:Option<usize>,alpha_out:Option<usize>){
 let f=image_texture(load3(stack,co),proj,flags,[missing[0],missing[1],missing[2],missing_alpha],sample);
 store3(stack,color_out,[f[0],f[1],f[2]]);store(stack,alpha_out,f[3]);}
#[cfg(test)] mod tests{use super::*;#[test]fn projections(){
 assert_eq!(texco_remap_square([0.5;3]),[0.0;3]);
 let uv=direction_to_equirectangular([0.0,1.0,0.0]);assert!((uv[1]-0.5).abs()<1e-6);
 assert_eq!(unassociate_alpha([0.25,0.25,0.25,0.5],FLAG_ALPHA_UNASSOCIATE),[0.5,0.5,0.5,0.5]);
 let f=image_texture([0.5,0.5,0.0],ImageProjection::Flat,0,[1.0;4],&|_|None);assert_eq!(f,[1.0;4]);}}
