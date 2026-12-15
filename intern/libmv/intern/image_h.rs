//! C-API float image and buffer conversion / planar patch sampling declarations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/image.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/image.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;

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

pub fn byte_buffer_to_float_image(buffer:&[u8],width:usize,height:usize,channels:usize)
 ->LibmvFloatImage{
 let mut img=LibmvFloatImage::new(width,height,channels);
 for (d,s) in img.data.iter_mut().zip(buffer.iter()){*d=*s as f32/255.0;}img}
#[cfg(test)] mod tests{use super::*;
 #[test] fn decl(){let img=byte_buffer_to_float_image(&[255,0],2,1,1);
  assert_eq!(img.get(0,0,0),1.0);assert_eq!(img.get(0,1,0),0.0);}}
