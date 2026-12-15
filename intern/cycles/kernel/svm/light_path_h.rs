
//! SVM light path and light falloff nodes.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/light_path.h";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: integrator bounce counters host-supplied in PathInfo";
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

#[derive(Clone,Copy,Debug,Default)] pub struct PathInfo{
 pub camera:bool,pub shadow:bool,pub diffuse:bool,pub glossy:bool,pub singular:bool,
 pub reflection:bool,pub transmission:bool,pub volume_scatter:bool,pub backfacing:bool,
 pub ray_length:f32,pub bounce:f32,pub transparent_bounce:f32,pub diffuse_bounce:f32,
 pub glossy_bounce:f32,pub transmission_bounce:f32,pub portal_bounce:f32,pub emission:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum LightPath{Camera,Shadow,Diffuse,Glossy,Singular,Reflection,Transmission,VolumeScatter,Backfacing,RayLength,RayDepth,RayTransparent,RayDiffuse,RayGlossy,RayTransmission,RayPortal}
pub fn light_path(t:LightPath,p:&PathInfo)->f32{let b=|x:bool|if x{1.0}else{0.0};match t{
 LightPath::Camera=>b(p.camera),LightPath::Shadow=>b(p.shadow),LightPath::Diffuse=>b(p.diffuse),
 LightPath::Glossy=>b(p.glossy),LightPath::Singular=>b(p.singular),LightPath::Reflection=>b(p.reflection),
 LightPath::Transmission=>b(p.transmission),LightPath::VolumeScatter=>b(p.volume_scatter),
 LightPath::Backfacing=>b(p.backfacing),LightPath::RayLength=>p.ray_length,
 LightPath::RayDepth=>p.bounce+if p.shadow||p.emission{1.0}else{0.0},
 LightPath::RayTransparent=>p.transparent_bounce,LightPath::RayDiffuse=>p.diffuse_bounce,
 LightPath::RayGlossy=>p.glossy_bounce,LightPath::RayTransmission=>p.transmission_bounce,
 LightPath::RayPortal=>p.portal_bounce}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Falloff{Quadratic,Linear,Constant}
pub fn light_falloff(t:Falloff,mut strength:f32,ray_length:f32,smooth:f32)->f32{
 if ray_length==f32::MAX{return strength;}
 match t{Falloff::Quadratic=>{},Falloff::Linear=>strength*=ray_length,
  Falloff::Constant=>strength*=ray_length*ray_length}
 if smooth>0.0{let sq=ray_length*ray_length;strength*=sq/(smooth+sq);}strength}
pub fn node(stack:&mut Stack,t:LightPath,p:&PathInfo,out:Option<usize>){store(stack,out,light_path(t,p));}
#[cfg(test)] mod tests{use super::*;#[test]fn falloff_and_depth(){
 assert_eq!(light_falloff(Falloff::Linear,2.0,3.0,0.0),6.0);
 assert_eq!(light_falloff(Falloff::Constant,2.0,f32::MAX,0.0),2.0);
 let p=PathInfo{bounce:2.0,shadow:true,..Default::default()};
 assert_eq!(light_path(LightPath::RayDepth,&p),3.0);}}
