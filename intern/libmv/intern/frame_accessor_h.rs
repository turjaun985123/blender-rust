//! C-API frame accessor callbacks; input modes mono=0 rgba=1.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/frame_accessor.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/frame_accessor.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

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

#[cfg(test)] mod tests{use super::*;
 #[test] fn modes(){assert!(check_input_mode(0));assert!(check_input_mode(1));
  assert!(!check_input_mode(2));}}
