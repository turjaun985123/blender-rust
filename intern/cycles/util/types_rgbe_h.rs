//! Rust conversion of upstream Blender file `intern/cycles/util/types_rgbe.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_rgbe.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
pub const RGBE_EXP_BIAS:i32=15;
pub const RGBE_MANTISSA_BITS:i32=8;
pub const RGBE_EXPONENT_BITS:i32=5;
pub const RGBE_MAX:f32=65280.0;
/// Packed RGB + shared exponent (sign bits in the exponent byte's top bits
/// per upstream layout: 5-bit exponent, 3 sign bits).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Rgbe{pub r:u8,pub g:u8,pub b:u8,pub e:u8}
impl Rgbe{
 pub fn encode(rgb:Float3)->Self{
  let max_v=rgb.x.abs().max(rgb.y.abs()).max(rgb.z.abs()).min(RGBE_MAX);
  if max_v==0.0{return Self::default();}
  let exp=max_v.log2().ceil() as i32;
  let scale=256.0/2f32.powi(exp);
  let enc=|v:f32|->u8{(v.abs()*scale).clamp(0.0,255.0) as u8};
  let sign_bits=(((rgb.x.to_bits()>>31) as u8)<<7)
   |(((rgb.y.to_bits()>>31) as u8)<<6)|(((rgb.z.to_bits()>>31) as u8)<<5);
  let e=((exp+RGBE_EXP_BIAS) as u8&0x1f)|sign_bits;
  Self{r:enc(rgb.x),g:enc(rgb.y),b:enc(rgb.z),e}}
 pub fn decode(self)->Float3{
  let e=(self.e&0x1f) as i32;
  let f=2f32.powi(e-(RGBE_EXP_BIAS+RGBE_MANTISSA_BITS));
  let sign=|bit:u8|if self.e&bit!=0{-1.0}else{1.0};
  Float3{x:self.r as f32*f*sign(0x80),y:self.g as f32*f*sign(0x40),z:self.b as f32*f*sign(0x20)}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let c=Float3{x:1.0,y:0.5,z:0.25};
 let d=Rgbe::encode(c).decode();
 assert!((d.x-c.x).abs()<0.02&&(d.y-c.y).abs()<0.02&&(d.z-c.z).abs()<0.02);
 assert_eq!(std::mem::size_of::<Rgbe>(),4);}}
