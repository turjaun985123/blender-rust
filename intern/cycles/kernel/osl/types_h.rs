
//! OSL types: device strings, closure ids/tree, shader globals, texture options/handles.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/types.h";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: closure component structs generated from closures_template.h not enumerated; OIIO layout size asserts host-side";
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
/// GPU: hash; CPU OSL>=1.14: ustringhash; older: ustring. Stand-in keeps both.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DeviceString{pub hash:usize,pub name:Option<&'static str>}
pub fn make_string(name:&'static str,hash:usize)->DeviceString{DeviceString{hash,name:Some(name)}}
pub fn make_string_gpu(hash:usize)->DeviceString{DeviceString{hash,name:None}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum OslClosureType{Mul=-1,Add=-2,None=0,Component=1,Layer=2}
#[derive(Clone,Debug,PartialEq)] pub enum OslClosure{None,Mul{weight:Color,inner:Box<OslClosure>},Add(Box<OslClosure>,Box<OslClosure>),Component{weight:Color},Layer(Box<OslClosure>)}
impl OslClosure{pub fn id(&self)->OslClosureType{match self{Self::Mul{..}=>OslClosureType::Mul,Self::Add(..)=>OslClosureType::Add,Self::None=>OslClosureType::None,Self::Component{..}=>OslClosureType::Component,Self::Layer(_)=>OslClosureType::Layer}}
 pub fn total_weight(&self)->Color{match self{Self::None=>[0.0;3],Self::Component{weight}=>*weight,
  Self::Mul{weight,inner}=>vmul(*weight,inner.total_weight()),
  Self::Add(a,b)=>vadd(a.total_weight(),b.total_weight()),Self::Layer(c)=>c.total_weight()}}}
#[derive(Clone,Copy,Debug,Default)] pub struct ShaderGlobals{
 pub p:Vec3,pub dpdx:Vec3,pub dpdy:Vec3,pub dpdz:Vec3,pub i:Vec3,pub didx:Vec3,pub didy:Vec3,
 pub n:Vec3,pub ng:Vec3,pub u:f32,pub dudx:f32,pub dudy:f32,pub v:f32,pub dvdx:f32,pub dvdy:f32,
 pub dpdu:Vec3,pub dpdv:Vec3,pub time:f32,pub dtime:f32,pub dpdtime:Vec3,
 pub ps:Vec3,pub dpsdx:Vec3,pub dpsdy:Vec3,pub thread_index:i32,pub shade_index:i32,
 pub surfacearea:f32,pub raytype:i32,pub flip_handedness:i32,pub backfacing:i32}
#[derive(Clone,Copy,Debug,Default)] pub struct OslNoiseOptions{}
/// OIIO>=3 texture options with verified defaults.
#[derive(Clone,Copy,Debug)] pub struct OslTextureOptions{pub firstchannel:i32,pub subimage:i32,pub swrap:u8,pub twrap:u8,pub rwrap:u8,pub mipmode:u8,pub interpmode:u8,pub conservative_filter:bool,pub anisotropic:u16,pub sblur:f32,pub tblur:f32,pub rblur:f32,pub swidth:f32,pub twidth:f32,pub rwidth:f32,pub fill:f32,pub rnd:f32,pub colortransformid:i32,pub envlayout:i32}
impl Default for OslTextureOptions{fn default()->Self{Self{firstchannel:0,subimage:0,swrap:0,twrap:0,rwrap:0,mipmode:0,interpmode:3,conservative_filter:true,anisotropic:32,sblur:0.0,tblur:0.0,rblur:0.0,swidth:1.0,twidth:1.0,rwidth:1.0,fill:0.0,rnd:-1.0,colortransformid:0,envlayout:0}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u32)] pub enum OslTextureHandleType{Image=1,Ies=2,Bevel=3,Ao=4}
pub fn handle_encode(t:OslTextureHandleType,id:u32)->usize{((t as usize)<<32)|(id as usize)}
pub fn handle_type(handle:usize)->Option<OslTextureHandleType>{match (handle>>32) as u32{1=>Some(OslTextureHandleType::Image),2=>Some(OslTextureHandleType::Ies),3=>Some(OslTextureHandleType::Bevel),4=>Some(OslTextureHandleType::Ao),_=>None}}
pub fn handle_id(handle:usize)->i32{(handle&0xffff_ffff) as u32 as i32}
#[cfg(test)] mod tests{use super::*;#[test]fn handles_and_closures(){
 let h=handle_encode(OslTextureHandleType::Bevel,42);assert_eq!(handle_type(h),Some(OslTextureHandleType::Bevel));assert_eq!(handle_id(h),42);
 let c=OslClosure::Mul{weight:[0.5;3],inner:Box::new(OslClosure::Component{weight:[1.0;3]})};
 assert_eq!(c.id(),OslClosureType::Mul);assert_eq!(c.total_weight(),[0.5;3]);
 assert_eq!(OslTextureOptions::default().anisotropic,32);assert_eq!(OslTextureOptions::default().interpmode,3);}}
