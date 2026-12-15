//! Rust port of `extern/audaspace/include/util/Buffer.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/Buffer.h";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

/// Growable byte buffer with assure-size semantics (never shrinks on resize-down request via assure).
#[derive(Clone,Debug,Default)] pub struct Buffer{data:Vec<u8>}
impl Buffer{pub fn new(size:usize)->Self{Self{data:vec![0;size]}}
 pub fn get_buffer(&self)->&[u8]{&self.data}
 pub fn get_buffer_mut(&mut self)->&mut [u8]{&mut self.data}
 pub fn size(&self)->usize{self.data.len()}
 pub fn resize(&mut self,size:usize){self.data.resize(size,0);}
 /// Grow only if smaller than `size`; returns whether it grew.
 pub fn assure_size(&mut self,size:usize)->bool{if self.data.len()<size{self.data.resize(size,0);true}else{false}}
 pub fn as_samples_f32(&self)->Vec<f32>{self.data.chunks_exact(4)
  .map(|c|f32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect()}
 pub fn write_f32(&mut self,samples:&[f32]){self.assure_size(samples.len()*4);
  for(i,&s)in samples.iter().enumerate(){self.data[i*4..i*4+4].copy_from_slice(&s.to_le_bytes());}}}
#[cfg(test)] mod tests{use super::*;#[test] fn grow(){let mut b=Buffer::new(4);assert!(b.assure_size(8));
 assert!(!b.assure_size(2));assert_eq!(b.size(),8);b.write_f32(&[0.5,-0.5]);
 assert_eq!(b.as_samples_f32()[..2],vec![0.5,-0.5]);}}
