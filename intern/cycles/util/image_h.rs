//! Rust equivalent of upstream `intern/cycles/util/image.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: OpenImageIO type aliases omitted; pixel cast/multiply/finite helpers and half stand-in implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct Half(pub u16);
pub fn half_to_float(h:Half)->f32{let bits=h.0 as u32;let sign=(bits>>15)&1;
 let exp=(bits>>10)&0x1f;let frac=bits&0x3ff;
 let v=if exp==0{(frac as f32)*(2f32.powi(-24))}
  else if exp==31{if frac==0{f32::INFINITY}else{f32::NAN}}
  else{(1.0+frac as f32/1024.0)*2f32.powi(exp as i32-15)};
 if sign==1{-v}else{v}}
pub fn float_to_half(v:f32)->Half{if v.is_nan(){return Half(0x7e00);}
 let bits=v.to_bits();let sign=((bits>>16)&0x8000) as u16;
 let exp=((bits>>23)&0xff) as i32;let frac=bits&0x7f_ffff;
 if exp==255{return Half(sign|0x7c00);}
 let e=exp-127+15;
 if e>=31{return Half(sign|0x7c00);}
 if e<=0{if e<-10{return Half(sign);}
  let m=frac|0x80_0000;let shift=(14-e) as u32;
  let mut half=(m>>shift) as u16;
  if (m>>(shift-1))&1==1&&(m&((1<<(shift-1))-1)!=0||half&1==1){half+=1;}
  return Half(sign|half);}
 let mut half=sign|((e as u16)<<10)|((frac>>13) as u16);
 if frac&0x1000!=0&&(frac&0xfff!=0||half&1==1){half+=1;}
 Half(half)}
pub const HALF_MAX:f32=65504.0;

pub trait ImagePixel:Copy{fn to_float(self)->f32;fn from_float(v:f32)->Self;
 fn multiply_native(a:Self,b:Self)->Self;fn is_finite(self)->bool;}
impl ImagePixel for f32{fn to_float(self)->f32{self}fn from_float(v:f32)->Self{v}
 fn multiply_native(a:Self,b:Self)->Self{a*b}fn is_finite(self)->bool{self.is_finite()}}
impl ImagePixel for u8{fn to_float(self)->f32{self as f32/255.0}
 fn from_float(v:f32)->Self{if v<0.0{0}else if v>1.0-0.5/255.0{255}else{(255.0*v+0.5) as u8}}
 fn multiply_native(a:Self,b:Self)->Self{((a as u32*b as u32)/255) as u8}
 fn is_finite(self)->bool{true}}
impl ImagePixel for u16{fn to_float(self)->f32{self as f32/65535.0}
 fn from_float(v:f32)->Self{if v<0.0{0}else if v>1.0-0.5/65535.0{65535}else{(65535.0*v+0.5) as u16}}
 fn multiply_native(a:Self,b:Self)->Self{((a as u32*b as u32)/65535) as u16}
 fn is_finite(self)->bool{true}}
impl ImagePixel for Half{fn to_float(self)->f32{half_to_float(self)}
 fn from_float(v:f32)->Self{float_to_half(v)}
 fn multiply_native(a:Self,b:Self)->Self{float_to_half(half_to_float(a)*half_to_float(b))}
 fn is_finite(self)->bool{(self.0>>10)&0x1f!=31}}
pub fn util_image_cast_to_float<T:ImagePixel>(v:T)->f32{v.to_float()}
pub fn util_image_cast_from_float<T:ImagePixel>(v:f32)->T{T::from_float(v)}
pub fn util_image_multiply_native<T:ImagePixel>(a:T,b:T)->T{T::multiply_native(a,b)}
pub fn util_image_is_finite<T:ImagePixel>(a:T)->bool{a.is_finite()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn casts(){assert_eq!(util_image_cast_to_float(255u8),1.0);
  assert_eq!(util_image_cast_from_float::<u8>(0.5),128);
  assert_eq!(util_image_multiply_native(255u8,128),128);
  assert!((half_to_float(float_to_half(1.5))-1.5).abs()<1e-3);
  assert!(!util_image_is_finite(Half(0x7c00)));}}
