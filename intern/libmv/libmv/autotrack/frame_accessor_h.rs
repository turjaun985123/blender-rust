//! FrameAccessor interface: image/mask fetch with downscale (2^downscale), region, transform; mono/RGBA modes.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/frame_accessor.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/frame_accessor.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InputMode{Mono=0,Rgba=1}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Region{pub min:[f32;2],pub max:[f32;2]}
#[derive(Clone,Debug,PartialEq)]
pub struct FloatImage{pub width:usize,pub height:usize,pub channels:usize,pub data:Vec<f32>}
impl FloatImage{
 pub fn new(width:usize,height:usize,channels:usize)->Self{
  Self{width,height,channels,data:vec![0.0;width*height*channels]}}
 pub fn get(&self,y:usize,x:usize,c:usize)->f32{self.data[(y*self.width+x)*self.channels+c]}
 pub fn set(&mut self,y:usize,x:usize,c:usize,v:f32){
  let i=(y*self.width+x)*self.channels+c;self.data[i]=v;}
 pub fn downscaled(&self,factor:usize)->Self{
  if factor<=1{return self.clone();}
  let w=self.width.div_ceil(factor);let h=self.height.div_ceil(factor);
  let mut out=Self::new(w,h,self.channels);
  for y in 0..h{for x in 0..w{for c in 0..self.channels{
   out.set(y,x,c,self.get((y*factor).min(self.height-1),(x*factor).min(self.width-1),c));}}}
  out}
 pub fn cropped(&self,r:&Region)->Self{
  let x0=r.min[0].max(0.0) as usize;let y0=r.min[1].max(0.0) as usize;
  let x1=(r.max[0].ceil() as usize).min(self.width);
  let y1=(r.max[1].ceil() as usize).min(self.height);
  let mut out=Self::new(x1.saturating_sub(x0),y1.saturating_sub(y0),self.channels);
  for y in 0..out.height{for x in 0..out.width{for c in 0..self.channels{
   out.set(y,x,c,self.get(y0+y,x0+x,c));}}}out}
}
pub trait Transform{fn run(&self,input:&FloatImage)->FloatImage;fn key(&self)->i64{0}}
pub trait FrameAccessor{
 fn get_image(&mut self,clip:i32,frame:i32,downscale:i32,region:Option<&Region>,
   transform:Option<&dyn Transform>)->Option<FloatImage>;
 fn get_mask_for_track(&mut self,clip:i32,frame:i32,track:i32,region:Option<&Region>)
   ->Option<FloatImage>;
 fn clip_dimensions(&self,clip:i32)->Option<(i32,i32)>;
 fn num_clips(&self)->i32; fn num_frames(&self,clip:i32)->i32;
}

#[derive(Default)] pub struct MemoryFrameAccessor{
 pub frames:Vec<FloatImage>,pub width:i32,pub height:i32}
impl FrameAccessor for MemoryFrameAccessor{
 fn get_image(&mut self,_clip:i32,frame:i32,downscale:i32,region:Option<&Region>,
   transform:Option<&dyn Transform>)->Option<FloatImage>{
  let img=self.frames.get(frame as usize)?;
  let mut out=match region{Some(r)=>img.cropped(r),None=>img.clone()};
  if downscale>0{out=out.downscaled(1usize<<downscale);}
  if let Some(t)=transform{out=t.run(&out);}Some(out)}
 fn get_mask_for_track(&mut self,_c:i32,_f:i32,_t:i32,_r:Option<&Region>)
   ->Option<FloatImage>{None}
 fn clip_dimensions(&self,_clip:i32)->Option<(i32,i32)>{Some((self.width,self.height))}
 fn num_clips(&self)->i32{1}
 fn num_frames(&self,_clip:i32)->i32{self.frames.len() as i32}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn downscale_and_crop(){let mut img=FloatImage::new(4,4,1);img.set(2,2,0,7.0);
  let mut acc=MemoryFrameAccessor{frames:vec![img],width:4,height:4};
  assert_eq!(acc.num_frames(0),1);
  let small=acc.get_image(0,0,1,None,None).unwrap();
  assert_eq!((small.width,small.height),(2,2));assert_eq!(small.get(1,1,0),7.0);
  assert_eq!(InputMode::Rgba as i32,1);}}
