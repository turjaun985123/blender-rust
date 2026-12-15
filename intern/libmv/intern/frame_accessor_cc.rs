//! C-API frame accessor: callback bridge, transform key/run, release tracking.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/frame_accessor.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/frame_accessor.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 178;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub struct LibmvFloatImage{pub width:usize,pub height:usize,pub channels:usize,
 pub data:Vec<f32>}
impl LibmvFloatImage{
 pub fn new(width:usize,height:usize,channels:usize)->Self{
  Self{width,height,channels,data:vec![0.0;width*height*channels]}}
 pub fn get(&self,y:usize,x:usize,c:usize)->f32{self.data[(y*self.width+x)*self.channels+c]}
 pub fn set(&mut self,y:usize,x:usize,c:usize,v:f32){
  let i=(y*self.width+x)*self.channels+c;self.data[i]=v;}
 pub fn destroy(self){}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LibmvRegion{pub min:[f32;2],pub max:[f32;2]}

pub const LIBMV_IMAGE_MODE_MONO:i32=0;
pub const LIBMV_IMAGE_MODE_RGBA:i32=1;
pub type CacheKey=i64;
pub trait GetImageCallback{
 fn get_image(&mut self,clip:i32,frame:i32,input_mode:i32,downscale:i32,
  region:Option<&LibmvRegion>,transform_key:i64)
  ->Option<(CacheKey,LibmvFloatImage)>;}
pub trait GetMaskCallback{
 fn get_mask(&mut self,clip:i32,frame:i32,track:i32,region:Option<&LibmvRegion>)
  ->Option<(CacheKey,LibmvFloatImage)>;}
pub fn check_input_mode(mode:i32)->bool{
 mode==LIBMV_IMAGE_MODE_MONO||mode==LIBMV_IMAGE_MODE_RGBA}
pub fn region_to_libmv(min:[f32;2],max:[f32;2])->LibmvRegion{LibmvRegion{min,max}}

pub struct LibmvFrameAccessor{
 pub frames:Vec<LibmvFloatImage>,pub masks:Vec<LibmvFloatImage>,
 pub released_images:Vec<CacheKey>,pub released_masks:Vec<CacheKey>,
 next_key:CacheKey}
impl Default for LibmvFrameAccessor{fn default()->Self{Self{
 frames:Vec::new(),masks:Vec::new(),released_images:Vec::new(),
 released_masks:Vec::new(),next_key:1}}}
impl LibmvFrameAccessor{
 pub fn new(frames:Vec<LibmvFloatImage>)->Self{
  Self{frames,..Self::default()}}
 fn fresh_key(&mut self)->CacheKey{let k=self.next_key;self.next_key+=1;k}
 pub fn get_image(&mut self,_clip:i32,frame:i32,input_mode:i32,downscale:i32,
   region:Option<&LibmvRegion>)->Option<(CacheKey,LibmvFloatImage)>{
  if !check_input_mode(input_mode){return None;}
  let src=self.frames.get(frame as usize)?.clone();
  let mut img=match region{Some(r)=>crop(&src,r),None=>src};
  if downscale>0{img=downscale_image(&img,1usize<<downscale);}
  if input_mode==LIBMV_IMAGE_MODE_MONO&&img.channels>1{img=to_mono(&img);}
  let key=self.fresh_key();Some((key,img))}
 pub fn release_image(&mut self,key:CacheKey){self.released_images.push(key);}
 pub fn get_mask_for_track(&mut self,_clip:i32,frame:i32,_track:i32,
   region:Option<&LibmvRegion>)->Option<(CacheKey,LibmvFloatImage)>{
  let src=self.masks.get(frame as usize)?.clone();
  let img=match region{Some(r)=>crop(&src,r),None=>src};
  let key=self.fresh_key();Some((key,img))}
 pub fn release_mask(&mut self,key:CacheKey){self.released_masks.push(key);}
 pub fn clip_dimensions(&self,_clip:i32)->Option<(usize,usize)>{
  self.frames.first().map(|f|(f.width,f.height))}
 pub fn num_clips(&self)->i32{1}
 pub fn num_frames(&self,_clip:i32)->i32{self.frames.len() as i32}
 pub fn destroy(self){}
}
pub fn crop(src:&LibmvFloatImage,r:&LibmvRegion)->LibmvFloatImage{
 let x0=r.min[0].max(0.0) as usize;let y0=r.min[1].max(0.0) as usize;
 let x1=(r.max[0].ceil() as usize).min(src.width);
 let y1=(r.max[1].ceil() as usize).min(src.height);
 let mut out=LibmvFloatImage::new(x1.saturating_sub(x0),y1.saturating_sub(y0),src.channels);
 for y in 0..out.height{for x in 0..out.width{for c in 0..src.channels{
  out.set(y,x,c,src.get(y0+y,x0+x,c));}}}out}
pub fn downscale_image(src:&LibmvFloatImage,factor:usize)->LibmvFloatImage{
 if factor<=1{return src.clone();}
 let mut out=LibmvFloatImage::new(src.width.div_ceil(factor),
  src.height.div_ceil(factor),src.channels);
 for y in 0..out.height{for x in 0..out.width{for c in 0..src.channels{
  out.set(y,x,c,src.get((y*factor).min(src.height-1),
   (x*factor).min(src.width-1),c));}}}out}
pub fn to_mono(src:&LibmvFloatImage)->LibmvFloatImage{
 let mut out=LibmvFloatImage::new(src.width,src.height,1);
 for y in 0..src.height{for x in 0..src.width{
  let v=0.2126*src.get(y,x,0)
   +if src.channels>1{0.7152*src.get(y,x,1)}else{0.0}
   +if src.channels>2{0.0722*src.get(y,x,2)}else{0.0};
  out.set(y,x,0,v);}}out}
pub struct FrameTransform{pub key:i64,pub disabled_channels:i32}
pub fn transform_key(t:&FrameTransform)->i64{t.key}
pub fn transform_run(t:&FrameTransform,input:&LibmvFloatImage)->LibmvFloatImage{
 if t.disabled_channels==0{return input.clone();}
 let mut img=input.clone();
 for i in 0..img.data.len(){if i%img.channels.max(1)<3
   &&t.disabled_channels&(1<<(i%img.channels.max(1)))!=0{img.data[i]=0.0;}}
 img}
#[cfg(test)] mod tests{use super::*;
 #[test] fn accessor_flow(){
  let mut frame=LibmvFloatImage::new(4,4,3);frame.set(2,2,1,1.0);
  let mut acc=LibmvFrameAccessor::new(vec![frame]);
  assert_eq!(acc.num_clips(),1);assert_eq!(acc.num_frames(0),1);
  let (key,img)=acc.get_image(0,0,LIBMV_IMAGE_MODE_MONO,1,None).unwrap();
  assert_eq!((img.width,img.channels),(2,1));
  assert!((img.get(1,1,0)-0.7152).abs()<1e-6);
  acc.release_image(key);assert_eq!(acc.released_images,vec![key]);
  assert!(acc.get_image(0,0,7,0,None).is_none());
  let t=FrameTransform{key:42,disabled_channels:2};
  assert_eq!(transform_key(&t),42);}}
