//! Rust equivalent of upstream `intern/cycles/util/image_impl.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image_impl.h";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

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

pub trait ImagePixel:Copy{fn to_float(self)->f32;fn from_float(v:f32)->Self;fn zero()->Self;}
macro_rules! px{($t:ty,$max:expr)=>{impl ImagePixel for $t{
 fn to_float(self)->f32{self as f32/$max}
 fn from_float(v:f32)->Self{if v<0.0{0}else if v>1.0-0.5/$max{$max as $t}else{($max*v+0.5) as $t}}
 fn zero()->Self{0}}}}
px!(u8,255.0); px!(u16,65535.0);
impl ImagePixel for f32{fn to_float(self)->f32{self}fn from_float(v:f32)->Self{v}fn zero()->Self{0.0}}
impl ImagePixel for Half{fn to_float(self)->f32{half_to_float(self)}
 fn from_float(v:f32)->Self{float_to_half(v)}fn zero()->Self{Half(0)}}
fn read<T:Copy>(p:&[T],w:i64,comp:i64,x:i64,y:i64)->&[T]{
 let i=((y*w+x)*comp) as usize;&p[i..i+comp as usize]}
fn downscale_sample<T:ImagePixel>(p:&[T],w:i64,h:i64,comp:i64,kernel:i64,x:f32,y:f32,out:&mut[T]){
 assert!(comp<=4);let(ix,iy)=(x as i64,y as i64);let mut acc=[0.0f32;4];let mut count=0i64;
 for dy in 0..kernel{for dx in 0..kernel{let(nx,ny)=(ix+dx,iy+dy);
  if nx>=w||ny>=h{continue;}
  for k in 0..comp as usize{acc[k]+=read(p,w,comp,nx,ny)[k].to_float();}
  count+=1;}}
 for k in 0..comp as usize{out[k]=if count!=0{T::from_float(acc[k]/count as f32)}else{T::zero()};}}
pub fn util_image_resize_pixels<T:ImagePixel>(input:&[T],iw:i64,ih:i64,comp:i64,scale:f32)
 ->(Vec<T>,i64,i64){
 if scale==1.0{return(input.to_vec(),iw,ih);}
 let ow=((iw as f32*scale) as i64).max(1);let oh=((ih as f32*scale) as i64).max(1);
 let mut out=vec![T::zero();(ow*oh*comp) as usize];
 if scale<1.0{let inv=1.0/scale;let kernel=(inv+0.5) as i64;
  for y in 0..oh{for x in 0..ow{let i=((y*ow+x)*comp) as usize;
   downscale_sample(input,iw,ih,comp,kernel,x as f32*inv,y as f32*inv,&mut out[i..i+comp as usize]);}}}
 // Upscaling was left unimplemented upstream; output stays zero-filled.
 (out,ow,oh)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn downscale_averages(){let img=vec![0u8,255,255,0];
  let(out,w,h)=util_image_resize_pixels(&img,2,2,1,0.5);
  assert_eq!((w,h),(1,1));assert_eq!(out,vec![128]);}
 #[test] fn identity(){let(out,w,h)=util_image_resize_pixels(&[1.0f32,2.0],2,1,1,1.0);
  assert_eq!((out,w,h),(vec![1.0,2.0],2,1));}}
