//! Rust port of `extern/audaspace/include/util/RingBuffer.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/RingBuffer.h";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";

/// Byte ring buffer with read/write cursors (single-producer/consumer model).
#[derive(Clone,Debug)] pub struct RingBuffer{buffer:Vec<u8>,read_pos:usize,write_pos:usize,full:bool}
impl RingBuffer{pub fn new(size:usize)->Self{Self{buffer:vec![0;size.max(1)],read_pos:0,write_pos:0,full:false}}
 pub fn get_buffer(&self)->&[u8]{&self.buffer}
 pub fn get_size(&self)->usize{self.buffer.len()}
 pub fn get_read_size(&self)->usize{if self.full{self.buffer.len()}
  else if self.write_pos>=self.read_pos{self.write_pos-self.read_pos}
  else{self.buffer.len()-self.read_pos+self.write_pos}}
 pub fn get_write_size(&self)->usize{self.buffer.len()-self.get_read_size()}
 pub fn write(&mut self,data:&[u8])->usize{let n=data.len().min(self.get_write_size());
  for i in 0..n{let idx=(self.write_pos+i)%self.buffer.len();self.buffer[idx]=data[i];}
  self.write_pos=(self.write_pos+n)%self.buffer.len();if n>0&&self.write_pos==self.read_pos{self.full=true;}n}
 pub fn read(&mut self,out:&mut [u8])->usize{let n=out.len().min(self.get_read_size());
  for i in 0..n{out[i]=self.buffer[(self.read_pos+i)%self.buffer.len()];}
  self.read_pos=(self.read_pos+n)%self.buffer.len();if n>0{self.full=false;}n}
 pub fn clear(&mut self){self.read_pos=0;self.write_pos=0;self.full=false;}
 pub fn reset(&mut self){self.clear();self.buffer.iter_mut().for_each(|b|*b=0);}
 pub fn resize(&mut self,size:usize){let mut kept=vec![0;self.get_read_size().min(size)];
  let n=self.read(&mut kept);self.buffer=vec![0;size.max(1)];self.clear();self.write(&kept[..n]);}
 pub fn assure_size(&mut self,size:usize){if self.buffer.len()<size{self.resize(size);}}}
#[cfg(test)] mod tests{use super::*;#[test] fn wrap(){let mut r=RingBuffer::new(4);
 assert_eq!(r.write(&[1,2,3]),3);let mut out=[0;2];assert_eq!(r.read(&mut out),2);
 assert_eq!(r.write(&[4,5,6]),3);assert_eq!(r.get_read_size(),4);assert_eq!(r.get_write_size(),0);
 let mut all=[0;4];r.read(&mut all);assert_eq!(all,[3,4,5,6]);}}
