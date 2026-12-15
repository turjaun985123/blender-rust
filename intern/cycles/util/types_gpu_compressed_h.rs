//! Rust conversion of upstream Blender file `intern/cycles/util/types_gpu_compressed.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_gpu_compressed.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 181;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Half-precision (binary16) compressed storage for GPU state.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Half(pub u16);
pub fn float_to_half(f:f32)->Half{
 let bits=f.to_bits();let sign=((bits>>16)&0x8000) as u16;
 let exp=((bits>>23)&0xff) as i32;let mant=bits&0x7fffff;
 if exp==255{return Half(sign|0x7c00|if mant!=0{0x200}else{0});}
 let e=exp-127+15;
 if e>=31{return Half(sign|0x7c00);}
 if e<=0{
  if e<-10{return Half(sign);}
  let m=mant|0x800000;let shift=(14-e) as u32;
  let mut h=(m>>shift) as u16;
  if (m>>(shift-1))&1==1{h+=1;}
  return Half(sign|h);}
 Half(sign|((e as u16)<<10)|((mant>>13) as u16))}
pub fn half_to_float(h:Half)->f32{
 let sign=((h.0 as u32&0x8000)<<16);let exp=((h.0>>10)&0x1f) as i32;let mant=(h.0&0x3ff) as u32;
 if exp==0{
  if mant==0{return f32::from_bits(sign);}
  let mut m=mant;let mut e=-14;
  while m&0x400==0{m<<=1;e-=1;}
  m&=0x3ff;
  return f32::from_bits(sign|(((e+127) as u32)<<23)|(m<<13));}
 if exp==31{return f32::from_bits(sign|0x7f800000|(mant<<13));}
 f32::from_bits(sign|(((exp-15+127) as u32)<<23)|(mant<<13))}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct PackedHalf3{pub x:Half,pub y:Half,pub z:Half}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
pub struct FloatCompressedOnGpu;
impl FloatCompressedOnGpu{
 pub fn compress(v:f32)->Half{float_to_half(v)}
 pub fn decompress(h:Half)->f32{half_to_float(h)}}
pub struct SpectrumCompressedOnGpu;
impl SpectrumCompressedOnGpu{
 pub fn compress(v:Float3)->PackedHalf3{PackedHalf3{x:float_to_half(v.x),y:float_to_half(v.y),z:float_to_half(v.z)}}
 pub fn decompress(p:PackedHalf3)->Float3{Float3{x:half_to_float(p.x),y:half_to_float(p.y),z:half_to_float(p.z)}}}
pub trait GpuStateStorage{type GpuType;}
impl GpuStateStorage for f32{type GpuType=f32;}
impl GpuStateStorage for FloatCompressedOnGpu{type GpuType=Half;}
impl GpuStateStorage for SpectrumCompressedOnGpu{type GpuType=PackedHalf3;}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert_eq!(half_to_float(float_to_half(1.5)),1.5);
 assert_eq!(half_to_float(float_to_half(-2.0)),-2.0);
 assert!(half_to_float(float_to_half(f32::INFINITY)).is_infinite());}}
