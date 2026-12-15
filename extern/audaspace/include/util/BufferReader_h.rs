//! Rust port of `extern/audaspace/include/util/BufferReader.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/BufferReader.h";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleFormat{Invalid,U8,S16,S24,S32,Float32,Float64}
impl SampleFormat{pub fn code(self)->u32{match self{Self::Invalid=>0x00,Self::U8=>0x01,Self::S16=>0x12,Self::S24=>0x13,Self::S32=>0x14,Self::Float32=>0x24,Self::Float64=>0x28}}
 pub fn bytes(self)->usize{match self{Self::Invalid=>0,Self::U8=>1,Self::S16=>2,Self::S24=>3,Self::S32|Self::Float32=>4,Self::Float64=>8}}
 pub fn is_float(self)->bool{matches!(self,Self::Float32|Self::Float64)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Specs{pub rate:f64,pub channels:usize}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DeviceSpecs{pub format:SampleFormat,pub rate:f64,pub channels:usize}
impl DeviceSpecs{pub fn specs(&self)->Specs{Specs{rate:self.rate,channels:self.channels}}
 pub fn frame_bytes(&self)->usize{self.format.bytes()*self.channels}
 pub fn with_defaults(mut self)->Self{if self.channels==0{self.channels=2;}if self.format==SampleFormat::Invalid{self.format=SampleFormat::Float32;}if self.rate==0.0{self.rate=48000.0;}self}}

/// Reader over an in-memory interleaved float buffer.
#[derive(Clone,Debug)] pub struct BufferReader{buffer:Vec<f32>,specs:Specs,position:i64}
impl BufferReader{pub fn new(buffer:Vec<f32>,specs:Specs)->Self{Self{buffer,specs,position:0}}
 pub fn is_seekable(&self)->bool{true}
 pub fn get_length(&self)->i64{(self.buffer.len()/self.specs.channels.max(1))as i64}
 pub fn get_position(&self)->i64{self.position}
 pub fn get_specs(&self)->Specs{self.specs}
 pub fn seek(&mut self,p:i64){self.position=p.clamp(0,self.get_length());}
 /// Copy up to `frames` frames; returns frames read (0 at EOF).
 pub fn read(&mut self,out:&mut [f32])->usize{let ch=self.specs.channels.max(1);
  let frames=(out.len()/ch).min((self.get_length()-self.position).max(0)as usize);
  let start=self.position as usize*ch;out[..frames*ch].copy_from_slice(&self.buffer[start..start+frames*ch]);
  self.position+=frames as i64;frames}}
#[cfg(test)] mod tests{use super::*;#[test] fn read(){let mut r=BufferReader::new(vec![1.0,2.0,3.0,4.0],
 Specs{rate:48000.0,channels:2});let mut out=[0.0;4];assert_eq!(r.read(&mut out),2);
 assert_eq!(out,[1.0,2.0,3.0,4.0]);assert_eq!(r.read(&mut out),0);r.seek(1);assert_eq!(r.get_position(),1);}}
