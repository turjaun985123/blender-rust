//! OptiX/CUDA compatibility layer: feature defines, qualifier spellings, half conversion.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/device/optix/compat.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/optix/compat.h";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";
pub const KERNEL_GPU:bool=true; pub const KERNEL_CUDA:bool=true; pub const KERNEL_OPTIX:bool=true;
pub const OPTIX_DONT_INCLUDE_CUDA:bool=true;
pub const FLT_MIN_CUBIN:f32=1.17549435e-38; pub const FLT_MAX_CUBIN:f32=3.4028235e38;
pub const FLT_EPSILON_CUBIN:f32=1.1920929e-07;
/// Own-word descriptor of each qualifier macro's expansion.
pub fn qualifier_spelling(name:&str)->Option<&'static str>{Some(match name{
 "ccl_device"=>"static __device__ __forceinline__",
 "ccl_device_extern"=>"extern \"C\" __device__",
 "ccl_device_noinline"=>"static __device__ __noinline__",
 "ccl_inline_constant"=>"static __constant__",
 "ccl_device_constant"=>"__constant__ __device__",
 "ccl_gpu_shared"=>"__shared__",
 "ccl_restrict"=>"__restrict__",
 "ccl_global"|"ccl_private"|"ccl_may_alias"=>"" ,
 "kernel_assert"=>"" ,
 _=>return None})}
pub type CuTexObject=u64; pub type GpuImageObject2d=CuTexObject;
/// CPU mirror of a 2D texture-object read over a row-major stand-in image.
pub fn image_read_2d<T:Copy>(pixels:&[T],width:usize,height:usize,x:f32,y:f32)->Option<T>{
  if width==0||height==0{return None;}
  let ix=((x.fract()+1.0).fract()*(width as f32))as usize; let iy=((y.fract()+1.0).fract()*(height as f32))as usize;
  pixels.get(iy.min(height-1)*width+ix.min(width-1)).copied()}
/// IEEE-754 binary16 conversion (round-to-nearest-even), mirroring cvt.rn.f16.f32.
pub fn float_to_half(f:f32)->u16{
  let bits=f.to_bits(); let sign=((bits>>16)&0x8000)as u16;
  let exp=((bits>>23)&0xFF)as i32-127; let frac=bits&0x7FFFFF;
  if exp>=16{return sign|0x7C00|if frac!=0{0x200}else{0};}
  if exp<-14{ // subnormal / zero
    if exp<-24{return sign;}
    let m=frac|0x800000; let shift=(-exp-1)as u32;
    let mut h=(m>>shift)as u16; let rem=m&((1u32<<shift)-1); let halfway=1u32<<(shift-1);
    if rem>halfway||(rem==halfway&&(h&1)==1){h+=1;} return sign|h;}
  let mut h=sign|(((exp+15)as u16)<<10)|((frac>>13)as u16);
  let rem=frac&0x1FFF; if rem>0x1000||(rem==0x1000&&(h&1)==1){h+=1;} h}
pub fn half_to_float(h:u16)->f32{
  let sign=if h&0x8000!=0{-1.0f32}else{1.0}; let exp=((h>>10)&0x1F)as i32; let frac=(h&0x3FF)as f32;
  if exp==31{return if frac==0.0{sign*f32::INFINITY}else{f32::NAN};}
  if exp==0{return sign*(frac/1024.0)*2f32.powi(-14);}
  sign*(1.0+frac/1024.0)*2f32.powi(exp-15)}
#[cfg(test)]mod tests{use super::*;
#[test]fn half_rt(){for f in [0.0f32,1.0,-2.5,0.1,65504.0]{let g=half_to_float(float_to_half(f));assert!((g-f).abs()<=f.abs()*0.001+1e-4,"{f} {g}");}}
#[test]fn qual(){assert_eq!(qualifier_spelling("ccl_gpu_shared"),Some("__shared__"));assert_eq!(qualifier_spelling("nope"),None);}}
